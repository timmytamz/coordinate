use axum::extract::{DefaultBodyLimit, Path, Query};
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};

use super::auth::InHousehold;
use super::errors::{ApiError, ApiResult};
use crate::coordinate::Coordinate;
use crate::feedback::model::{FeedbackDraft, SentFeedback, SharingRequest};
use crate::members::access::HouseholdAccess;
use crate::team_feedback::model::{BoardQuery, IdeasBoard, VoteCount};

const LARGEST_FEEDBACK_REQUEST_BYTES: usize = 16 * 1024;

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/feedback", get(my_feedback).post(send_feedback))
        .route("/api/feedback/{feedback_id}", delete(delete_feedback))
        .route("/api/feedback/{feedback_id}/share", post(share_feedback))
        .route("/api/feedback/{feedback_id}/board", delete(take_off_board))
        .route("/api/ideas-board", get(ideas_board))
        .route(
            "/api/ideas-board/{idea_id}/vote",
            post(vote).delete(take_back_vote),
        )
        .layer(DefaultBodyLimit::max(LARGEST_FEEDBACK_REQUEST_BYTES))
}

async fn my_feedback(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
) -> ApiResult<Vec<SentFeedback>> {
    Ok(Json(household.my_feedback(&actor).await?))
}

async fn send_feedback(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(draft): Json<FeedbackDraft>,
) -> Result<(StatusCode, Json<SentFeedback>), ApiError> {
    let sent = household.send_feedback(&actor, draft).await?;
    Ok((StatusCode::CREATED, Json(sent)))
}

async fn share_feedback(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(feedback_id): Path<String>,
    Json(request): Json<SharingRequest>,
) -> ApiResult<SentFeedback> {
    Ok(Json(
        household
            .share_my_feedback(&actor, &feedback_id, request)
            .await?,
    ))
}

async fn delete_feedback(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(feedback_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    household.delete_my_feedback(&actor, &feedback_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn take_off_board(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(feedback_id): Path<String>,
) -> ApiResult<SentFeedback> {
    Ok(Json(
        household
            .take_my_feedback_off_board(&actor, &feedback_id)
            .await?,
    ))
}

async fn ideas_board(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Query(query): Query<BoardQuery>,
) -> ApiResult<IdeasBoard> {
    Ok(Json(household.ideas_board(&actor, query).await?))
}

async fn vote(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(idea_id): Path<String>,
) -> ApiResult<VoteCount> {
    Ok(Json(household.vote_on_idea(&actor, &idea_id, true).await?))
}

async fn take_back_vote(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(idea_id): Path<String>,
) -> ApiResult<VoteCount> {
    Ok(Json(household.vote_on_idea(&actor, &idea_id, false).await?))
}
