use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectApp {
    pub app: String,
    pub open_link: String,
    pub r#where: String,
    pub then: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectSteps {
    pub say_in_chat: String,
    pub note: String,
    pub apps: Vec<ConnectApp>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AgentInvite {
    pub address_path: String,
    pub sign_in: String,
    #[serde(flatten)]
    pub steps: ConnectSteps,
}

static STEPS: LazyLock<ConnectSteps> = LazyLock::new(|| {
    serde_json::from_str(include_str!("connect_apps.json")).expect("connect_apps.json is valid")
});

pub fn agent_invite(address_path: String, household_name: &str) -> AgentInvite {
    AgentInvite {
        address_path,
        sign_in: format!("Sign in, choose {household_name} and tap Allow."),
        steps: STEPS.clone(),
    }
}
