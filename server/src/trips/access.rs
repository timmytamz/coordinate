use libsql::Connection;

use super::model::{Author, StoredTrip, TripPerson};
use super::store::{guest_with_key, guests_on, load_trip};
use crate::coordinate::Coordinate;
use crate::members::access::HouseholdAccess;
use crate::members::store::members_of;
use crate::platform::errors::{HouseholdError, HouseholdResult};
use crate::platform::secrets::fingerprint;

#[derive(Debug, Clone)]
pub struct TripAccess {
    pub trip_id: String,
    pub household_id: String,
    pub author: Author,
    pub guest_key: Option<String>,
}

impl TripAccess {
    pub fn is_guest(&self) -> bool {
        self.guest_key.is_some()
    }

    pub fn only_for_the_household(&self) -> HouseholdResult<()> {
        if self.is_guest() {
            return Err(HouseholdError::Forbidden(
                "Only people in the trip's home can do that.".into(),
            ));
        }
        Ok(())
    }
}

pub async fn people_on(
    connection: &Connection,
    stored: &StoredTrip,
) -> HouseholdResult<Vec<TripPerson>> {
    let members = members_of(connection, &stored.household_id).await?;
    let guests = guests_on(connection, &stored.trip.id).await?;
    let household = members.into_iter().map(|member| TripPerson {
        id: member.id,
        name: member.name,
        colour: member.colour,
        is_guest: false,
        has_left: false,
    });
    let guests = guests.into_iter().map(|guest| TripPerson {
        id: guest.id,
        name: guest.name,
        colour: guest.colour,
        is_guest: true,
        has_left: guest.has_left,
    });
    Ok(household.chain(guests).collect())
}

fn not_found() -> HouseholdError {
    HouseholdError::NotFound("That trip".into())
}

impl Coordinate {
    pub async fn trip_access_as_member(
        &self,
        access: &HouseholdAccess,
        trip_id: &str,
    ) -> HouseholdResult<TripAccess> {
        let stored = load_trip(&*self.database.lock().await, trip_id)
            .await?
            .filter(|stored| stored.household_id == access.household.id())
            .ok_or_else(not_found)?;
        Ok(TripAccess {
            trip_id: stored.trip.id,
            household_id: stored.household_id,
            author: Author {
                person_id: access.actor.member.id.clone(),
                name: access.actor.member.name.clone(),
                agent: access.actor.agent.clone(),
            },
            guest_key: None,
        })
    }

    pub async fn trip_access_as_guest(&self, key: &str) -> HouseholdResult<TripAccess> {
        let connection = self.database.lock().await;
        let guest = guest_with_key(&connection, &fingerprint(key))
            .await?
            .ok_or(HouseholdError::Unauthorised)?;
        let stored = load_trip(&connection, &guest.trip_id)
            .await?
            .ok_or(HouseholdError::Unauthorised)?;
        Ok(TripAccess {
            trip_id: guest.trip_id,
            household_id: stored.household_id,
            author: Author {
                person_id: guest.id,
                name: guest.name,
                agent: None,
            },
            guest_key: Some(key.to_string()),
        })
    }
}
