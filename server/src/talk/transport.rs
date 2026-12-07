use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

const WAIT_FOR_AI: Duration = Duration::from_secs(60);

#[derive(Debug, Clone)]
pub struct AiAsk {
    pub address: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl AiAsk {
    pub fn header(&self, name: &str) -> Option<String> {
        self.headers
            .iter()
            .find(|(header_name, _)| header_name.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.clone())
    }
}

#[derive(Debug, Clone)]
pub struct AiAnswer {
    pub status: u16,
    pub body: Vec<u8>,
}

pub type AiTransportFuture<'transport> =
    Pin<Box<dyn Future<Output = Option<AiAnswer>> + Send + 'transport>>;

pub trait AiTransport: Send + Sync {
    fn ask(&self, ask: AiAsk) -> AiTransportFuture<'_>;
}

pub struct WebAiTransport {
    client: reqwest::Client,
}

impl Default for WebAiTransport {
    fn default() -> WebAiTransport {
        WebAiTransport {
            client: reqwest::Client::builder()
                .timeout(WAIT_FOR_AI)
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .expect("an HTTP client for AI services"),
        }
    }
}

impl AiTransport for WebAiTransport {
    fn ask(&self, ask: AiAsk) -> AiTransportFuture<'_> {
        Box::pin(async move {
            let mut request = self.client.post(&ask.address).body(ask.body);
            for (name, value) in &ask.headers {
                request = request.header(name, value);
            }
            let response = request.send().await.ok()?;
            let status = response.status().as_u16();
            let body = response.bytes().await.ok()?.to_vec();
            Some(AiAnswer { status, body })
        })
    }
}
