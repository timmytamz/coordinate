use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};

use super::auth::InHousehold;
use super::errors::{ApiError, ApiResult};
use super::trip_access::OnTrip;
use crate::activity::model::ChangeReceipt;
use crate::coordinate::Coordinate;
use crate::members::access::HouseholdAccess;
use crate::trips::access::TripAccess;
use crate::trips::model::{TripEntry, TripList};
use crate::trips::removing::{put_back, remove};
use crate::trips::requests::{
    Booked, IdeaOnADay, NewCost, NewIdea, NewPackingItem, NewPayment, NewPlan, NewTrip, Packed,
    PutBack, TripChanges, Vote,
};
use crate::trips::views::{InviteView, RemovedEntry, TripSummary, TripView};

pub fn routes() -> Router<Coordinate> {
    Router::new()
        .route("/api/trips", get(list).post(start))
        .route(
            "/api/trips/{trip_id}",
            get(show).patch(change).delete(forget),
        )
        .route("/api/trips/{trip_id}/plans", post(add_plan))
        .route("/api/trips/{trip_id}/costs", post(add_cost))
        .route("/api/trips/{trip_id}/payments", post(add_payment))
        .route("/api/trips/{trip_id}/packing", post(add_packing))
        .route("/api/trips/{trip_id}/ideas", post(add_idea))
        .route("/api/trips/{trip_id}/plans/{plan_id}/booked", put(book))
        .route(
            "/api/trips/{trip_id}/packing/{item_id}",
            put(pack).delete(take_out_packing),
        )
        .route("/api/trips/{trip_id}/ideas/{idea_id}/vote", put(vote))
        .route(
            "/api/trips/{trip_id}/ideas/{idea_id}/plan",
            post(idea_onto_day),
        )
        .route("/api/trips/{trip_id}/{list}/{entry_id}", delete(take_out))
        .route("/api/trips/{trip_id}/put-back", post(bring_back))
        .route(
            "/api/trips/{trip_id}/invite",
            post(invite).delete(stop_invite),
        )
}

type TripReply = ApiResult<TripView>;

async fn list(
    State(coordinate): State<Coordinate>,
    InHousehold(HouseholdAccess { household, .. }): InHousehold,
) -> ApiResult<Vec<TripSummary>> {
    Ok(Json(coordinate.trips_for(household.id()).await?))
}

async fn start(
    State(coordinate): State<Coordinate>,
    InHousehold(access): InHousehold,
    Json(new_trip): Json<NewTrip>,
) -> Result<(StatusCode, Json<TripView>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(coordinate.start_trip(&access, new_trip).await?),
    ))
}

async fn show(State(coordinate): State<Coordinate>, OnTrip(access): OnTrip) -> TripReply {
    Ok(Json(coordinate.trip_view(&access).await?))
}

async fn change(
    State(coordinate): State<Coordinate>,
    OnTrip(access): OnTrip,
    Json(changes): Json<TripChanges>,
) -> TripReply {
    Ok(Json(coordinate.change_trip(&access, changes).await?))
}

async fn forget(
    State(coordinate): State<Coordinate>,
    OnTrip(access): OnTrip,
    in_household: Result<InHousehold, ApiError>,
) -> ApiResult<ChangeReceipt> {
    access.only_for_the_household()?;
    let InHousehold(household_access) = in_household?;
    Ok(Json(
        coordinate.delete_trip(&access, &household_access).await?,
    ))
}

async fn add_plan(
    State(coordinate): State<Coordinate>,
    OnTrip(access): OnTrip,
    Json(plan): Json<NewPlan>,
) -> TripReply {
    Ok(Json(
        coordinate
            .edit_trip(&access, |editor, trip| editor.add_plan(trip, plan))
            .await?
            .1,
    ))
}

async fn add_cost(
    State(coordinate): State<Coordinate>,
    OnTrip(access): OnTrip,
    Json(cost): Json<NewCost>,
) -> TripReply {
    Ok(Json(
        coordinate
            .edit_trip(&access, |editor, trip| editor.add_cost(trip, cost))
            .await?
            .1,
    ))
}

async fn add_payment(
    State(coordinate): State<Coordinate>,
    OnTrip(access): OnTrip,
    Json(payment): Json<NewPayment>,
) -> TripReply {
    Ok(Json(
        coordinate
            .edit_trip(&access, |editor, trip| editor.add_payment(trip, payment))
            .await?
            .1,
    ))
}

