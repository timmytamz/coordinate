use std::sync::{Arc, Mutex};

use axum::Router;
use axum::routing::get;
use coordinate::add_ons::{AddOn, AddOnFuture, Change};
use coordinate::app::router_for;
use coordinate::coordinate::Coordinate;
use coordinate::help::model::{HelpSection, HelpTopic};
use coordinate::mcp::agent_context::AgentContext;
use coordinate::mcp::tool_calls::ToolOutcome;
use coordinate::mcp::tool_catalogue::tool;
use coordinate::members::model::Actor;
use coordinate::platform::errors::HouseholdError;
use coordinate::releases::release::ProductReleases;

use super::*;

pub const ADD_ON_ADDRESS: &str = "/api/test-add-on";
pub const ADD_ON_TOOL: &str = "test_add_on_tool";
pub const PAUSED_MESSAGE: &str = "This household is paused by the add-on.";
pub const KEPT_MESSAGE: &str = "The add-on keeps this household for now.";
pub const ADD_ON_HELP_SECTION: &str = "Add-on extras";
pub const ADD_ON_HELP_TOPIC: &str = "add-on-receipts";

#[derive(Clone, Default)]
pub struct TestAddOn {
    pub pauses_changes: Arc<Mutex<bool>>,
    pub keeps_households: Arc<Mutex<bool>>,
    pub started_households: Arc<Mutex<Vec<String>>>,
    pub changes_asked_about: Arc<Mutex<Vec<String>>>,
    pub releases: Option<ProductReleases>,
}

impl TestAddOn {
    pub fn with_releases(releases: ProductReleases) -> TestAddOn {
        TestAddOn {
            releases: Some(releases),
            ..TestAddOn::default()
        }
    }

    pub fn pause_changes(&self) {
        *self.pauses_changes.lock().expect("add-on") = true;
    }

    pub fn keep_households(&self) {
        *self.keeps_households.lock().expect("add-on") = true;
    }

    pub fn started_households(&self) -> Vec<String> {
        self.started_households.lock().expect("add-on").clone()
    }

    pub fn changes_asked_about(&self) -> Vec<String> {
        self.changes_asked_about.lock().expect("add-on").clone()
    }
}

fn answered<T: Send + 'static>(value: T) -> AddOnFuture<'static, T> {
    Box::pin(async move { Ok(value) })
}

fn refused<T: Send + 'static>(problem: HouseholdError) -> AddOnFuture<'static, T> {
    Box::pin(async move { Err(problem) })
}

impl AddOn for TestAddOn {
    fn help_sections(&self) -> Vec<HelpSection> {
        vec![HelpSection {
            id: "add-on".into(),
            title: ADD_ON_HELP_SECTION.into(),
            topics: vec![HelpTopic {
                id: ADD_ON_HELP_TOPIC.into(),
                title: "Photograph a receipt".into(),
                summary: "Your AI reads it.".into(),
                steps: vec!["Take a photo.".into()],
                ask_your_ai: vec![],
                place: String::new(),
            }],
        }]
    }

    fn releases(&self) -> Option<ProductReleases> {
        self.releases.clone()
    }

    fn routes(&self) -> Router<Coordinate> {
        Router::new().route(ADD_ON_ADDRESS, get(|| async { "hello from the add-on" }))
    }

    fn tools(&self) -> Vec<Value> {
        vec![tool(
            ADD_ON_TOOL,
            "A tool the test add-on offers.",
            json!({}),
            &[],
        )]
    }

    fn call_tool<'call>(
        &'call self,
        _context: &'call AgentContext,
        tool_name: &'call str,
        _arguments: &'call Value,
    ) -> AddOnFuture<'call, ToolOutcome> {
        answered(match tool_name {
            ADD_ON_TOOL => ToolOutcome::Answer("the add-on answered".into()),
            _ => ToolOutcome::UnknownTool,
        })
    }

    fn allow_change<'call>(
        &'call self,
        _coordinate: &'call Coordinate,
        _household_id: &'call str,
        _actor: &'call Actor,
        change: Change<'call>,
    ) -> AddOnFuture<'call, ()> {
        let described = match change {
            Change::Request { method, route } => format!("{method} {route}"),
            Change::Tool(name) => format!("tool {name}"),
        };
        self.changes_asked_about
            .lock()
            .expect("add-on")
            .push(described);
        if *self.pauses_changes.lock().expect("add-on") {
            return refused(HouseholdError::Forbidden(PAUSED_MESSAGE.into()));
        }
        answered(())
    }

    fn household_started<'call>(
        &'call self,
        _coordinate: &'call Coordinate,
        household_id: &'call str,
    ) -> AddOnFuture<'call, ()> {
        self.started_households
            .lock()
            .expect("add-on")
            .push(household_id.to_string());
        answered(())
    }

    fn household_closing<'call>(
        &'call self,
        _coordinate: &'call Coordinate,
        _household_id: &'call str,
    ) -> AddOnFuture<'call, ()> {
        if *self.keeps_households.lock().expect("add-on") {
            return refused(HouseholdError::Conflict(KEPT_MESSAGE.into()));
        }
        answered(())
    }
}

pub struct AddOnHome {
    pub home: TestHome,
    pub add_on: TestAddOn,
}

impl AddOnHome {
    pub async fn set_up() -> AddOnHome {
        let add_on = TestAddOn::default();
        let database = Database::in_memory().await.expect("in-memory database");
        let coordinate = Coordinate::start(database, MovableClock::at(SATURDAY_MORNING))
            .await
            .expect("Coordinate starts")
            .with_add_on(Arc::new(add_on.clone()));
        AddOnHome {
            home: TestHome::set_up_on(router_for(coordinate)).await,
            add_on,
        }
    }

    pub async fn alex_sees(&self, method: &str, path: &str, body: Option<Value>) -> Reply {
        self.home
            .alex
            .in_household(&self.home.household_id, method, path, body)
            .await
    }

    pub async fn offered_tool_names(&self) -> Vec<String> {
        let tools = send(
            &self.home.app,
            "POST",
            "/mcp",
            Some(&self.home.alex_key),
            Some(rpc("tools/list", json!({}))),
        )
        .await;
        tools.body["result"]["tools"]
            .as_array()
            .expect("tools")
            .iter()
            .map(|tool| tool["name"].as_str().expect("name").to_string())
            .collect()
    }
}
