use axum::extract::Path;
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde::Deserialize;

use super::auth::InHousehold;
use super::errors::{ApiError, ApiResult};
use crate::coordinate::Coordinate;
use crate::members::access::HouseholdAccess;
use crate::reservations::requests::{SavingDraft, SavingUse};
use crate::reservations::views::{SavingOutcome, SavingView};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AmountUsed {
    quantity: Option<f64>,
}

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/reservations", get(list).post(reserve))
        .route("/api/reservations/{reservation_id}", delete(release))
        .route("/api/reservations/{reservation_id}/used", post(mark_used))
}

async fn list(
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
) -> ApiResult<Vec<SavingView>> {
    Ok(Json(household.list_reservations().await?))
}

async fn reserve(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(draft): Json<SavingDraft>,
) -> Result<(StatusCode, Json<SavingOutcome>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(household.reserve_item(&actor, draft).await?),
    ))
}

async fn release(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(reservation_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    household
        .release_reservation(&actor, &reservation_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn mark_used(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(reservation_id): Path<String>,
    Json(amount): Json<AmountUsed>,
) -> Result<StatusCode, ApiError> {
    let used = SavingUse {
        reservation_id,
        quantity: amount.quantity,
    };
    household.use_reservation(&actor, used).await?;
    Ok(StatusCode::NO_CONTENT)
}
