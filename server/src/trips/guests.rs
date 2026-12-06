use super::access::{TripAccess, people_on};
use super::checks::short_text;
use super::invite_store::{
    InviteRow, NewInviteRow, forget_invite, invite_with_token, replace_invite,
};
use super::service::guest_agent_path;
use super::store::{
    NewGuestRow, guest_leaves, guests_on, insert_guest, load_trip, replace_guest_key,
};
use super::views::{InvitePreview, InviteView, JoinedTrip};
use crate::attempts::store::{attempts_since, record_attempt};
use crate::coordinate::Coordinate;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::ids::new_id;
use crate::platform::rows::stored_time;
use crate::platform::secrets::{fingerprint, random_token};

const TOKEN_LENGTH: usize = 32;
const MOST_GUESTS_ON_A_TRIP: usize = 20;
const MOST_JOINS_PER_NETWORK_AN_HOUR: i64 = 20;
const JOINING: &str = "trip-join";
const GUEST_COLOURS: [&str; 6] = ["mint", "lilac", "butter", "pink", "salmon", "sky"];
pub const LINK_NOT_WORKING: &str =
    "This trip invite has stopped working. Ask whoever invited you for a new link.";

fn link_not_working() -> HouseholdError {
    HouseholdError::NotFound(LINK_NOT_WORKING.into())
}

impl Coordinate {
    pub(crate) fn trip_invite_token(&self, trip_id: &str, nonce: &str) -> String {
        self.secret.sign(&format!("trip-invite:{trip_id}:{nonce}"))[..TOKEN_LENGTH].to_string()
    }

    pub async fn turn_on_trip_invite(&self, access: &TripAccess) -> HouseholdResult<InviteView> {
        access.only_for_the_household()?;
        let (nonce, view) = self
            .edit_trip(access, |_, trip| {
                let nonce = trip.invite_nonce.get_or_insert_with(random_token).clone();
                Ok(nonce)
            })
            .await?;
        let token = self.trip_invite_token(&access.trip_id, &nonce);
        let connection = self.database.lock().await;
        let still_on = load_trip(&connection, &access.trip_id)
            .await?
            .is_some_and(|stored| stored.trip.invite_nonce.as_deref() == Some(nonce.as_str()));
        if !still_on {
            return Err(link_not_working());
        }
        replace_invite(
            &connection,
            NewInviteRow {
                token_hash: &fingerprint(&token),
                trip_id: &access.trip_id,
                household_id: &access.household_id,
                invited_by: &access.author.name,
            },
        )
        .await?;
        Ok(view.invite.unwrap_or(InviteView {
            is_on: true,
            link_path: None,
        }))
    }

    pub async fn turn_off_trip_invite(&self, access: &TripAccess) -> HouseholdResult<()> {
        access.only_for_the_household()?;
        self.edit_trip(access, |_, trip| {
            trip.invite_nonce = None;
            Ok(())
        })
        .await?;
        forget_invite(&*self.database.lock().await, &access.trip_id).await
    }

    async fn invite_for(&self, token: &str) -> HouseholdResult<InviteRow> {
        if token.len() != TOKEN_LENGTH {
            return Err(link_not_working());
        }
        invite_with_token(&*self.database.lock().await, &fingerprint(token))
            .await?
            .ok_or_else(link_not_working)
    }

    pub async fn trip_invite_preview(&self, token: &str) -> HouseholdResult<InvitePreview> {
        let invite = self.invite_for(token).await?;
        let connection = self.database.lock().await;
        let stored = load_trip(&connection, &invite.trip_id)
            .await?
            .ok_or_else(link_not_working)?;
        let people = people_on(&connection, &stored).await?;
        Ok(InvitePreview {
            trip_name: stored.trip.name,
            place: stored.trip.place,
            starts_on: stored.trip.starts_on,
            ends_on: stored.trip.ends_on,
            colour: stored.trip.colour,
            invited_by: invite.invited_by,
            first_names: people
                .into_iter()
                .filter(|person| !person.has_left)
                .map(|person| {
                    person
                        .name
                        .split_whitespace()
                        .next()
                        .unwrap_or_default()
                        .to_string()
                })
                .collect(),
        })
    }

    async fn allow_another_join(&self, network: &str) -> HouseholdResult<()> {
        let connection = self.database.lock().await;
        let now = self.clock.now();
        let window = attempts_since(
            &connection,
            JOINING,
            network,
            now - chrono::Duration::hours(1),
        )
        .await?;
        if window.count >= MOST_JOINS_PER_NETWORK_AN_HOUR {
            return Err(HouseholdError::TooMany(
                "Too many trip joins from here. Try again in an hour.".into(),
            ));
        }
        record_attempt(&connection, JOINING, network, now).await
    }

    pub async fn join_trip(
        &self,
        token: &str,
        name: &str,
        network: &str,
    ) -> HouseholdResult<(String, JoinedTrip)> {
        let name = short_text(name)?;
        let invite = self.invite_for(token).await?;
        self.allow_another_join(network).await?;
        let connection = self.database.lock().await;
        let stored = load_trip(&connection, &invite.trip_id)
            .await?
            .ok_or_else(link_not_working)?;
        let guest_count = guests_on(&connection, &stored.trip.id)
            .await?
            .iter()
            .filter(|guest| !guest.has_left)
            .count();
        if guest_count >= MOST_GUESTS_ON_A_TRIP {
            return Err(HouseholdError::Conflict(
                "This trip is full: it can have up to 20 guests.".into(),
            ));
        }
        let (guest_id, key) = (new_id(), random_token());
        insert_guest(
            &connection,
            NewGuestRow {
                id: &guest_id,
                stored: &stored,
                name: &name,
                colour: GUEST_COLOURS[guest_count % GUEST_COLOURS.len()],
                key_hash: &fingerprint(&key),
                joined_at: &stored_time(self.clock.now()),
            },
        )
        .await?;
        let joined = JoinedTrip {
            trip_id: stored.trip.id,
            guest_id,
            agent_path: guest_agent_path(&key),
        };
        Ok((key, joined))
    }

    pub async fn take_guest_off_trip(
        &self,
        access: &TripAccess,
        guest_id: &str,
    ) -> HouseholdResult<()> {
        let is_leaving_themselves = access.author.person_id == guest_id;
        if !is_leaving_themselves {
            access.only_for_the_household()?;
        }
        let now = stored_time(self.clock.now());
        if !guest_leaves(
            &*self.database.lock().await,
            &access.trip_id,
            guest_id,
            &now,
        )
        .await?
        {
            return Err(HouseholdError::NotFound("That guest".into()));
        }
        Ok(())
    }

    pub async fn new_guest_key(&self, access: &TripAccess) -> HouseholdResult<(String, String)> {
        if !access.is_guest() {
            return Err(HouseholdError::Forbidden(
                "Only guests have a trip address.".into(),
            ));
        }
        let key = random_token();
        replace_guest_key(
            &*self.database.lock().await,
            &access.author.person_id,
            &fingerprint(&key),
        )
        .await?;
        Ok((guest_agent_path(&key), key))
    }
}
