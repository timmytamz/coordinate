use axum::extract::Path;
use axum::routing::{get, post};
use axum::{Json, Router};

use super::auth::InHousehold;
use super::errors::ApiResult;
use crate::asking_first::model::{Answer, AskView, AsksView};
use crate::coordinate::Coordinate;
use crate::members::access::HouseholdAccess;

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/asks", get(asks))
        .route("/api/asks/{id}/allow", post(allow))
        .route("/api/asks/{id}/refuse", post(refuse))
        .route("/api/asks/{id}/take-back", post(take_back))
}

async fn asks(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
) -> ApiResult<AsksView> {
    Ok(Json(household.asks(&actor).await?))
}

async fn allow(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(id): Path<String>,
) -> ApiResult<AskView> {
    Ok(Json(
        household.answer_ask(&actor, &id, Answer::Allowed).await?,
    ))
}

async fn refuse(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(id): Path<String>,
) -> ApiResult<AskView> {
    Ok(Json(
        household.answer_ask(&actor, &id, Answer::SaidNo).await?,
    ))
}

async fn take_back(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(id): Path<String>,
) -> ApiResult<AskView> {
    Ok(Json(
        household.answer_ask(&actor, &id, Answer::TakenBack).await?,
    ))
}
