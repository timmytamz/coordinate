#![allow(dead_code)]

mod add_ons;
mod agent_seats;
mod agentic_messaging;
mod agentic_setup;
mod asking_first;
mod avatars;
mod backups;
mod clock;
mod cloud;
mod event_log;
mod legacy;
mod mcp;
mod meal_prep;
mod oauth;
mod people;
mod push;
mod reservations;
mod talk;
mod team_feedback;
mod trips;
mod two_step;
mod updates;
mod visit;
mod vouching;

#[allow(unused_imports)]
pub use add_ons::*;
#[allow(unused_imports)]
pub use agent_seats::*;
#[allow(unused_imports)]
pub use agentic_messaging::*;
#[allow(unused_imports)]
pub use agentic_setup::*;
#[allow(unused_imports)]
pub use asking_first::*;
#[allow(unused_imports)]
pub use avatars::*;
#[allow(unused_imports)]
pub use backups::*;
pub use clock::*;
#[allow(unused_imports)]
pub use cloud::*;
#[allow(unused_imports)]
pub use event_log::*;
#[allow(unused_imports)]
pub use legacy::*;
pub use mcp::*;
#[allow(unused_imports)]
pub use meal_prep::*;
#[allow(unused_imports)]
pub use oauth::*;
pub use people::*;
#[allow(unused_imports)]
pub use push::*;
#[allow(unused_imports)]
pub use reservations::*;
#[allow(unused_imports)]
pub use talk::*;
#[allow(unused_imports)]
pub use team_feedback::*;
#[allow(unused_imports)]
pub use trips::*;
#[allow(unused_imports)]
pub use two_step::*;
#[allow(unused_imports)]
pub use updates::*;
pub use visit::*;
#[allow(unused_imports)]
pub use vouching::*;

use std::net::SocketAddr;

use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use chrono::NaiveDateTime;
use coordinate::app::build_app;
use coordinate::platform::clock::FixedClock;
pub use coordinate::platform::database::Database;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

pub const SATURDAY_MORNING: &str = "2026-12-05 08:00";

pub const PASSWORD: &str = "correct horse battery staple";
pub const DASHBOARD_HEADER: &str = "x-coordinate";
pub const HOUSEHOLD_HEADER: &str = "x-coordinate-household";
pub const HOME_ADDRESS: &str = "127.0.0.1";

pub fn email_for(name: &str) -> String {
    format!("{}@example.com", name.to_lowercase())
}

pub fn text_at(body: &Value, path: &[&str]) -> String {
    path.iter()
        .fold(body, |value, step| &value[*step])
        .as_str()
        .unwrap_or_else(|| panic!("no text at {path:?} in {body}"))
        .to_string()
}

pub async fn fresh_app() -> Router {
    app_at(moment(SATURDAY_MORNING)).await
}

pub async fn app_at(now: NaiveDateTime) -> Router {
    let database = Database::in_memory().await.expect("in-memory database");
    build_app(database, FixedClock::at(now)).await
}

pub const WRONG_PASSWORD: &str = "not the right password";
pub const NEW_PASSWORD: &str = "a much longer new password";

pub async fn sign_in(app: &Router, email: &str, password: &str) -> Reply {
    Visit::new(app)
        .send(
            "POST",
            "/api/account/sign-in",
            Some(json!({"email": email, "password": password})),
        )
        .await
}

pub fn milk() -> Value {
    json!({"name": "Milk", "place": "fridge"})
}
