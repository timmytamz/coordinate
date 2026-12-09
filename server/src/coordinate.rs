use std::sync::{Arc, Mutex};

use chrono::NaiveDateTime;
use libsql::params;

use crate::add_ons::AddOn;
use crate::add_ons::installed::AddOns;
use crate::feedback::team_delivery::{TeamDelivery, TeamFeedbackTransport};
use crate::household::Household;
use crate::households::model::Hosting;
use crate::members::model::TunnelStatus;
use crate::notifications::push::{Push, PushTransport, WebPushTransport};
use crate::notifications::vapid::PushKeys;
use crate::platform::clock::Clock;
use crate::platform::database::Database;
use crate::platform::errors::HouseholdResult;
use crate::platform::passwords::PasswordGuard;
use crate::platform::rows::fetch_optional;
use crate::platform::secrets::{ServerSecret, random_token};
use crate::releases::built_in::built_in_releases;
use crate::releases::release::ProductReleases;
use crate::talk::transport::{AiTransport, WebAiTransport};
use crate::team_feedback::admins::TeamInboxAdmins;

const SECRET_SETTING: &str = "server_secret";
const SECRET_FROM_ENVIRONMENT: &str = "COORDINATE_SECRET";
const SHORTEST_SECRET: usize = 32;

#[derive(Clone)]
pub struct Coordinate {
    pub(crate) database: Database,
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) secret: ServerSecret,
    pub(crate) ai: Arc<dyn AiTransport>,
    pub(crate) passwords: PasswordGuard,
    pub(crate) push: Push,
    pub(crate) add_ons: AddOns,
    pub(crate) team_delivery: TeamDelivery,
    pub(crate) team_inbox_admins: TeamInboxAdmins,
    tunnel: Arc<Mutex<TunnelStatus>>,
    pub(crate) event_log_tidied: Arc<Mutex<Option<NaiveDateTime>>>,
    pub(crate) releases: Arc<ProductReleases>,
    pub(crate) version_noted: Arc<std::sync::atomic::AtomicBool>,
    pub(crate) agents_waiting: Arc<std::sync::atomic::AtomicBool>,
    pub(crate) agent_timing: AgentTiming,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentTiming {
    AfterTheAnswer,
    BeforeTheAnswer,
}

impl Coordinate {
    pub async fn start(
        database: Database,
        clock: impl Clock + 'static,
    ) -> HouseholdResult<Coordinate> {
        let from_environment = std::env::var(SECRET_FROM_ENVIRONMENT).ok();
        Coordinate::start_holding(database, clock, from_environment).await
    }

    pub async fn start_holding(
        database: Database,
        clock: impl Clock + 'static,
        secret_held_outside: Option<String>,
    ) -> HouseholdResult<Coordinate> {
        let held_outside = secret_held_outside
            .map(|text| text.trim().to_string())
            .filter(|text| text.len() >= SHORTEST_SECRET);
        let secret = match held_outside {
            Some(text) => {
                forget_stored_copy_of(&database, &text).await?;
                ServerSecret::from_text(&text)
            }
            None => ServerSecret::from_text(&stored_secret(&database).await?),
        };
        let push = Push {
            transport: Arc::new(WebPushTransport::default()),
            keys: Arc::new(PushKeys::from_secret(&secret)),
        };
        let coordinate = Coordinate {
            ai: Arc::new(WebAiTransport::default()),
            database,
            clock: Arc::new(clock),
            secret,
            push,
            add_ons: AddOns::default(),
            team_delivery: TeamDelivery::default(),
            team_inbox_admins: TeamInboxAdmins::from_environment(),
            passwords: PasswordGuard::default(),
            tunnel: Arc::default(),
            event_log_tidied: Arc::default(),
            releases: Arc::new(built_in_releases()),
            version_noted: Arc::default(),
            agents_waiting: Arc::default(),
            agent_timing: AgentTiming::AfterTheAnswer,
        };
        coordinate.log_startup().await;
        Ok(coordinate)
    }

    pub fn with_add_on(mut self, add_on: Arc<dyn AddOn>) -> Coordinate {
        self.add_ons = self.add_ons.with(add_on);
        self
    }

    pub fn with_team_feedback_transport(
        mut self,
        transport: Arc<dyn TeamFeedbackTransport>,
    ) -> Coordinate {
        self.team_delivery.transport = transport;
        self
    }

    pub fn with_team_feedback_address(mut self, address: &str) -> Coordinate {
        self.team_delivery.address = address.to_string();
        self
    }

    pub fn with_team_inbox_admins(mut self, admins: &str) -> Coordinate {
        self.team_inbox_admins = TeamInboxAdmins::from_list(admins);
        self
    }

    pub fn add_ons(&self) -> &AddOns {
        &self.add_ons
    }

    pub fn database(&self) -> &Database {
        &self.database
    }

    pub fn now(&self) -> NaiveDateTime {
        self.clock.now_utc().naive_utc()
    }

    pub fn with_releases(mut self, releases: ProductReleases) -> Coordinate {
        self.releases = Arc::new(releases);
        self
    }

    pub fn with_ai_transport(mut self, transport: Arc<dyn AiTransport>) -> Coordinate {
        self.ai = transport;
        self
    }

    pub fn with_agents_run_before_answering(mut self) -> Coordinate {
        self.agent_timing = AgentTiming::BeforeTheAnswer;
        self
    }

    pub fn with_push_transport(mut self, transport: Arc<dyn PushTransport>) -> Coordinate {
        self.push.transport = transport;
        self
    }

    pub fn hosting(&self) -> Hosting {
        if self.database.is_in_the_cloud() {
            Hosting::Cloud
        } else {
            Hosting::Home
        }
    }

    pub(crate) fn household(&self, household_id: &str) -> Household {
        Household {
            database: self.database.clone(),
            clock: self.clock.clone(),
            secret: self.secret.clone(),
            id: household_id.to_string(),
            push: self.push.clone(),
            team_delivery: self.team_delivery.clone(),
            agents_waiting: self.agents_waiting.clone(),
        }
    }

    pub fn tunnel_opening(&self) {
        self.set_tunnel(TunnelStatus::Opening);
    }

    pub fn set_public_address(&self, address: String) {
        self.set_tunnel(TunnelStatus::Ready { address });
    }

    pub fn tunnel_stopped(&self) {
        self.set_tunnel(TunnelStatus::Stopped);
    }

    pub fn tunnel(&self) -> TunnelStatus {
        self.tunnel
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    fn set_tunnel(&self, status: TunnelStatus) {
        *self
            .tunnel
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = status;
    }
}

async fn forget_stored_copy_of(database: &Database, secret: &str) -> HouseholdResult<()> {
    database
        .lock()
        .await
        .execute(
            "DELETE FROM settings WHERE name = ?1 AND value = ?2",
            params![SECRET_SETTING, secret],
        )
        .await?;
    Ok(())
}

async fn stored_secret(database: &Database) -> HouseholdResult<String> {
    let connection = database.lock().await;
    connection
        .execute(
            "INSERT OR IGNORE INTO settings (name, value) VALUES (?1, ?2)",
            params![SECRET_SETTING, random_token()],
        )
        .await?;
    let saved = fetch_optional(
        &connection,
        "SELECT value FROM settings WHERE name = ?1",
        params![SECRET_SETTING],
        |row| Ok(row.get::<String>(0)?),
    )
    .await?;
    saved
        .ok_or_else(|| crate::platform::errors::HouseholdError::Corrupt("the server secret".into()))
}
