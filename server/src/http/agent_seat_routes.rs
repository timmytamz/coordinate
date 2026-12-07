use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};

use super::auth::InHousehold;
use super::errors::{ApiError, ApiResult};
use crate::agent_seats::model::{SeatChange, SeatDraft, SeatName, SeatsOverview};
use crate::coordinate::Coordinate;

pub fn routes() -> Router<Coordinate> {
    Router::new().route("/api/agent-seats", get(seats)).route(
        "/api/agent-seats/{seat}",
        axum::routing::put(add).patch(change).delete(remove),
    )
}

async fn seats(
    State(coordinate): State<Coordinate>,
    InHousehold(access): InHousehold,
) -> ApiResult<SeatsOverview> {
    Ok(Json(coordinate.agent_seats(&access).await?))
}

async fn add(
    State(coordinate): State<Coordinate>,
    InHousehold(access): InHousehold,
    Path(seat): Path<SeatName>,
    Json(draft): Json<SeatDraft>,
) -> ApiResult<SeatsOverview> {
    Ok(Json(coordinate.add_agent_seat(&access, seat, draft).await?))
}

async fn change(
    State(coordinate): State<Coordinate>,
    InHousehold(access): InHousehold,
    Path(seat): Path<SeatName>,
    Json(change): Json<SeatChange>,
) -> ApiResult<SeatsOverview> {
    Ok(Json(
        coordinate.change_agent_seat(&access, seat, change).await?,
    ))
}

async fn remove(
    State(coordinate): State<Coordinate>,
    InHousehold(access): InHousehold,
    Path(seat): Path<SeatName>,
) -> Result<StatusCode, ApiError> {
    coordinate.remove_agent_seat(&access, seat).await?;
    Ok(StatusCode::NO_CONTENT)
}
