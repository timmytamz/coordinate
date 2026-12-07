use axum::routing::{get, post};
use axum::{Json, Router};

use super::auth::InHousehold;
use super::errors::ApiResult;
use crate::agentic_setup::model::{SetupProgress, StepToSkip};
use crate::coordinate::Coordinate;
use crate::members::access::HouseholdAccess;

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/agentic-setup", get(progress))
        .route("/api/agentic-setup/skip", post(skip))
        .route("/api/agentic-setup/hide", post(hide))
        .route("/api/agentic-setup/show", post(show))
}

async fn progress(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
) -> ApiResult<SetupProgress> {
    Ok(Json(household.agentic_setup(&actor).await?))
}

async fn skip(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(step): Json<StepToSkip>,
) -> ApiResult<SetupProgress> {
    Ok(Json(household.skip_setup_step(&actor, step).await?))
}

async fn hide(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
) -> ApiResult<SetupProgress> {
    Ok(Json(household.hide_agentic_setup(&actor).await?))
}

async fn show(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
) -> ApiResult<SetupProgress> {
    Ok(Json(household.show_agentic_setup(&actor).await?))
}
