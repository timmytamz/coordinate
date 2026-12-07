use super::*;

pub const A_GITHUB_TOKEN: &str = concat!("ghp", "_9fQ2xLm4Rt7Vb1Nc8Kd3Hs6Pw0Zy5Ua2Je4G");

pub const ONLY_WHAT_IT_SAYS: &str = "Only the steps written in this task";

pub fn a_message(text: &str) -> Value {
    json!({"title": "A note", "text": text})
}

pub fn a_task(text: &str) -> Value {
    json!({"title": text, "text": text, "is_task": true, "in_scope": ONLY_WHAT_IT_SAYS})
}

pub fn a_task_needing_an_ok(text: &str) -> Value {
    json!({"title": text, "text": text, "is_task": true, "in_scope": ONLY_WHAT_IT_SAYS, "needs_ok": true})
}

pub struct AgentBoard {
    pub app: Router,
    pub tim: Person,
    pub sam: Person,
    pub household_id: String,
    pub claude_key: String,
    pub grok_key: String,
}

pub async fn introduce(app: &Router, key: &str, client_name: &str) {
    send(
        app,
        "POST",
        "/mcp",
        Some(key),
        Some(rpc(
            "initialize",
            json!({"protocolVersion": "2025-06-18", "clientInfo": {"name": client_name}}),
        )),
    )
    .await;
}

impl AgentBoard {
    pub async fn set_up() -> AgentBoard {
        AgentBoard::set_up_on(fresh_app().await).await
    }

    pub async fn set_up_on(app: Router) -> AgentBoard {
        let tim = Person::signs_up(&app, "Tim").await;
        let household = tim.starts_agentic_household("Tim's agents").await;
        let sam = Person::signs_up(&app, "Sam").await;
        sam.joins_with(&household.join_code).await;
        let claude_key = tim.new_agent_key(&household.id).await;
        let grok_key = sam.new_agent_key(&household.id).await;
        introduce(&app, &claude_key, "Claude").await;
        introduce(&app, &grok_key, "Grok").await;
        AgentBoard {
            app,
            tim,
            sam,
            household_id: household.id,
            claude_key,
            grok_key,
        }
    }

    pub async fn claude_uses(&self, tool: &str, arguments: Value) -> ToolAnswer {
        agent_uses(&self.app, &self.claude_key, tool, arguments).await
    }

    pub async fn grok_uses(&self, tool: &str, arguments: Value) -> ToolAnswer {
        agent_uses(&self.app, &self.grok_key, tool, arguments).await
    }

    pub async fn claude_posts(&self, arguments: Value) -> String {
        self.claude_uses("post_message", arguments)
            .await
            .field(&["id"])
    }

    pub async fn grok_reads_the_board(&self) -> Value {
        self.grok_uses("read_messages", json!({})).await.json()
    }

    pub async fn first_post_grok_sees(&self) -> Value {
        self.grok_reads_the_board().await["posts"][0].clone()
    }

    pub async fn tim_sends(&self, method: &str, path: &str, body: Option<Value>) -> Reply {
        self.tim
            .in_household(&self.household_id, method, path, body)
            .await
    }

    pub async fn tim_oks(&self, post_id: &str) -> Reply {
        self.tim_sends("POST", &format!("/api/messages/{post_id}/ok"), None)
            .await
    }
}
