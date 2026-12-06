use axum::extract::{DefaultBodyLimit, Path, State};
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};

use super::auth::InHousehold;
use super::errors::{ApiError, ApiResult};
use super::public_address::public_origin;
use crate::coordinate::Coordinate;
use crate::talk::model::{
    AiLinkDraft, AiLinkStatus, ChangeLine, Chat, ChatSummary, OpenRouterFinish, OpenRouterStart,
    SaidDraft, SpeechDraft, TalkReply,
};

const LARGEST_TALK_REQUEST_BYTES: usize = 32 * 1024;
const SPOKEN_AUDIO: &str = "audio/mpeg";

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/talk/ai", get(link_status).put(link).delete(unlink))
        .route("/api/talk/openrouter/start", post(start_openrouter))
        .route("/api/talk/openrouter/finish", post(finish_openrouter))
        .route("/api/talk/said", post(said))
        .route("/api/talk/chats", get(chats).delete(forget_chats))
        .route("/api/talk/chats/{chat_id}", get(chat))
        .route("/api/talk/waiting/{waiting_id}/yes", post(waiting_yes))
        .route("/api/talk/waiting/{waiting_id}/no", post(waiting_no))
        .route("/api/talk/speech", post(speech))
        .layer(DefaultBodyLimit::max(LARGEST_TALK_REQUEST_BYTES))
}

async fn link_status(
    State(coordinate): State<Coordinate>,
    InHousehold(access): InHousehold,
) -> ApiResult<AiLinkStatus> {
    Ok(Json(coordinate.ai_link_status(&access).await?))
}

async fn link(
    State(coordinate): State<Coordinate>,
    InHousehold(access): InHousehold,
    Json(draft): Json<AiLinkDraft>,
) -> ApiResult<AiLinkStatus> {
    Ok(Json(coordinate.link_ai(&access, draft).await?))
}

async fn unlink(
    State(coordinate): State<Coordinate>,
    InHousehold(access): InHousehold,
) -> Result<StatusCode, ApiError> {
    coordinate.unlink_ai(&access).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn start_openrouter(
    State(coordinate): State<Coordinate>,
    InHousehold(access): InHousehold,
    headers: HeaderMap,
) -> ApiResult<OpenRouterStart> {
    Ok(Json(
        coordinate
            .start_openrouter_sign_in(&access, &public_origin(&headers))
            .await?,
    ))
}

async fn finish_openrouter(
    State(coordinate): State<Coordinate>,
    InHousehold(access): InHousehold,
    Json(finish): Json<OpenRouterFinish>,
) -> ApiResult<AiLinkStatus> {
    Ok(Json(
        coordinate
            .finish_openrouter_sign_in(&access, &finish.code)
            .await?,
    ))
}

async fn said(
    State(coordinate): State<Coordinate>,
    InHousehold(access): InHousehold,
    Json(draft): Json<SaidDraft>,
) -> ApiResult<TalkReply> {
    Ok(Json(coordinate.say(&access, draft).await?))
}

async fn chats(
    State(coordinate): State<Coordinate>,
    InHousehold(access): InHousehold,
) -> ApiResult<Vec<ChatSummary>> {
    Ok(Json(coordinate.my_chats(&access).await?))
}

async fn chat(
    State(coordinate): State<Coordinate>,
    InHousehold(access): InHousehold,
    Path(chat_id): Path<String>,
) -> ApiResult<Chat> {
    Ok(Json(coordinate.my_chat(&access, &chat_id).await?))
}

async fn forget_chats(
    State(coordinate): State<Coordinate>,
    InHousehold(access): InHousehold,
) -> Result<StatusCode, ApiError> {
    coordinate.forget_my_chats(&access).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn waiting_yes(
    State(coordinate): State<Coordinate>,
    InHousehold(access): InHousehold,
    Path(waiting_id): Path<String>,
) -> ApiResult<Vec<ChangeLine>> {
    Ok(Json(
        coordinate
            .answer_waiting_change(&access, &waiting_id, true)
            .await?,
    ))
}

async fn waiting_no(
    State(coordinate): State<Coordinate>,
    InHousehold(access): InHousehold,
    Path(waiting_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    coordinate
        .answer_waiting_change(&access, &waiting_id, false)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn speech(
    State(coordinate): State<Coordinate>,
    InHousehold(access): InHousehold,
    Json(draft): Json<SpeechDraft>,
) -> Result<Response, ApiError> {
    let audio = coordinate.speak(&access, draft).await?;
    Ok(([(CONTENT_TYPE, SPOKEN_AUDIO)], audio).into_response())
}
