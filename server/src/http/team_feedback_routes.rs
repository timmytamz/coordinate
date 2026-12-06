use axum::extract::{DefaultBodyLimit, Path, Query};
use axum::http::header::{CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{delete, get, patch, post};
use axum::{Json, Router};

use super::caller::Caller;
use super::errors::{ApiError, ApiResult};
use super::session_cookie::SignedInAccount;
use crate::coordinate::Coordinate;
use crate::feedback::team_delivery::{
    REMOVAL_KEY_HEADER, TEAM_FEEDBACK_PATH, TeamReceipt, TeamSubmission, VOTER_HEADER,
};
use crate::team_feedback::model::{
    BoardQuery, IdeasBoard, InboxAccess, InboxFilter, SharedFeedback, TeamInbox, TriageChanges,
    VoteCount,
};
use crate::team_feedback::spreadsheet::shared_feedback_spreadsheet;

const LARGEST_SHARED_FEEDBACK_BYTES: usize = 16 * 1024;
const BOARD_PATH: &str = "/api/team-feedback/board";
const SPREADSHEET_NAME: &str = "attachment; filename=\"coordinate-feedback.csv\"";

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route(TEAM_FEEDBACK_PATH, post(receive).get(inbox))
        .route("/api/team-feedback/access", get(access))
        .route("/api/team-feedback/spreadsheet", get(spreadsheet))
        .route(
            "/api/team-feedback/{feedback_id}",
            patch(triage).delete(withdraw),
        )
        .route(BOARD_PATH, get(board))
        .route(&format!("{BOARD_PATH}/votes"), delete(forget_voter))
        .route(
            &format!("{BOARD_PATH}/{{idea_id}}/vote"),
            post(vote).delete(take_back_vote),
        )
        .route(
            "/api/team-feedback/{feedback_id}/board",
            delete(take_off_board),
        )
        .layer(DefaultBodyLimit::max(LARGEST_SHARED_FEEDBACK_BYTES))
}

async fn receive(
    axum::extract::State(coordinate): axum::extract::State<Coordinate>,
    caller: Caller,
    Json(submission): Json<TeamSubmission>,
) -> Result<(StatusCode, Json<TeamReceipt>), ApiError> {
    let receipt = coordinate
        .receive_team_feedback(&caller.network, submission)
        .await?;
    Ok((StatusCode::CREATED, Json(receipt)))
}

async fn withdraw(
    axum::extract::State(coordinate): axum::extract::State<Coordinate>,
    Path(feedback_id): Path<String>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    coordinate
        .withdraw_team_feedback(&feedback_id, header(&headers, REMOVAL_KEY_HEADER))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

fn header<'headers>(headers: &'headers HeaderMap, name: &str) -> &'headers str {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
}

async fn board(
    axum::extract::State(coordinate): axum::extract::State<Coordinate>,
    headers: HeaderMap,
    Query(query): Query<BoardQuery>,
) -> ApiResult<IdeasBoard> {
    let voter = Some(header(&headers, VOTER_HEADER)).filter(|voter| !voter.is_empty());
    Ok(Json(coordinate.ideas_board(voter, query).await?))
}

async fn vote(
    axum::extract::State(coordinate): axum::extract::State<Coordinate>,
    caller: Caller,
    Path(idea_id): Path<String>,
    headers: HeaderMap,
) -> ApiResult<VoteCount> {
    let voter = header(&headers, VOTER_HEADER);
    Ok(Json(
        coordinate
            .vote_on_idea(&caller.network, voter, &idea_id, true)
            .await?,
    ))
}

async fn take_back_vote(
    axum::extract::State(coordinate): axum::extract::State<Coordinate>,
    caller: Caller,
    Path(idea_id): Path<String>,
    headers: HeaderMap,
) -> ApiResult<VoteCount> {
    let voter = header(&headers, VOTER_HEADER);
    Ok(Json(
        coordinate
            .vote_on_idea(&caller.network, voter, &idea_id, false)
            .await?,
    ))
}

async fn forget_voter(
    axum::extract::State(coordinate): axum::extract::State<Coordinate>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    coordinate
        .forget_board_voter(header(&headers, VOTER_HEADER))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn take_off_board(
    axum::extract::State(coordinate): axum::extract::State<Coordinate>,
    Path(feedback_id): Path<String>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    coordinate
        .take_idea_off_board(&feedback_id, header(&headers, REMOVAL_KEY_HEADER))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn access(
    axum::extract::State(coordinate): axum::extract::State<Coordinate>,
    signed_in: SignedInAccount,
) -> ApiResult<InboxAccess> {
    Ok(Json(InboxAccess {
        can_read_team_feedback: coordinate.is_team_inbox_admin(&signed_in.account.email),
    }))
}

async fn inbox(
    axum::extract::State(coordinate): axum::extract::State<Coordinate>,
    signed_in: SignedInAccount,
    Query(filter): Query<InboxFilter>,
) -> ApiResult<TeamInbox> {
    Ok(Json(
        coordinate
            .team_inbox(&signed_in.account.email, filter)
            .await?,
    ))
}

async fn spreadsheet(
    axum::extract::State(coordinate): axum::extract::State<Coordinate>,
    signed_in: SignedInAccount,
    Query(filter): Query<InboxFilter>,
) -> Result<impl IntoResponse, ApiError> {
    let feedback = coordinate
        .shared_feedback_matching(&signed_in.account.email, &filter)
        .await?;
    Ok((
        [
            (CONTENT_TYPE, "text/csv; charset=utf-8"),
            (CONTENT_DISPOSITION, SPREADSHEET_NAME),
            (CACHE_CONTROL, "no-store"),
        ],
        shared_feedback_spreadsheet(&feedback),
    ))
}

async fn triage(
    axum::extract::State(coordinate): axum::extract::State<Coordinate>,
    signed_in: SignedInAccount,
    Path(feedback_id): Path<String>,
    Json(changes): Json<TriageChanges>,
) -> ApiResult<SharedFeedback> {
    Ok(Json(
        coordinate
            .triage_shared_feedback(&signed_in.account.email, &feedback_id, changes)
            .await?,
    ))
}
