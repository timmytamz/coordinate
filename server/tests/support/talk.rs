use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use coordinate::talk::transport::{AiAnswer, AiAsk, AiTransport, AiTransportFuture};

use super::*;

pub const ALEXS_CLAUDE_KEY: &str = "sk-ant-api03-alex-test-key-0001";

#[derive(Clone, Default)]
pub struct FakeAi {
    answers: Arc<Mutex<VecDeque<AiAnswer>>>,
    asks: Arc<Mutex<Vec<AiAsk>>>,
}

impl FakeAi {
    pub fn will_answer(&self, status: u16, body: Value) {
        self.answers.lock().expect("answers").push_back(AiAnswer {
            status,
            body: serde_json::to_vec(&body).expect("json"),
        });
    }

    pub fn will_send_audio(&self, bytes: &[u8]) {
        self.answers.lock().expect("answers").push_back(AiAnswer {
            status: 200,
            body: bytes.to_vec(),
        });
    }

    pub fn will_say(&self, text: &str) {
        self.will_answer(200, claude_says(text));
    }

    pub fn will_use_tool(&self, tool: &str, arguments: Value) {
        self.will_answer(200, claude_uses(tool, arguments));
    }

    pub fn will_be_unreachable(&self) {
        self.answers.lock().expect("answers").push_back(AiAnswer {
            status: 0,
            body: Vec::new(),
        });
    }

    pub fn asks(&self) -> Vec<AiAsk> {
        self.asks.lock().expect("asks").clone()
    }

    pub fn last_ask(&self) -> AiAsk {
        self.asks()
            .last()
            .cloned()
            .expect("the AI was asked something")
    }

    pub fn last_body(&self) -> Value {
        serde_json::from_slice(&self.last_ask().body).expect("json body")
    }

    pub fn times_asked(&self) -> usize {
        self.asks.lock().expect("asks").len()
    }
}

impl AiTransport for FakeAi {
    fn ask(&self, ask: AiAsk) -> AiTransportFuture<'_> {
        self.asks.lock().expect("asks").push(ask);
        let answer = self.answers.lock().expect("answers").pop_front();
        Box::pin(async move {
            match answer {
                Some(answer) if answer.status == 0 => None,
                Some(answer) => Some(answer),
                None => Some(AiAnswer {
                    status: 200,
                    body: serde_json::to_vec(&claude_says("Done.")).expect("json"),
                }),
            }
        })
    }
}

pub fn claude_says(text: &str) -> Value {
    json!({
        "id": "msg_reply",
        "type": "message",
        "role": "assistant",
        "stop_reason": "end_turn",
        "content": [{"type": "text", "text": text}]
    })
}

pub fn claude_uses(tool: &str, arguments: Value) -> Value {
    json!({
        "id": "msg_tool",
        "type": "message",
        "role": "assistant",
        "stop_reason": "tool_use",
        "content": [{"type": "tool_use", "id": format!("toolu_{tool}"), "name": tool, "input": arguments}]
    })
}

pub fn chat_model_says(text: &str) -> Value {
    json!({"choices": [{"message": {"role": "assistant", "content": text}, "finish_reason": "stop"}]})
}

pub fn chat_model_uses(tool: &str, arguments: Value) -> Value {
    json!({"choices": [{"message": {"role": "assistant", "content": null, "tool_calls": [
        {"id": format!("call_{tool}"), "type": "function", "function": {"name": tool, "arguments": arguments.to_string()}}
    ]}, "finish_reason": "tool_calls"}]})
}

pub struct TalkHome {
    pub home: TestHome,
    pub ai: FakeAi,
    pub sam: Person,
    pub clock: MovableClock,
    pub database: Database,
}

impl TalkHome {
    pub async fn set_up() -> TalkHome {
        let ai = FakeAi::default();
        let clock = MovableClock::at(SATURDAY_MORNING);
        let database = Database::in_memory().await.expect("in-memory database");
        let app = coordinate::app::build_app_with_ai(
            database.clone(),
            clock.clone(),
            Arc::new(ai.clone()),
        )
        .await;
        let home = TestHome::set_up_on(app).await;
        let sam = home.sam_joins().await;
        TalkHome {
            home,
            ai,
            sam,
            clock,
            database,
        }
    }

    pub async fn with_claude_linked() -> TalkHome {
        let talk = TalkHome::set_up().await;
        talk.ai.will_say("Hello");
        talk.alex_links(json!({"provider": "anthropic", "key": ALEXS_CLAUDE_KEY}))
            .await;
        talk
    }

    pub async fn as_alex(&self, method: &str, path: &str, body: Option<Value>) -> Reply {
        self.home
            .alex
            .in_household(&self.home.household_id, method, path, body)
            .await
    }

    pub async fn as_sam(&self, method: &str, path: &str, body: Option<Value>) -> Reply {
        self.sam
            .in_household(&self.home.household_id, method, path, body)
            .await
    }

    pub async fn alex_links(&self, link: Value) -> Reply {
        self.as_alex("PUT", "/api/talk/ai", Some(link)).await
    }

    pub async fn alex_says(&self, text: &str) -> Reply {
        self.as_alex("POST", "/api/talk/said", Some(json!({"text": text})))
            .await
    }

    pub async fn alex_says_in(&self, chat_id: &str, text: &str) -> Reply {
        self.as_alex(
            "POST",
            "/api/talk/said",
            Some(json!({"chat_id": chat_id, "text": text})),
        )
        .await
    }

    pub async fn chores(&self) -> Value {
        self.as_alex("GET", "/api/chores", None).await.body
    }

    pub async fn fridge(&self) -> Value {
        self.as_alex("GET", "/api/items", None).await.body
    }
}

impl TalkHome {
    pub async fn sam_links_and_chats(&self) {
        self.ai.will_say("Hello");
        self.as_sam(
            "PUT",
            "/api/talk/ai",
            Some(json!({"provider": "anthropic", "key": "sk-ant-sam"})),
        )
        .await;
        self.as_sam("POST", "/api/talk/said", Some(json!({"text": "Hi there"})))
            .await;
    }

    pub async fn rows_kept_for_talk(&self) -> i64 {
        let connection = self.database.lock().await;
        let mut total = 0;
        for table in ["ai_links", "talk_chats", "talk_lines"] {
            let mut rows = connection
                .query(&format!("SELECT COUNT(*) FROM {table}"), ())
                .await
                .expect("count");
            let row = rows.next().await.expect("row").expect("a count");
            total += row.get::<i64>(0).expect("number");
        }
        total
    }
}

pub fn tool_names_offered(body: &Value) -> Vec<String> {
    body["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .map(|tool| tool["name"].as_str().unwrap_or_default().to_string())
        .collect()
}
