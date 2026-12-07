use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::model::FeedbackKind;

pub const TEAM_FEEDBACK_PATH: &str = "/api/team-feedback";
pub const REMOVAL_KEY_HEADER: &str = "x-coordinate-removal-key";
pub const VOTER_HEADER: &str = "x-coordinate-voter";
const TEAM_ADDRESS_SETTING: &str = "COORDINATE_TEAM_FEEDBACK_ADDRESS";
const TEAM_SITE: &str = "https://coordinate-home.vercel.app";
const SENDER_HEADER_VALUE: &str = "shared-feedback";
const TEAM_TIMEOUT: Duration = Duration::from_secs(8);

fn is_false(value: &bool) -> bool {
    !value
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TeamSubmission {
    pub kind: FeedbackKind,
    pub message: String,
    pub reply_email: Option<String>,
    pub app_version: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub show_on_board: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamReceipt {
    pub id: String,
    pub removal_key: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TeamUnreachable;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamMethod {
    Get,
    Post,
    Delete,
}

#[derive(Debug, Clone)]
pub struct TeamCall {
    pub method: TeamMethod,
    pub address: String,
    pub headers: Vec<(&'static str, String)>,
    pub body: Option<Value>,
}

#[derive(Debug, Clone)]
pub struct TeamAnswer {
    pub status: u16,
    pub body: Value,
}

pub type TeamFuture<'call, T> =
    Pin<Box<dyn Future<Output = Result<T, TeamUnreachable>> + Send + 'call>>;

pub trait TeamFeedbackTransport: Send + Sync {
    fn send<'call>(&'call self, call: TeamCall) -> TeamFuture<'call, TeamAnswer>;
}

#[derive(Clone)]
pub struct TeamDelivery {
    pub address: String,
    pub transport: Arc<dyn TeamFeedbackTransport>,
}

impl Default for TeamDelivery {
    fn default() -> TeamDelivery {
        let site = std::env::var(TEAM_ADDRESS_SETTING)
            .ok()
            .map(|address| address.trim().trim_end_matches('/').to_string())
            .filter(|address| address.starts_with("https://") || address.starts_with("http://"))
            .unwrap_or_else(|| TEAM_SITE.to_string());
        TeamDelivery {
            address: format!("{site}{TEAM_FEEDBACK_PATH}"),
            transport: Arc::new(HttpTeamTransport::default()),
        }
    }
}

pub struct HttpTeamTransport {
    client: reqwest::Client,
}

impl Default for HttpTeamTransport {
    fn default() -> HttpTeamTransport {
        HttpTeamTransport {
            client: reqwest::Client::builder()
                .timeout(TEAM_TIMEOUT)
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .expect("a plain HTTPS client builds"),
        }
    }
}

impl HttpTeamTransport {
    fn request_for(&self, call: &TeamCall) -> reqwest::RequestBuilder {
        let request = match call.method {
            TeamMethod::Get => self.client.get(&call.address),
            TeamMethod::Post => self.client.post(&call.address),
            TeamMethod::Delete => self.client.delete(&call.address),
        };
        let request = call.headers.iter().fold(
            request.header(
                crate::http::same_site::DASHBOARD_HEADER,
                SENDER_HEADER_VALUE,
            ),
            |request, (name, value)| request.header(*name, value),
        );
        match &call.body {
            Some(body) => request
                .header("content-type", "application/json")
                .body(body.to_string()),
            None => request,
        }
    }
}

impl TeamFeedbackTransport for HttpTeamTransport {
    fn send<'call>(&'call self, call: TeamCall) -> TeamFuture<'call, TeamAnswer> {
        Box::pin(async move {
            let response = self
                .request_for(&call)
                .send()
                .await
                .map_err(|_| TeamUnreachable)?;
            let status = response.status().as_u16();
            let text = response.text().await.map_err(|_| TeamUnreachable)?;
            Ok(TeamAnswer {
                status,
                body: serde_json::from_str(&text).unwrap_or(Value::Null),
            })
        })
    }
}
