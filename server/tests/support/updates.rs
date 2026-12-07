use std::sync::Arc;

use coordinate::add_ons::AddOn;
use coordinate::app::router_for;
use coordinate::coordinate::Coordinate;
use coordinate::releases::release::{ProductReleases, Release};

use super::*;

pub const CURRENT_VERSION: &str = "v1.6.0";
pub const NEXT_VERSION: &str = "v1.7.0";
pub const UPDATING_TITLE: &str = "Updating to the latest version";
pub const NEXT_CHANGE: &str = "Show the version, updates and what’s new";

pub fn coordinate_at(version: &str) -> ProductReleases {
    ProductReleases {
        product: "Coordinate".into(),
        version: version.into(),
        releases: vec![Release {
            version: version.into(),
            released_at: None,
            changes: vec![NEXT_CHANGE.into()],
        }],
    }
}

pub struct UpdateHome {
    pub pings: PingHome,
    database: Database,
}

impl UpdateHome {
    pub async fn running(version: &str) -> UpdateHome {
        let database = Database::in_memory().await.expect("in-memory database");
        let clock = MovableClock::at(SATURDAY_MORNING);
        let push = FakePushService::default();
        let app = app_running(&database, &clock, &push, coordinate_at(version), None).await;
        let pings = PingHome::set_up_on(app, clock, push).await;
        pings.sam_turns_on_banners().await;
        let home = UpdateHome { pings, database };
        home.someone_opens_coordinate().await;
        home
    }

    pub async fn updates_to(&mut self, version: &str) {
        self.updates_with(coordinate_at(version), None).await;
    }

    pub async fn updates_with(
        &mut self,
        coordinate: ProductReleases,
        add_on: Option<Arc<dyn AddOn>>,
    ) {
        let app = app_running(
            &self.database,
            &self.pings.clock,
            &self.pings.push,
            coordinate,
            add_on,
        )
        .await;
        self.pings.move_to(app);
    }

    pub async fn alexs_stored_phone_is_broken(&self) {
        self.database
            .lock()
            .await
            .execute(
                "INSERT INTO push_devices (id, member_id, endpoint, p256dh, auth, created_at) VALUES ('broken', ?1, 'not an address', 'not a key', 'not a key', '2026-12-05 08:00:00')",
                libsql::params![self.pings.home.alex_id.clone()],
            )
            .await
            .expect("broken phone stored");
    }

    pub async fn someone_opens_coordinate(&self) {
        let reply = Visit::new(&self.pings.home.app)
            .send("GET", "/api/reminders/send-due", None)
            .await;
        assert_eq!(reply.status, StatusCode::NO_CONTENT, "{}", reply.text);
    }

    pub fn sams_update_banners(&self) -> Vec<Value> {
        self.pings
            .sams_banners()
            .into_iter()
            .filter(|banner| banner["title"] == json!(UPDATING_TITLE))
            .collect()
    }

    pub async fn sams_inbox_updates(&self) -> Vec<Value> {
        let inbox = self
            .pings
            .as_sam("GET", "/api/notifications/inbox", None)
            .await
            .body;
        inbox["items"]
            .as_array()
            .expect("inbox items")
            .iter()
            .filter(|item| item["kind"] == json!("update"))
            .cloned()
            .collect()
    }
}

async fn app_running(
    database: &Database,
    clock: &MovableClock,
    push: &FakePushService,
    releases: ProductReleases,
    add_on: Option<Arc<dyn AddOn>>,
) -> Router {
    let mut coordinate = Coordinate::start(database.clone(), clock.clone())
        .await
        .expect("Coordinate starts")
        .with_push_transport(Arc::new(push.clone()))
        .with_releases(releases);
    if let Some(add_on) = add_on {
        coordinate = coordinate.with_add_on(add_on);
    }
    router_for(coordinate)
}

pub fn add_on_releases() -> ProductReleases {
    ProductReleases {
        product: "Extra".into(),
        version: "v0.2.0".into(),
        releases: Vec::new(),
    }
}
