use std::sync::{Arc, Mutex};

use coordinate::app::router_for;
use coordinate::coordinate::Coordinate;
use coordinate::feedback::team_delivery::{
    REMOVAL_KEY_HEADER, TeamAnswer, TeamCall, TeamFeedbackTransport, TeamFuture, TeamMethod,
    TeamUnreachable,
};

use super::*;

pub const TEAM_ADMIN: &str = "Tim";
pub const TEAM_INBOX: &str = "/api/team-feedback";
pub const SENDER_NETWORK: &str = "203.0.113.7";
pub const FIRST_TEAM_ADDRESS: &str = "https://first.example/api/team-feedback";
pub const NEW_TEAM_ADDRESS: &str = "https://new.example/api/team-feedback";

#[derive(Clone)]
pub struct RoutedTeamTransport {
    team_site: Router,
    is_down: Arc<Mutex<bool>>,
    submissions: Arc<Mutex<Vec<Value>>>,
    withdrawal_addresses: Arc<Mutex<Vec<String>>>,
}

impl RoutedTeamTransport {
    fn new(team_site: Router) -> RoutedTeamTransport {
        RoutedTeamTransport {
            team_site,
            is_down: Arc::default(),
            submissions: Arc::default(),
            withdrawal_addresses: Arc::default(),
        }
    }

    fn reachable(&self) -> Result<(), TeamUnreachable> {
        if *self.is_down.lock().expect("team status") {
            Err(TeamUnreachable)
        } else {
            Ok(())
        }
    }
}

fn path_of(address: &str) -> String {
    let without_scheme = address.split_once("://").map_or(address, |(_, rest)| rest);
    without_scheme.find('/').map_or_else(
        || "/".to_string(),
        |slash| without_scheme[slash..].to_string(),
    )
}

fn method_name(method: TeamMethod) -> &'static str {
    match method {
        TeamMethod::Get => "GET",
        TeamMethod::Post => "POST",
        TeamMethod::Delete => "DELETE",
    }
}

impl RoutedTeamTransport {
    fn note(&self, call: &TeamCall) {
        let is_delivery = call.method == TeamMethod::Post && path_of(&call.address) == TEAM_INBOX;
        if let (true, Some(body)) = (is_delivery, &call.body) {
            self.submissions
                .lock()
                .expect("submissions")
                .push(body.clone());
        }
        let is_withdrawal = call.method == TeamMethod::Delete
            && call
                .headers
                .iter()
                .any(|(name, _)| *name == REMOVAL_KEY_HEADER)
            && !call.address.ends_with("/board");
        if is_withdrawal {
            let inbox = call.address.rsplit_once('/').map_or("", |(inbox, _)| inbox);
            self.withdrawal_addresses
                .lock()
                .expect("addresses")
                .push(inbox.to_string());
        }
    }
}

impl TeamFeedbackTransport for RoutedTeamTransport {
    fn send<'call>(&'call self, call: TeamCall) -> TeamFuture<'call, TeamAnswer> {
        Box::pin(async move {
            self.reachable()?;
            self.note(&call);
            let visit = call.headers.iter().fold(
                Visit::new(&self.team_site).from(SENDER_NETWORK),
                |visit, (name, value)| visit.with_header(name, value),
            );
            let reply = visit
                .send(
                    method_name(call.method),
                    &path_of(&call.address),
                    call.body.clone(),
                )
                .await;
            Ok(TeamAnswer {
                status: reply.status.as_u16(),
                body: reply.body,
            })
        })
    }
}

pub struct TeamSite {
    pub app: Router,
    pub tim: Person,
    pub clock: MovableClock,
}

impl TeamSite {
    pub async fn open_for(admins: &str) -> TeamSite {
        let database = Database::in_memory().await.expect("in-memory database");
        let clock = MovableClock::at(SATURDAY_MORNING);
        let coordinate = Coordinate::start(database, clock.clone())
            .await
            .expect("Coordinate starts")
            .with_team_inbox_admins(admins);
        let app = router_for(coordinate);
        let tim = Person::signs_up(&app, TEAM_ADMIN).await;
        TeamSite { app, tim, clock }
    }

