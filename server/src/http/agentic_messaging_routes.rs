use axum::extract::Path;
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};

use super::auth::InHousehold;
use super::errors::{ApiError, ApiResult};
use crate::agentic_messaging::model::{
    MessageDraft, MessageFilter, MessageLog, MessageThread, Messages, PostedMessage, ReplyText,
};
use crate::agent_seats::plan_model::{RunsOnChoice, ThreadRunning};
use crate::coordinate::Coordinate;
use crate::members::access::HouseholdAccess;

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/messages", get(messages).post(post_message))
        .route("/api/messages/log", get(message_log))
        .route("/api/messages/{id}", get(thread).delete(remove))
        .route("/api/messages/{id}/replies", post(reply))
        .route("/api/messages/{id}/ok", post(give_ok))
        .route("/api/messages/{id}/answer", post(answer))
        .route("/api/messages/{id}/agents-run-on", put(choose_runs_on))
}

async fn messages(
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
) -> ApiResult<Messages> {
    Ok(Json(household.messages(MessageFilter::default()).await?))
}

async fn message_log(
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
) -> ApiResult<MessageLog> {
    Ok(Json(household.message_log().await?))
}

async fn thread(
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
    Path(id): Path<String>,
) -> ApiResult<MessageThread> {
    Ok(Json(household.message_thread(&id).await?))
}

async fn post_message(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(draft): Json<MessageDraft>,
) -> Result<(StatusCode, Json<PostedMessage>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(household.post_message(&actor, draft).await?),
    ))
}

async fn reply(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(id): Path<String>,
    Json(reply): Json<ReplyText>,
) -> Result<(StatusCode, Json<PostedMessage>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(household.reply_to_message(&actor, &id, &reply.text).await?),
    ))
}

async fn give_ok(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    household.give_ok_to_task(&actor, &id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    household.remove_message(&actor, &id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn answer(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(id): Path<String>,
    Json(reply): Json<ReplyText>,
) -> Result<(StatusCode, Json<PostedMessage>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(household.answer_question(&actor, &id, &reply.text).await?),
    ))
}

async fn choose_runs_on(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(id): Path<String>,
    Json(choice): Json<RunsOnChoice>,
) -> ApiResult<ThreadRunning> {
    Ok(Json(
        household
            .choose_how_agents_run(&actor, &id, choice.agents_run_on)
            .await?,
    ))
}
