use axum::extract::FromRequestParts;
use axum::http::header::COOKIE;
use axum::http::request::Parts;

use super::auth::InHousehold;
use super::errors::ApiError;
use super::session_cookie::secure_flag;
use crate::coordinate::Coordinate;
use crate::platform::errors::HouseholdError;
use crate::trips::access::TripAccess;

const TRIPS_PREFIX: &str = "/api/trips/";
const GUEST_COOKIE_PREFIX: &str = "coordinate_trip_";
const GUEST_PASS_SECONDS: i64 = 400 * 24 * 60 * 60;

pub struct OnTrip(pub TripAccess);

pub fn guest_cookie_name(trip_id: &str) -> String {
    format!("{GUEST_COOKIE_PREFIX}{trip_id}")
}

pub fn guest_cookie(coordinate: &Coordinate, trip_id: &str, key: &str) -> String {
    format!(
        "{}={key}; HttpOnly; SameSite=Strict; Path=/; Max-Age={GUEST_PASS_SECONDS}{}",
        guest_cookie_name(trip_id),
        secure_flag(coordinate)
    )
}

pub fn ended_guest_cookie(coordinate: &Coordinate, trip_id: &str) -> String {
    format!(
        "{}=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0{}",
        guest_cookie_name(trip_id),
        secure_flag(coordinate)
    )
}

fn trip_id_in(path: &str) -> Option<String> {
    let after = path.strip_prefix(TRIPS_PREFIX)?;
    after
        .split('/')
        .next()
        .filter(|id| !id.is_empty())
        .map(str::to_string)
}

fn guest_key_for(parts: &Parts, trip_id: &str) -> Option<String> {
    let wanted = guest_cookie_name(trip_id);
    parts
        .headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == wanted)
        .map(|(_, key)| key.to_string())
        .filter(|key| !key.is_empty())
}

impl FromRequestParts<Coordinate> for OnTrip {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        coordinate: &Coordinate,
    ) -> Result<OnTrip, ApiError> {
        let trip_id = trip_id_in(parts.uri.path())
            .ok_or_else(|| HouseholdError::NotFound("That trip".into()))?;
        if let Some(key) = guest_key_for(parts, &trip_id) {
            let access = coordinate.trip_access_as_guest(&key).await?;
            if access.trip_id != trip_id {
                return Err(HouseholdError::Unauthorised.into());
            }
            return Ok(OnTrip(access));
        }
        let InHousehold(household_access) =
            InHousehold::from_request_parts(parts, coordinate).await?;
        Ok(OnTrip(
            coordinate
                .trip_access_as_member(&household_access, &trip_id)
                .await?,
        ))
    }
}
