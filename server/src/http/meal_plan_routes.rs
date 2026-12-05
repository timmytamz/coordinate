use axum::extract::Path;
use axum::http::StatusCode;
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};

use super::auth::InHousehold;
use super::errors::{ApiError, ApiResult};
use crate::coordinate::Coordinate;
use crate::meal_plans::views::MealPlanView;
use crate::members::access::HouseholdAccess;
use crate::shopping::model::{PriceChange, ShoppingEntry};

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/meal-plans", get(list))
        .route("/api/meal-plans/{plan_id}", delete(cancel))
        .route(
            "/api/meal-plans/{plan_id}/meals/{meal_id}/cooked",
            post(cooked).delete(not_cooked),
        )
        .route("/api/shopping/{entry_id}/price", put(change_price))
}

async fn list(
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
) -> ApiResult<Vec<MealPlanView>> {
    Ok(Json(household.meal_plans().await?))
}

async fn cancel(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(plan_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    household.cancel_meal_plan(&actor, &plan_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn cooked(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path((plan_id, meal_id)): Path<(String, String)>,
) -> ApiResult<MealPlanView> {
    Ok(Json(
        household
            .mark_meal_cooked(&actor, &plan_id, &meal_id)
            .await?,
    ))
}

async fn not_cooked(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path((plan_id, meal_id)): Path<(String, String)>,
) -> ApiResult<MealPlanView> {
    Ok(Json(
        household
            .mark_meal_not_cooked(&actor, &plan_id, &meal_id)
            .await?,
    ))
}

async fn change_price(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(entry_id): Path<String>,
    Json(change): Json<PriceChange>,
) -> ApiResult<ShoppingEntry> {
    Ok(Json(
        household
            .set_shopping_price(&actor, &entry_id, change)
            .await?,
    ))
}
