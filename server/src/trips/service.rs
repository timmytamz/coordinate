use libsql::Connection;

use super::access::{TripAccess, people_on};
use super::checks::{dates_in_order, optional_detail, short_text};
use super::editing::Editor;
use super::model::{StoredTrip, Trip};
use super::requests::{NewTrip, TripChanges};
use super::store::{guests_on, load_trip, save_trip, trips_of};
use super::view_building::{ViewContext, build_view, summarise};
use super::views::{InviteView, TripSummary, TripView, Viewer};
use crate::activity::model::ChangeReceipt;
use crate::coordinate::Coordinate;
use crate::members::access::HouseholdAccess;
use crate::members::store::members_of;
use crate::platform::errors::{HouseholdError, HouseholdResult, invalid};
use crate::platform::ids::new_id;

const HOME_CURRENCY: &str = "AUD";

fn currency_code(typed: Option<String>) -> HouseholdResult<String> {
    let code = typed
        .unwrap_or_else(|| HOME_CURRENCY.to_string())
        .trim()
        .to_uppercase();
    if code.len() != 3 || !code.chars().all(|letter| letter.is_ascii_uppercase()) {
        return invalid("Give the currency as a 3-letter code, like AUD.");
    }
    Ok(code)
}

pub fn guest_agent_path(key: &str) -> String {
    format!("/mcp/trip/{key}")
}

impl Coordinate {
    pub async fn trips_for(&self, household_id: &str) -> HouseholdResult<Vec<TripSummary>> {
        let connection = self.database.lock().await;
        let today = self.clock.now().date();
        let household_count = members_of(&connection, household_id).await?.len();
        let mut summaries = Vec::new();
        for trip in trips_of(&connection, household_id).await? {
            let guest_count = guests_on(&connection, &trip.id).await?.len();
            summaries.push(summarise(&trip, household_count + guest_count, today));
        }
        summaries.sort_by_key(|summary| (summary.is_over, summary.starts_on));
        Ok(summaries)
    }

    pub async fn start_trip(
        &self,
        access: &HouseholdAccess,
        new_trip: NewTrip,
    ) -> HouseholdResult<TripView> {
        let trip = Trip {
            id: new_id(),
            name: short_text(&new_trip.name)?,
            place: optional_detail(new_trip.place)?,
            starts_on: new_trip.starts_on,
            ends_on: new_trip.ends_on,
            colour: new_trip.colour.unwrap_or_default(),
            currency: currency_code(new_trip.currency)?,
            invite_nonce: None,
            plans: Vec::new(),
            costs: Vec::new(),
            payments: Vec::new(),
            packing: Vec::new(),
            ideas: Vec::new(),
            recently_removed: Vec::new(),
        };
        dates_in_order(&trip)?;
        save_trip(&*self.database.lock().await, access.household.id(), &trip).await?;
        let trip_access = self.trip_access_as_member(access, &trip.id).await?;
        self.trip_view(&trip_access).await
    }

    async fn stored_trip(
        &self,
        connection: &Connection,
        access: &TripAccess,
    ) -> HouseholdResult<StoredTrip> {
        load_trip(connection, &access.trip_id)
            .await?
            .filter(|stored| stored.household_id == access.household_id)
            .ok_or_else(|| HouseholdError::NotFound("That trip".into()))
    }

    async fn view_of(
        &self,
        connection: &Connection,
        stored: &StoredTrip,
        access: &TripAccess,
    ) -> HouseholdResult<TripView> {
        let invite = match access.is_guest() {
            true => None,
            false => Some(self.invite_view(&stored.trip)),
        };
        let context = ViewContext {
            people: people_on(connection, stored).await?,
            viewer: Viewer {
                person_id: access.author.person_id.clone(),
                is_guest: access.is_guest(),
            },
            today: self.clock.now().date(),
            invite,
            agent_path: access.guest_key.as_deref().map(guest_agent_path),
        };
        Ok(build_view(&stored.trip, context))
    }

    pub(crate) fn invite_view(&self, trip: &Trip) -> InviteView {
        InviteView {
            is_on: trip.invite_nonce.is_some(),
            link_path: trip
                .invite_nonce
                .as_deref()
                .map(|nonce| format!("/t/{}", self.trip_invite_token(&trip.id, nonce))),
        }
    }

    pub async fn trip_view(&self, access: &TripAccess) -> HouseholdResult<TripView> {
        let connection = self.database.lock().await;
        let stored = self.stored_trip(&connection, access).await?;
        self.view_of(&connection, &stored, access).await
    }

    pub async fn edit_trip<Outcome>(
        &self,
        access: &TripAccess,
        change: impl FnOnce(&Editor, &mut Trip) -> HouseholdResult<Outcome>,
    ) -> HouseholdResult<(Outcome, TripView)> {
        let connection = self.database.lock().await;
        let mut stored = self.stored_trip(&connection, access).await?;
        let editor = Editor {
            author: access.author.clone(),
            people: people_on(&connection, &stored).await?,
        };
        let outcome = change(&editor, &mut stored.trip)?;
        save_trip(&connection, &stored.household_id, &stored.trip).await?;
        let view = self.view_of(&connection, &stored, access).await?;
        Ok((outcome, view))
    }

    pub async fn change_trip(
        &self,
        access: &TripAccess,
        changes: TripChanges,
    ) -> HouseholdResult<TripView> {
        access.only_for_the_household()?;
        let (_, view) = self
            .edit_trip(access, |_, trip| {
                if let Some(name) = &changes.name {
                    trip.name = short_text(name)?;
                }
                if changes.place.is_some() {
                    trip.place = optional_detail(changes.place)?;
                }
                trip.starts_on = changes.starts_on.unwrap_or(trip.starts_on);
                trip.ends_on = changes.ends_on.unwrap_or(trip.ends_on);
                trip.colour = changes.colour.unwrap_or(trip.colour);
                dates_in_order(trip)
            })
            .await?;
        Ok(view)
    }

    pub async fn delete_trip(
        &self,
        access: &TripAccess,
        household_access: &HouseholdAccess,
    ) -> HouseholdResult<ChangeReceipt> {
        access.only_for_the_household()?;
        household_access
            .household
            .delete_trip(&household_access.actor, &access.trip_id)
            .await
    }
}
