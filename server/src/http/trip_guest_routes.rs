use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::http::header::SET_COOKIE;
use axum::response::{AppendHeaders, IntoResponse};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde_json::json;

use super::caller::Caller;
use super::errors::{ApiError, ApiResult};
use super::trip_access::{OnTrip, ended_guest_cookie, guest_cookie};
use crate::coordinate::Coordinate;
use crate::trips::requests::GuestName;
use crate::trips::views::InvitePreview;

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/trip-invites/{token}", get(preview))
        .route("/api/trip-invites/{token}/join", post(join))
        .route(
            "/api/trips/{trip_id}/guests/{guest_id}",
            delete(remove_guest),
        )
        .route("/api/trips/{trip_id}/guest", delete(leave))
        .route("/api/trips/{trip_id}/guest/new-address", post(new_address))
}

async fn preview(
    State(coordinate): State<Coordinate>,
    Path(token): Path<String>,
) -> ApiResult<InvitePreview> {
    Ok(Json(coordinate.trip_invite_preview(&token).await?))
}

async fn join(
    State(coordinate): State<Coordinate>,
    caller: Caller,
    Path(token): Path<String>,
    Json(GuestName { name }): Json<GuestName>,
) -> Result<impl IntoResponse, ApiError> {
    let (key, joined) = coordinate.join_trip(&token, &name, &caller.network).await?;
    let cookie = guest_cookie(&coordinate, &joined.trip_id, &key);
    Ok((AppendHeaders([(SET_COOKIE, cookie)]), Json(joined)))
}

async fn remove_guest(
    State(coordinate): State<Coordinate>,
    OnTrip(access): OnTrip,
    Path((_, guest_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    coordinate.take_guest_off_trip(&access, &guest_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn leave(
    State(coordinate): State<Coordinate>,
    OnTrip(access): OnTrip,
) -> Result<impl IntoResponse, ApiError> {
    coordinate
        .take_guest_off_trip(&access, &access.author.person_id.clone())
        .await?;
    let cookie = ended_guest_cookie(&coordinate, &access.trip_id);
    Ok((
        StatusCode::NO_CONTENT,
        AppendHeaders([(SET_COOKIE, cookie)]),
    ))
}

async fn new_address(
    State(coordinate): State<Coordinate>,
    OnTrip(access): OnTrip,
) -> Result<impl IntoResponse, ApiError> {
    let (agent_path, key) = coordinate.new_guest_key(&access).await?;
    let cookie = guest_cookie(&coordinate, &access.trip_id, &key);
    Ok((
        AppendHeaders([(SET_COOKIE, cookie)]),
        Json(json!({ "agent_path": agent_path })),
    ))
}
