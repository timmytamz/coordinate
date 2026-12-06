use serde::Deserialize;
use serde_json::{Value, json};

use super::agent_context::AgentContext;
use super::tool_calls::{ToolOutcome, as_text, parse};
use crate::coordinate::Coordinate;
use crate::members::access::HouseholdAccess;
use crate::platform::errors::HouseholdResult;
use crate::trips::access::TripAccess;
use crate::trips::model::TripList;
use crate::trips::removing::{put_back, remove};
use crate::trips::requests::{
    Booked, IdeaOnADay, NewCost, NewIdea, NewPackingItem, NewPayment, NewPlan, NewTrip, Packed,
    PutBack, TripChanges, Vote,
};

#[derive(Deserialize)]
struct TripChoice {
    trip_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EntryChoice {
    list: TripList,
    entry_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlanBooking {
    plan_id: String,
    #[serde(flatten)]
    booked: Booked,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ItemPacking {
    item_id: String,
    #[serde(flatten)]
    packed: Packed,
}

#[derive(Deserialize)]
struct IdeaVote {
    idea_id: String,
    #[serde(flatten)]
    vote: Vote,
}

#[derive(Deserialize)]
struct IdeaMove {
    idea_id: String,
    #[serde(flatten)]
    when: IdeaOnADay,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GuestChoice {
    guest_id: String,
}

fn without_trip_id(mut arguments: Value) -> Value {
    if let Some(fields) = arguments.as_object_mut() {
        fields.remove("trip_id");
    }
    if arguments.is_null() {
        json!({})
    } else {
        arguments
    }
}

async fn edited<Outcome>(
    coordinate: &Coordinate,
    access: &TripAccess,
    change: impl FnOnce(
        &crate::trips::editing::Editor,
        &mut crate::trips::model::Trip,
    ) -> HouseholdResult<Outcome>,
) -> HouseholdResult<String> {
    Ok(as_text(&coordinate.edit_trip(access, change).await?.1))
}

pub async fn call_on_trip(
    coordinate: &Coordinate,
    access: &TripAccess,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    let arguments = without_trip_id(arguments);
    let answer = match tool_name {
        "read_trip" => as_text(&coordinate.trip_view(access).await?),
        "add_trip_plan" => {
            let plan: NewPlan = parse(arguments)?;
            edited(coordinate, access, |editor, trip| {
                editor.add_plan(trip, plan)
            })
            .await?
        }
        "mark_trip_plan_booked" => {
            let choice: PlanBooking = parse(arguments)?;
            edited(coordinate, access, |editor, trip| {
                editor.book(trip, &choice.plan_id, choice.booked.is_booked)
            })
            .await?
        }
        "add_trip_cost" => {
            let cost: NewCost = parse(arguments)?;
            edited(coordinate, access, |editor, trip| {
                editor.add_cost(trip, cost)
            })
            .await?
        }
        "add_trip_payment" => {
            let payment: NewPayment = parse(arguments)?;
            edited(coordinate, access, |editor, trip| {
                editor.add_payment(trip, payment)
            })
            .await?
        }
        "add_trip_packing" => {
            let item: NewPackingItem = parse(arguments)?;
            edited(coordinate, access, |editor, trip| {
                editor.add_packing(trip, item)
            })
            .await?
        }
        "tick_trip_packing" => {
            let choice: ItemPacking = parse(arguments)?;
            edited(coordinate, access, |editor, trip| {
                editor.pack(trip, &choice.item_id, choice.packed.is_packed)
            })
            .await?
        }
        "add_trip_idea" => {
            let idea: NewIdea = parse(arguments)?;
            edited(coordinate, access, |editor, trip| {
                editor.add_idea(trip, idea)
            })
            .await?
        }
        "vote_for_trip_idea" => {
            let choice: IdeaVote = parse(arguments)?;
            edited(coordinate, access, |editor, trip| {
                editor.vote(trip, &choice.idea_id, choice.vote.is_voting)
            })
            .await?
        }
        "put_trip_idea_on_a_day" => {
            let choice: IdeaMove = parse(arguments)?;
            edited(coordinate, access, |editor, trip| {
                editor.idea_onto_day(trip, &choice.idea_id, choice.when)
            })
            .await?
        }
        "remove_from_trip" => {
            let choice: EntryChoice = parse(arguments)?;
            let (removed, _) = coordinate
                .edit_trip(access, |_, trip| {
                    remove(trip, choice.list, &choice.entry_id)
                })
                .await?;
            as_text(&json!({ "removed": removed }))
        }
        "put_back_on_trip" => {
            let PutBack { entry } = parse(arguments)?;
            edited(coordinate, access, |_, trip| put_back(trip, &entry)).await?
        }
        _ => return Ok(ToolOutcome::UnknownTool),
    };
    Ok(ToolOutcome::Answer(answer))
}

pub async fn call_for_member(
    context: &AgentContext,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    let coordinate = &context.coordinate;
    let household_access = HouseholdAccess {
        household: context.household.clone(),
        actor: context.actor.clone(),
    };
    match tool_name {
        "list_trips" => {
            return Ok(ToolOutcome::Answer(as_text(
                &coordinate.trips_for(context.household.id()).await?,
            )));
        }
        "start_trip" => {
            let new_trip: NewTrip = parse(arguments)?;
            return Ok(ToolOutcome::Answer(as_text(
                &coordinate.start_trip(&household_access, new_trip).await?,
            )));
        }
        _ => {}
    }
    let Ok(TripChoice { trip_id }) = serde_json::from_value::<TripChoice>(arguments.clone()) else {
        return call_without_trip(tool_name);
    };
    let access = coordinate
        .trip_access_as_member(&household_access, &trip_id)
        .await?;
    let answer = match tool_name {
        "change_trip" => as_text(
            &coordinate
                .change_trip(&access, parse::<TripChanges>(without_trip_id(arguments))?)
                .await?,
        ),
        "delete_trip" => {
            coordinate.delete_trip(&access).await?;
            "Deleted the trip.".to_string()
        }
        "trip_invite_link" => as_text(&coordinate.turn_on_trip_invite(&access).await?),
        "stop_trip_invite_link" => {
            coordinate.turn_off_trip_invite(&access).await?;
            "The invite link is off. Guests already in stay.".to_string()
        }
        "remove_trip_guest" => {
            let GuestChoice { guest_id } = parse(without_trip_id(arguments))?;
            coordinate.take_guest_off_trip(&access, &guest_id).await?;
            "They're off the trip.".to_string()
        }
        _ => return call_on_trip(coordinate, &access, tool_name, arguments).await,
    };
    Ok(ToolOutcome::Answer(answer))
}

fn call_without_trip(tool_name: &str) -> HouseholdResult<ToolOutcome> {
    let needs_a_trip = super::trip_catalogue::household_trip_tools()
        .iter()
        .any(|tool| tool["name"].as_str() == Some(tool_name));
    if needs_a_trip {
        return crate::platform::errors::invalid("Give trip_id, from list_trips.");
    }
    Ok(ToolOutcome::UnknownTool)
}
