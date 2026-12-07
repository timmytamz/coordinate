use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};

use super::auth::InHousehold;
use crate::coordinate::Coordinate;
use crate::releases::release::{VersionSummary, WhatsNew};

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/version", get(version))
        .route("/api/whats-new", get(whats_new))
}

async fn version(
    State(coordinate): State<Coordinate>,
    InHousehold(_): InHousehold,
) -> Json<VersionSummary> {
    Json(coordinate.version_summary())
}

async fn whats_new(
    State(coordinate): State<Coordinate>,
    InHousehold(_): InHousehold,
) -> Json<WhatsNew> {
    Json(coordinate.whats_new())
}
