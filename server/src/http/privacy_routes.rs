use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, CONTENT_DISPOSITION};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};

use super::caller::Caller;
use super::errors::{ApiError, ApiResult};
use super::session_cookie::SignedInAccount;
use crate::accounts::model::SignedInDevice;
use crate::coordinate::Coordinate;
use crate::security_activity::model::SecurityActivity;

const MY_DATA_FILE: &str = "attachment; filename=\"coordinate-my-data.json\"";

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/account/devices", get(devices))
        .route("/api/account/devices/{device_id}", delete(sign_out_device))
        .route("/api/account/sign-out-others", post(sign_out_others))
        .route("/api/account/security-activity", get(security_activity))
        .route("/api/account/my-data", get(my_data))
}

async fn devices(
    State(coordinate): State<Coordinate>,
    signed_in: SignedInAccount,
) -> ApiResult<Vec<SignedInDevice>> {
    Ok(Json(
        coordinate
            .signed_in_devices(&signed_in.account, &signed_in.token)
            .await?,
    ))
}

async fn sign_out_device(
    State(coordinate): State<Coordinate>,
    caller: Caller,
    signed_in: SignedInAccount,
    Path(device_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    coordinate
        .sign_out_device(&signed_in.account, &device_id, &caller.device)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn sign_out_others(
    State(coordinate): State<Coordinate>,
    caller: Caller,
    signed_in: SignedInAccount,
) -> Result<StatusCode, ApiError> {
    coordinate
        .sign_out_other_devices(&signed_in.account, &signed_in.token, &caller.device)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn security_activity(
    State(coordinate): State<Coordinate>,
    signed_in: SignedInAccount,
) -> ApiResult<Vec<SecurityActivity>> {
    Ok(Json(
        coordinate.security_activity(&signed_in.account).await?,
    ))
}

async fn my_data(
    State(coordinate): State<Coordinate>,
    signed_in: SignedInAccount,
) -> Result<Response, ApiError> {
    let data = coordinate
        .my_data(&signed_in.account, &signed_in.token)
        .await?;
    Ok((
        [
            (CONTENT_DISPOSITION, MY_DATA_FILE),
            (CACHE_CONTROL, "no-store"),
        ],
        Json(data),
    )
        .into_response())
}