async fn add_packing(
    State(coordinate): State<Coordinate>,
    OnTrip(access): OnTrip,
    Json(item): Json<NewPackingItem>,
) -> TripReply {
    Ok(Json(
        coordinate
            .edit_trip(&access, |editor, trip| editor.add_packing(trip, item))
            .await?
            .1,
    ))
}

async fn add_idea(
    State(coordinate): State<Coordinate>,
    OnTrip(access): OnTrip,
    Json(idea): Json<NewIdea>,
) -> TripReply {
    Ok(Json(
        coordinate
            .edit_trip(&access, |editor, trip| editor.add_idea(trip, idea))
            .await?
            .1,
    ))
}

async fn book(
    State(coordinate): State<Coordinate>,
    OnTrip(access): OnTrip,
    Path((_, plan_id)): Path<(String, String)>,
    Json(booked): Json<Booked>,
) -> TripReply {
    Ok(Json(
        coordinate
            .edit_trip(&access, |editor, trip| {
                editor.book(trip, &plan_id, booked.is_booked)
            })
            .await?
            .1,
    ))
}

async fn pack(
    State(coordinate): State<Coordinate>,
    OnTrip(access): OnTrip,
    Path((_, item_id)): Path<(String, String)>,
    Json(packed): Json<Packed>,
) -> TripReply {
    Ok(Json(
        coordinate
            .edit_trip(&access, |editor, trip| {
                editor.pack(trip, &item_id, packed.is_packed)
            })
            .await?
            .1,
    ))
}

async fn vote(
    State(coordinate): State<Coordinate>,
    OnTrip(access): OnTrip,
    Path((_, idea_id)): Path<(String, String)>,
    Json(vote): Json<Vote>,
) -> TripReply {
    Ok(Json(
        coordinate
            .edit_trip(&access, |editor, trip| {
                editor.vote(trip, &idea_id, vote.is_voting)
            })
            .await?
            .1,
    ))
}

async fn idea_onto_day(
    State(coordinate): State<Coordinate>,
    OnTrip(access): OnTrip,
    Path((_, idea_id)): Path<(String, String)>,
    Json(when): Json<IdeaOnADay>,
) -> TripReply {
    Ok(Json(
        coordinate
            .edit_trip(&access, |editor, trip| {
                editor.idea_onto_day(trip, &idea_id, when)
            })
            .await?
            .1,
    ))
}

async fn take_out(
    State(coordinate): State<Coordinate>,
    OnTrip(access): OnTrip,
    Path((_, list, entry_id)): Path<(String, TripList, String)>,
) -> ApiResult<RemovedEntry> {
    remove_entry(&coordinate, &access, list, &entry_id).await
}

async fn take_out_packing(
    State(coordinate): State<Coordinate>,
    OnTrip(access): OnTrip,
    Path((_, item_id)): Path<(String, String)>,
) -> ApiResult<RemovedEntry> {
    remove_entry(&coordinate, &access, TripList::Packing, &item_id).await
}

async fn remove_entry(
    coordinate: &Coordinate,
    access: &TripAccess,
    list: TripList,
    entry_id: &str,
) -> ApiResult<RemovedEntry> {
    let (removed, _) = coordinate
        .edit_trip(access, |_, trip| remove(trip, list, entry_id))
        .await?;
    Ok(Json(RemovedEntry { removed }))
}

async fn bring_back(
    State(coordinate): State<Coordinate>,
    OnTrip(access): OnTrip,
    Json(PutBack { entry }): Json<PutBack>,
) -> TripReply {
    let entry: TripEntry = entry;
    Ok(Json(
        coordinate
            .edit_trip(&access, |_, trip| put_back(trip, &entry))
            .await?
            .1,
    ))
}

async fn invite(
    State(coordinate): State<Coordinate>,
    OnTrip(access): OnTrip,
) -> ApiResult<InviteView> {
    Ok(Json(coordinate.turn_on_trip_invite(&access).await?))
}

async fn stop_invite(
    State(coordinate): State<Coordinate>,
    OnTrip(access): OnTrip,
) -> Result<StatusCode, ApiError> {
    coordinate.turn_off_trip_invite(&access).await?;
    Ok(StatusCode::NO_CONTENT)
}
