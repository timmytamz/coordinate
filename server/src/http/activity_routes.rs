use axum::extract::Path;
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};

use super::auth::InHousehold;
use super::errors::{ApiError, ApiResult};
use crate::activity::model::{ActivityEntry, ChangeReceipt, UndoReport};
use crate::activity::requests::ChangesToUndo;
use crate::coordinate::Coordinate;
use crate::members::access::HouseholdAccess;
use crate::notes::model::{ConversationNote, NoteDraft};

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/activity", get(activity))
        .route("/api/activity/{entry_id}/undo", post(undo))
        .route("/api/activity/undo-many", post(undo_many))
        .route("/api/notes", get(notes).post(post_note))
        .route("/api/notes/clear", post(clear_notes))
        .route("/api/notes/{note_id}", delete(clear_one_note))
}

async fn activity(
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
) -> ApiResult<Vec<ActivityEntry>> {
    Ok(Json(household.activity().await?))
}

async fn undo(
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
    Path(entry_id): Path<String>,
) -> ApiResult<ActivityEntry> {
    Ok(Json(household.undo(&entry_id).await?))
}

async fn notes(
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
) -> ApiResult<Vec<ConversationNote>> {
    Ok(Json(household.notes().await?))
}

async fn post_note(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Json(draft): Json<NoteDraft>,
) -> Result<StatusCode, ApiError> {
    household.post_note(&actor, draft).await?;
    Ok(StatusCode::CREATED)
}

async fn undo_many(
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
    Json(changes): Json<ChangesToUndo>,
) -> ApiResult<UndoReport> {
    Ok(Json(household.undo_changes(&changes.change_ids).await?))
}

async fn clear_notes(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
) -> ApiResult<ChangeReceipt> {
    Ok(Json(household.clear_agent_notes(&actor, None).await?))
}

async fn clear_one_note(
    InHousehold(HouseholdAccess { household, actor }): InHousehold,
    Path(note_id): Path<String>,
) -> ApiResult<ChangeReceipt> {
    Ok(Json(
        household.clear_agent_notes(&actor, Some(&note_id)).await?,
    ))
}
