use axum::extract::Query;
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;

use super::auth::InHousehold;
use super::errors::ApiResult;
use crate::coordinate::Coordinate;
use crate::members::access::HouseholdAccess;
use crate::search::model::{SearchRequest, SearchResult};

#[derive(Debug, Deserialize)]
struct SearchParameters {
    q: String,
}

pub fn routes() -> Router<Coordinate> {
    Router::new().route("/api/search", get(search))
}

async fn search(
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
    Query(parameters): Query<SearchParameters>,
) -> ApiResult<Vec<SearchResult>> {
    let request = SearchRequest {
        query: parameters.q,
        kinds: Vec::new(),
    };
    Ok(Json(household.search(request).await?))
}
