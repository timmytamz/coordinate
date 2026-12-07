use std::sync::Arc;

use super::*;

pub const TIMS_ANTHROPIC_KEY: &str = "sk-ant-api03-tim-seat-key-0001";
pub const TIMS_XAI_KEY: &str = "xai-tim-seat-key-0001";
pub const TIMS_OPENROUTER_KEY: &str = "sk-or-v1-tim-seat-key-0001";

pub fn claude_says_using(text: &str, read: u64, written: u64) -> Value {
    let mut answer = claude_says(text);
    answer["usage"] = json!({"input_tokens": read, "output_tokens": written});
    answer
}

pub fn a_claude_seat() -> Value {
    json!({"pays_with": "anthropic", "key": TIMS_ANTHROPIC_KEY})
}

pub fn a_grok_seat() -> Value {
    json!({"pays_with": "xai", "key": TIMS_XAI_KEY})
}

pub struct SeatsHome {
    pub board: AgentBoard,
    pub ai: FakeAi,
    pub clock: MovableClock,
}

impl SeatsHome {
    pub async fn set_up() -> SeatsHome {
        let ai = FakeAi::default();
        let clock = MovableClock::at(SATURDAY_MORNING);
        let database = Database::in_memory().await.expect("in-memory database");
        let app =
            coordinate::app::build_app_with_ai(database, clock.clone(), Arc::new(ai.clone())).await;
        let board = AgentBoard::set_up_on(app).await;
        SeatsHome { board, ai, clock }
    }

    pub async fn with_claude_seat() -> SeatsHome {
        let home = SeatsHome::set_up().await;
        home.tim_adds_seat("claude", a_claude_seat()).await;
        home
    }

    pub async fn with_both_seats() -> SeatsHome {
        let home = SeatsHome::with_claude_seat().await;
        home.tim_adds_seat("grok", a_grok_seat()).await;
        home
    }

    pub async fn tim_adds_seat(&self, seat: &str, draft: Value) -> Reply {
        self.ai.will_say("Hello");
        self.board
            .tim_sends("PUT", &format!("/api/agent-seats/{seat}"), Some(draft))
            .await
    }

    pub async fn tim_changes_seat(&self, seat: &str, change: Value) -> Reply {
        self.board
            .tim_sends("PATCH", &format!("/api/agent-seats/{seat}"), Some(change))
            .await
    }

    pub async fn seats(&self) -> Value {
        self.board
            .tim_sends("GET", "/api/agent-seats", None)
            .await
            .body
    }

    pub async fn seat(&self, name: &str) -> Value {
        self.seats().await["seats"]
            .as_array()
            .expect("seats")
            .iter()
            .find(|seat| seat["name"] == json!(name))
            .cloned()
            .unwrap_or(Value::Null)
    }

    pub async fn tim_posts(&self, title: &str, text: &str) -> String {
        let posted = self
            .board
            .tim_sends(
                "POST",
                "/api/messages",
                Some(json!({"title": title, "text": text})),
            )
            .await;
        text_at(&posted.body, &["id"])
    }

    pub async fn tim_replies(&self, post_id: &str, text: &str) -> Reply {
        self.board
            .tim_sends(
                "POST",
                &format!("/api/messages/{post_id}/replies"),
                Some(json!({"text": text})),
            )
            .await
    }

    pub async fn thread(&self, post_id: &str) -> Value {
        self.board
            .tim_sends("GET", &format!("/api/messages/{post_id}"), None)
            .await
            .body
    }

    pub async fn replies(&self, post_id: &str) -> Vec<Value> {
        self.thread(post_id).await["post"]["replies"]
            .as_array()
            .cloned()
            .unwrap_or_default()
    }

    pub async fn reply_texts(&self, post_id: &str) -> Vec<String> {
        self.replies(post_id)
            .await
            .iter()
            .map(|reply| reply["text"].as_str().unwrap_or_default().to_string())
            .collect()
    }

    pub async fn log_lines(&self, post_id: &str) -> Vec<String> {
        self.thread(post_id).await["history"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|entry| {
                format!(
                    "{} {}",
                    entry["who"].as_str().unwrap_or_default(),
                    entry["what"].as_str().unwrap_or_default()
                )
            })
            .collect()
    }
}

pub const CLAUDE_FIRE_ADDRESS: &str =
    "https://api.anthropic.com/v1/claude_code/routines/trig_01TimsCoordinateRoutine/fire";
pub const GROK_WATCHES: &str = "tim.grok.inbox@example.com";

pub fn claude_fire_token() -> String {
    ["sk-ant-oat01", "tims-routine-token-0001"].join("-")
}

pub fn resend_key() -> String {
    ["re", "TimsResendKey0001"].join("_")
}

pub fn a_claude_wake_link() -> Value {
    json!({"fire_address": CLAUDE_FIRE_ADDRESS, "fire_token": claude_fire_token()})
}

pub fn a_grok_wake_email() -> Value {
    json!({"email_to": GROK_WATCHES, "resend_key": resend_key()})
}

impl SeatsHome {
    pub async fn with_claude_plan() -> SeatsHome {
        let home = SeatsHome::set_up().await;
        home.tim_sets_up_subscription("claude", a_claude_wake_link())
            .await;
        home
    }

    pub async fn with_claude_plan_and_key() -> SeatsHome {
        let home = SeatsHome::with_claude_seat().await;
        home.tim_sets_up_subscription("claude", a_claude_wake_link())
            .await;
        home
    }

    pub async fn tim_sets_up_subscription(&self, seat: &str, wake: Value) -> Reply {
        self.ai.will_answer(200, json!({"ok": true}));
        self.board
            .tim_sends(
                "PUT",
                &format!("/api/agent-seats/{seat}/subscription"),
                Some(wake),
            )
            .await
    }

    pub async fn tim_posts_running_on(&self, title: &str, text: &str, runs_on: &str) -> String {
        let posted = self
            .board
            .tim_sends(
                "POST",
                "/api/messages",
                Some(json!({"title": title, "text": text, "agents_run_on": runs_on})),
            )
            .await;
        text_at(&posted.body, &["id"])
    }

    pub async fn subscription(&self, name: &str) -> Value {
        self.seats().await["subscriptions"]
            .as_array()
            .expect("subscriptions")
            .iter()
            .find(|subscription| subscription["name"] == json!(name))
            .cloned()
            .unwrap_or(Value::Null)
    }
}
