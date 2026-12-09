use axum::extract::State;
use axum::http::StatusCode;
use axum::http::header::SET_COOKIE;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::json;

use super::caller::Caller;
use super::errors::{ApiError, ApiResult};
use super::session_cookie::{SignedInAccount, ended_session_cookie, session_cookie};
use crate::accounts::model::{
    AccountDeletion, AccountOverview, PasswordChange, PasswordReset, SignIn, SignInOutcome, SignUp,
    SignedInSession,
};
use crate::coordinate::Coordinate;
use crate::two_step::model::SecondStep;

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/account", get(overview).delete(delete_account))
        .route("/api/account/sign-up", post(sign_up))
        .route("/api/account/sign-in", post(sign_in))
        .route("/api/account/sign-in/two-step", post(finish_sign_in))
        .route("/api/account/sign-out", post(sign_out))
        .route(
            "/api/account/sign-out-everywhere",
            post(sign_out_everywhere),
        )
        .route("/api/account/reset-password", post(reset_password))
        .route("/api/account/password", post(change_password))
}

pub fn signed_in(
    coordinate: &Coordinate,
    status: StatusCode,
    session: SignedInSession,
) -> Response {
    let body = match session.recovery_code {
        Some(recovery_code) => json!({ "recovery_code": recovery_code }),
        None => json!({}),
    };
    (
        status,
        [(SET_COOKIE, session_cookie(coordinate, &session.token))],
        Json(body),
    )
        .into_response()
}

pub(super) fn signed_out(coordinate: &Coordinate) -> Response {
    (
        StatusCode::NO_CONTENT,
        [(SET_COOKIE, ended_session_cookie(coordinate))],
    )
        .into_response()
}

async fn sign_up(
    State(coordinate): State<Coordinate>,
    caller: Caller,
    Json(sign_up): Json<SignUp>,
) -> Result<Response, ApiError> {
    let session = coordinate.sign_up(sign_up, caller.coming_from()).await?;
    Ok(signed_in(&coordinate, StatusCode::CREATED, session))
}

async fn sign_in(
    State(coordinate): State<Coordinate>,
    caller: Caller,
    Json(sign_in): Json<SignIn>,
) -> Result<Response, ApiError> {
    let outcome = coordinate.sign_in(sign_in, caller.coming_from()).await?;
    Ok(sign_in_reply(&coordinate, outcome))
}

pub fn sign_in_reply(coordinate: &Coordinate, outcome: SignInOutcome) -> Response {
    match outcome {
        SignInOutcome::SignedIn(session) => signed_in(coordinate, StatusCode::OK, session),
        SignInOutcome::CodeNeeded { sign_in_token } => Json(
            json!({ "two_step_needed": true, "sign_in_token": sign_in_token }),
        )
        .into_response(),
    }
}

async fn finish_sign_in(
    State(coordinate): State<Coordinate>,
    Json(second_step): Json<SecondStep>,
) -> Result<Response, ApiError> {
    let session = coordinate.finish_sign_in(second_step).await?;
    Ok(signed_in(&coordinate, StatusCode::OK, session))
}

async fn reset_password(
    State(coordinate): State<Coordinate>,
    caller: Caller,
    Json(reset): Json<PasswordReset>,
) -> Result<Response, ApiError> {
    let session = coordinate
        .reset_password(reset, caller.coming_from())
        .await?;
    Ok(signed_in(&coordinate, StatusCode::OK, session))
}

async fn sign_out(
    State(coordinate): State<Coordinate>,
    signed_in: SignedInAccount,
) -> Result<Response, ApiError> {
    coordinate.sign_out(&signed_in.token).await?;
    Ok(signed_out(&coordinate))
}

async fn sign_out_everywhere(
    State(coordinate): State<Coordinate>,
    caller: Caller,
    signed_in: SignedInAccount,
) -> Result<Response, ApiError> {
    coordinate
        .sign_out_everywhere(&signed_in.account, &caller.device)
        .await?;
    Ok(signed_out(&coordinate))
}

async fn overview(
    State(coordinate): State<Coordinate>,
    signed_in: SignedInAccount,
) -> ApiResult<AccountOverview> {
    Ok(Json(coordinate.overview(&signed_in.account).await?))
}

async fn change_password(
    State(coordinate): State<Coordinate>,
    caller: Caller,
    signed_in: SignedInAccount,
    Json(change): Json<PasswordChange>,
) -> Result<StatusCode, ApiError> {
    coordinate
        .change_password(&signed_in.account, &signed_in.token, change, &caller.device)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn delete_account(
    State(coordinate): State<Coordinate>,
    signed_in: SignedInAccount,
    Json(deletion): Json<AccountDeletion>,
) -> Result<Response, ApiError> {
    coordinate
        .delete_account(&signed_in.account, deletion)
        .await?;
    Ok(signed_out(&coordinate))
}
