use serde_json::{Value, json};

use super::{TestHome, ToolAnswer, agent_uses};

pub const LEMON_TART: &str = "lemon tart";
pub const SUNDAY: &str = "2026-12-06";

pub fn saving(name: &str, quantity: f64, purpose: &str) -> Value {
    json!({"name": name, "quantity": quantity, "unit": "", "purpose": purpose})
}

pub fn saving_some(name: &str, purpose: &str) -> Value {
    json!({"name": name, "purpose": purpose})
}

pub fn lemons(count: f64) -> Value {
    json!({"name": "Lemon", "place": "fridge", "quantity": count})
}

pub struct SharedHome {
    pub home: TestHome,
    pub sam_key: String,
}

impl SharedHome {
    pub async fn with_alex_and_sam() -> SharedHome {
        let home = TestHome::set_up().await;
        let (_, sam_key) = home.invite_sam().await;
        SharedHome { home, sam_key }
    }

    pub async fn has(&self, item: Value) {
        let answer = self.home.alex_agent_uses("add_item", item).await;
        assert!(!answer.is_error, "adding failed: {}", answer.text);
    }

    pub async fn alex_saves(&self, saving: Value) -> ToolAnswer {
        self.home.alex_agent_uses("reserve_item", saving).await
    }

    pub async fn sam_agent_uses(&self, tool: &str, arguments: Value) -> ToolAnswer {
        agent_uses(&self.home.app, &self.sam_key, tool, arguments).await
    }

    pub async fn sam_checks(&self, name: &str, quantity: f64) -> Value {
        let needs = json!({"needs": [{"name": name, "quantity": quantity}]});
        self.sam_agent_uses("check_what_we_have", needs)
            .await
            .json()[0]
            .clone()
    }

    pub async fn item_named(&self, name: &str) -> Value {
        let items = self
            .home
            .alex_agent_uses("list_inventory", json!({}))
            .await
            .json();
        items
            .as_array()
            .into_iter()
            .flatten()
            .find(|item| item["name"] == json!(name))
            .cloned()
            .unwrap_or(Value::Null)
    }
}
