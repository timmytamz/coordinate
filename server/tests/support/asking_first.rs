use super::*;

pub const ALLOW: &str = "allow";
pub const REFUSE: &str = "refuse";
pub const TAKE_BACK: &str = "take-back";

pub async fn asks_of(person: &Person, household_id: &str) -> Vec<Value> {
    person
        .in_household(household_id, "GET", "/api/asks", None)
        .await
        .body["asks"]
        .as_array()
        .cloned()
        .unwrap_or_default()
}

pub async fn answers_newest_ask(person: &Person, household_id: &str, answer: &str) -> Reply {
    let asks = asks_of(person, household_id).await;
    let newest = asks.first().expect("an ask to answer");
    let path = format!("/api/asks/{}/{answer}", text_at(newest, &["id"]));
    person.in_household(household_id, "POST", &path, None).await
}

pub async fn uses_once_allowed(
    app: &Router,
    person: &Person,
    household_id: &str,
    key: &str,
    tool: (&str, Value),
) -> ToolAnswer {
    agent_uses(app, key, tool.0, tool.1.clone()).await;
    answers_newest_ask(person, household_id, ALLOW).await;
    agent_uses(app, key, tool.0, tool.1).await
}

pub fn states_of(asks: &[Value]) -> Vec<String> {
    asks.iter().map(|ask| text_at(ask, &["state"])).collect()
}

impl TestHome {
    pub async fn alex_asks(&self) -> Vec<Value> {
        asks_of(&self.alex, &self.household_id).await
    }

    pub async fn alex_answers(&self, answer: &str) -> Reply {
        answers_newest_ask(&self.alex, &self.household_id, answer).await
    }

    pub async fn alex_agent_uses_once_allowed(&self, tool: &str, arguments: Value) -> ToolAnswer {
        uses_once_allowed(
            &self.app,
            &self.alex,
            &self.household_id,
            &self.alex_key,
            (tool, arguments),
        )
        .await
    }

    pub async fn household_still_exists(&self) -> bool {
        self.alex
            .in_household(&self.household_id, "GET", "/api/members", None)
            .await
            .status
            == StatusCode::OK
    }
}
