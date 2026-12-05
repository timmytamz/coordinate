use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};

use super::caller::Caller;
use super::errors::{ApiError, ApiResult};
use super::session_cookie::SignedInAccount;
use crate::coordinate::Coordinate;
use crate::two_step::model::{
    AuthenticatorSetUp, BackupCodes, CodeCheck, PasswordAndCode, PasswordCheck, TwoStepStatus,
};

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/account/two-step", get(status))
        .route("/api/account/two-step/start", post(start))
        .route("/api/account/two-step/confirm", post(confirm))
        .route("/api/account/two-step/off", post(turn_off))
        .route(
            "/api/account/two-step/backup-codes",
            post(renew_backup_codes),
        )
}

async fn status(
    State(coordinate): State<Coordinate>,
    signed_in: SignedInAccount,
) -> ApiResult<TwoStepStatus> {
    Ok(Json(coordinate.two_step_status(&signed_in.account).await?))
}

async fn start(
    State(coordinate): State<Coordinate>,
    signed_in: SignedInAccount,
    Json(check): Json<PasswordCheck>,
) -> ApiResult<AuthenticatorSetUp> {
    Ok(Json(
        coordinate.start_two_step(&signed_in.account, check).await?,
    ))
}

async fn confirm(
    State(coordinate): State<Coordinate>,
    caller: Caller,
    signed_in: SignedInAccount,
    Json(check): Json<CodeCheck>,
) -> ApiResult<BackupCodes> {
    Ok(Json(
        coordinate
            .confirm_two_step(
                &signed_in.account,
                &signed_in.token,
                &check.code,
                &caller.device,
            )
            .await?,
    ))
}

async fn turn_off(
    State(coordinate): State<Coordinate>,
    caller: Caller,
    signed_in: SignedInAccount,
    Json(check): Json<PasswordAndCode>,
) -> Result<StatusCode, ApiError> {
    coordinate
        .turn_off_two_step(&signed_in.account, check, &caller.device)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn renew_backup_codes(
    State(coordinate): State<Coordinate>,
    caller: Caller,
    signed_in: SignedInAccount,
    Json(check): Json<PasswordAndCode>,
) -> ApiResult<BackupCodes> {
    Ok(Json(
        coordinate
            .renew_backup_codes(&signed_in.account, check, &caller.device)
            .await?,
    ))
}
