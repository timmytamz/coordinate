use axum::Json;
use axum::extract::State;
use axum::response::Response;
use coordinate::accounts::model::Account;
use coordinate::coordinate::Coordinate;
use coordinate::http::account_routes::{sign_in_reply, signed_in};
use coordinate::http::caller::Caller;
use coordinate::http::errors::ApiError;
use coordinate::http::session_cookie::SignedInAccount;
use coordinate::platform::errors::HouseholdError;

use super::*;

async fn account_vouched_for(coordinate: &Coordinate, email: &str) -> Result<Account, ApiError> {
    Ok(coordinate
        .account_with_email(email)
        .await?
        .ok_or_else(|| HouseholdError::NotFound("That account".into()))?)
}

pub async fn vouched_sign_in(
    State(coordinate): State<Coordinate>,
    caller: Caller,
    Json(vouched): Json<Value>,
) -> Result<Response, ApiError> {
    let account = account_vouched_for(&coordinate, vouched["email"].as_str().unwrap_or("")).await?;
    let outcome = coordinate
        .sign_in_confirmed_elsewhere(&account.id, caller.coming_from())
        .await?;
    Ok(sign_in_reply(&coordinate, outcome))
}

pub async fn vouched_sign_up(
    State(coordinate): State<Coordinate>,
    caller: Caller,
    Json(vouched): Json<Value>,
) -> Result<Response, ApiError> {
    let session = coordinate
        .sign_up_confirmed_elsewhere(
            vouched["name"].as_str().unwrap_or(""),
            vouched["email"].as_str().unwrap_or(""),
            caller.coming_from(),
        )
        .await?;
    Ok(signed_in(&coordinate, StatusCode::CREATED, session))
}

pub async fn password_check(
    State(coordinate): State<Coordinate>,
    signed_in: SignedInAccount,
    Json(typed): Json<Value>,
) -> Result<StatusCode, ApiError> {
    coordinate
        .confirm_password(&signed_in.account, typed["password"].as_str().unwrap_or(""))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn remove_account(
    State(coordinate): State<Coordinate>,
    Json(chosen): Json<Value>,
) -> Result<StatusCode, ApiError> {
    let account = account_vouched_for(&coordinate, chosen["email"].as_str().unwrap_or("")).await?;
    coordinate.remove_account(&account).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn add_on_removes_account(app: &Router, email: &str) -> Reply {
    Visit::new(app)
        .send(
            "POST",
            REMOVE_ACCOUNT_ADDRESS,
            Some(json!({"email": email})),
        )
        .await
}

pub async fn vouch_for_sign_in(app: &Router, email: &str) -> Reply {
    Visit::new(app)
        .send(
            "POST",
            VOUCHED_SIGN_IN_ADDRESS,
            Some(json!({"email": email})),
        )
        .await
}

pub async fn vouch_for_sign_up(app: &Router, name: &str, email: &str) -> Reply {
    Visit::new(app)
        .send(
            "POST",
            VOUCHED_SIGN_UP_ADDRESS,
            Some(json!({"name": name, "email": email})),
        )
        .await
}
