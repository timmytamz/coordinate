use libsql::{Connection, params};

use crate::attempts::limits::WRONG_PASSWORDS_BY_EMAIL;
use crate::attempts::model::Subject;
use crate::coordinate::Coordinate;
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::{fetch_optional, stored_time};

const KNOWN_NETWORK_PURPOSE: &str = "known-sign-in-network";

pub(super) fn wrong_passwords_for(email: &str) -> Subject<'_> {
    Subject {
        limit: WRONG_PASSWORDS_BY_EMAIL,
        who: email,
    }
}

impl Coordinate {
    fn known_network_key(&self, email: &str, network: &str) -> String {
        self.secret
            .sign(&format!("{KNOWN_NETWORK_PURPOSE}|{email}|{network}"))
    }

    pub(super) async fn remember_sign_in_network(
        &self,
        connection: &Connection,
        email: &str,
        network: &str,
    ) -> HouseholdResult<()> {
        connection
            .execute(
                "INSERT INTO known_sign_in_networks (email_and_network_key, last_used_at) VALUES (?1, ?2) ON CONFLICT (email_and_network_key) DO UPDATE SET last_used_at = ?2",
                params![self.known_network_key(email, network), stored_time(self.clock.now())],
            )
            .await?;
        Ok(())
    }

    pub(super) async fn has_signed_in_from(
        &self,
        connection: &Connection,
        email: &str,
        network: &str,
    ) -> HouseholdResult<bool> {
        let found = fetch_optional(
            connection,
            "SELECT 1 FROM known_sign_in_networks WHERE email_and_network_key = ?1",
            params![self.known_network_key(email, network)],
            |row| Ok(row.get::<i64>(0)?),
        )
        .await?;
        Ok(found.is_some())
    }
}