    pub async fn open() -> TeamSite {
        TeamSite::open_for(&email_for(TEAM_ADMIN)).await
    }

    pub async fn inbox_for_tim(&self, query: &str) -> Reply {
        self.tim
            .send("GET", &format!("{TEAM_INBOX}{query}"), None)
            .await
    }

    pub async fn triage(&self, feedback_id: &str, changes: Value) -> Reply {
        self.tim
            .send(
                "PATCH",
                &format!("{TEAM_INBOX}/{feedback_id}"),
                Some(changes),
            )
            .await
    }

    pub async fn messages_tim_sees(&self) -> Vec<String> {
        self.messages_seen_by(&self.tim).await
    }

    pub async fn messages_seen_by(&self, admin: &Person) -> Vec<String> {
        let inbox = admin
            .send("GET", &format!("{TEAM_INBOX}?status=everything"), None)
            .await
            .body;
        inbox["items"]
            .as_array()
            .expect("items")
            .iter()
            .map(|item| item["message"].as_str().expect("message").to_string())
            .collect()
    }

    pub async fn receives_from(&self, network: &str, body: Value) -> Reply {
        Visit::new(&self.app)
            .from(network)
            .send("POST", TEAM_INBOX, Some(body))
            .await
    }

    pub async fn receives(&self, message: &str) -> Reply {
        self.receives_from(SENDER_NETWORK, team_submission(message))
            .await
    }
}

pub fn team_submission(message: &str) -> Value {
    json!({"kind": "idea", "message": message, "reply_email": null, "app_version": "1.0.0"})
}

pub struct SharingHome {
    pub home: TestHome,
    pub team: TeamSite,
    transport: RoutedTeamTransport,
    database: Database,
}

impl SharingHome {
    pub async fn set_up() -> SharingHome {
        SharingHome::set_up_with(TeamSite::open().await).await
    }

    pub async fn set_up_with(team: TeamSite) -> SharingHome {
        let transport = RoutedTeamTransport::new(team.app.clone());
        let database = Database::in_memory().await.expect("in-memory database");
        let app = sharing_app(&database, &transport, FIRST_TEAM_ADDRESS).await;
        let home = TestHome::set_up_on(app).await;
        SharingHome {
            home,
            team,
            transport,
            database,
        }
    }

    pub fn team_goes_offline(&self) {
        *self.transport.is_down.lock().expect("team status") = true;
    }

    pub fn team_comes_back(&self) {
        *self.transport.is_down.lock().expect("team status") = false;
    }

    pub async fn restarts_with_a_new_team_address(&mut self) {
        self.home.app = sharing_app(&self.database, &self.transport, NEW_TEAM_ADDRESS).await;
    }

    pub fn addresses_asked_to_withdraw(&self) -> Vec<String> {
        self.transport
            .withdrawal_addresses
            .lock()
            .expect("addresses")
            .clone()
    }

    pub fn what_the_team_was_sent(&self) -> Vec<Value> {
        self.transport
            .submissions
            .lock()
            .expect("submissions")
            .clone()
    }

    pub async fn alex_sends(&self, feedback: Value) -> Reply {
        self.home
            .as_alex("POST", "/api/feedback", Some(feedback))
            .await
    }

    pub async fn alex_shares(&self, message: &str) -> Reply {
        self.alex_sends(shared_idea(message)).await
    }

    pub async fn alex_list(&self) -> Value {
        self.home.as_alex("GET", "/api/feedback", None).await.body
    }
}

async fn sharing_app(
    database: &Database,
    transport: &RoutedTeamTransport,
    address: &str,
) -> Router {
    let coordinate = Coordinate::start(database.clone(), MovableClock::at(SATURDAY_MORNING))
        .await
        .expect("Coordinate starts")
        .with_team_feedback_transport(Arc::new(transport.clone()))
        .with_team_feedback_address(address);
    router_for(coordinate)
}

pub fn shared_idea(message: &str) -> Value {
    json!({"kind": "idea", "message": message, "share_with_team": true})
}
