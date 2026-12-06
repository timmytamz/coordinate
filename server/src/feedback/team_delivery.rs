use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::model::FeedbackKind;

pub const TEAM_FEEDBACK_PATH: &str = "/api/team-feedback";
pub const REMOVAL_KEY_HEADER: &str = "x-coordinate-removal-key";
const TEAM_ADDRESS_SETTING: &str = "COORDINATE_TEAM_FEEDBACK_ADDRESS";
const TEAM_SITE: &str = "https://coordinate-home.vercel.app";
const SENDER_HEADER_VALUE: &str = "shared-feedback";
const TEAM_TIMEOUT: Duration = Duration::from_secs(8);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TeamSubmission {
    pub kind: FeedbackKind,
    pub message: String,
    pub reply_email: Option<String>,
    pub app_version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamReceipt {
    pub id: String,
    pub removal_key: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TeamUnreachable;

pub type TeamFuture<'call, T> =
    Pin<Box<dyn Future<Output = Result<T, TeamUnreachable>> + Send + 'call>>;

pub trait TeamFeedbackTransport: Send + Sync {
    fn deliver<'call>(
        &'call self,
        address: &'call str,
        submission: &'call TeamSubmission,
    ) -> TeamFuture<'call, TeamReceipt>;

    fn withdraw<'call>(
        &'call self,
        address: &'call str,
        receipt: &'call TeamReceipt,
    ) -> TeamFuture<'call, ()>;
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

impl TeamFeedbackTransport for HttpTeamTransport {
    fn deliver<'call>(
        &'call self,
        address: &'call str,
        submission: &'call TeamSubmission,
    ) -> TeamFuture<'call, TeamReceipt> {
        Box::pin(async move {
            let body = serde_json::to_string(submission).map_err(|_| TeamUnreachable)?;
            let response = self
                .client
                .post(address)
                .header("content-type", "application/json")
                .header(
                    crate::http::same_site::DASHBOARD_HEADER,
                    SENDER_HEADER_VALUE,
                )
                .body(body)
                .send()
                .await
                .map_err(|_| TeamUnreachable)?;
            if !response.status().is_success() {
                return Err(TeamUnreachable);
            }
            let text = response.text().await.map_err(|_| TeamUnreachable)?;
            serde_json::from_str(&text).map_err(|_| TeamUnreachable)
        })
    }

    fn withdraw<'call>(
        &'call self,
        address: &'call str,
        receipt: &'call TeamReceipt,
    ) -> TeamFuture<'call, ()> {
        Box::pin(async move {
            let response = self
                .client
                .delete(format!("{address}/{}", receipt.id))
                .header(
                    crate::http::same_site::DASHBOARD_HEADER,
                    SENDER_HEADER_VALUE,
                )
                .header(REMOVAL_KEY_HEADER, &receipt.removal_key)
                .send()
                .await
                .map_err(|_| TeamUnreachable)?;
            let is_gone = response.status().is_success()
                || response.status() == reqwest::StatusCode::NOT_FOUND;
            if is_gone {
                Ok(())
            } else {
                Err(TeamUnreachable)
            }
        })
    }
}
