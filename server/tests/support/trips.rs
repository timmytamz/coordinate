use super::*;

pub const BYRON: &str = "Byron Bay long weekend";

pub fn byron_weekend() -> Value {
    json!({
        "name": BYRON,
        "place": "Byron Bay NSW",
        "starts_on": "2027-01-15",
        "ends_on": "2027-01-18",
        "colour": "sky"
    })
}

pub fn cost(what: &str, amount: f64, paid_by: &str) -> Value {
    json!({"what": what, "amount": amount, "paid_by": paid_by})
}

pub struct Guest {
    pub app: Router,
    pub trip_id: String,
    pub cookie: String,
    pub agent_path: String,
}

impl Guest {
    pub async fn send(&self, method: &str, path: &str, body: Option<Value>) -> Reply {
        Visit::new(&self.app)
            .with_header("cookie", &self.cookie)
            .send(method, path, body)
            .await
    }

    pub async fn sees_the_trip(&self) -> Reply {
        self.send("GET", &format!("/api/trips/{}", self.trip_id), None)
            .await
    }

    pub async fn adds(&self, list: &str, body: Value) -> Reply {
        self.send(
            "POST",
            &format!("/api/trips/{}/{list}", self.trip_id),
            Some(body),
        )
        .await
    }

    pub async fn agent_uses(&self, tool: &str, arguments: Value) -> ToolAnswer {
        let reply = Visit::new(&self.app)
            .send("POST", &self.agent_path, Some(call(tool, arguments)))
            .await;
        ToolAnswer {
            is_error: reply.body["result"]["isError"] == json!(true),
            text: tool_text(&reply.body),
        }
    }
}

pub fn invite_token_in(link_path: &str) -> String {
    link_path.trim_start_matches("/t/").to_string()
}

impl TestHome {
    pub async fn alex_starts_byron(&self) -> String {
        let reply = self
            .alex
            .in_household(
                &self.household_id,
                "POST",
                "/api/trips",
                Some(byron_weekend()),
            )
            .await;
        assert_eq!(
            reply.status,
            StatusCode::CREATED,
            "start trip: {}",
            reply.text
        );
        text_at(&reply.body, &["id"])
    }

    pub async fn alex_on_trip(
        &self,
        trip_id: &str,
        method: &str,
        path: &str,
        body: Option<Value>,
    ) -> Reply {
        self.alex
            .in_household(
                &self.household_id,
                method,
                &format!("/api/trips/{trip_id}{path}"),
                body,
            )
            .await
    }

    pub async fn alex_sees_trip(&self, trip_id: &str) -> Value {
        self.alex_on_trip(trip_id, "GET", "", None).await.body
    }

    pub async fn alex_invites_friends(&self, trip_id: &str) -> String {
        let reply = self.alex_on_trip(trip_id, "POST", "/invite", None).await;
        assert_eq!(reply.status, StatusCode::OK, "invite: {}", reply.text);
        invite_token_in(&text_at(&reply.body, &["link_path"]))
    }

    pub async fn guest_joins(&self, token: &str, name: &str) -> Guest {
        let reply = self.guest_tries_to_join(token, name).await;
        assert_eq!(reply.status, StatusCode::OK, "join: {}", reply.text);
        let cookie = reply.set_cookie.expect("guest cookie");
        Guest {
            app: self.app.clone(),
            trip_id: text_at(&reply.body, &["trip_id"]),
            cookie: cookie.split(';').next().expect("cookie pair").to_string(),
            agent_path: text_at(&reply.body, &["agent_path"]),
        }
    }

    pub async fn friends_join(&self, token: &str, how_many: usize) {
        for number in 1..=how_many {
            let reply = self
                .friend_tries_to_join_from(token, &format!("Friend {number}"), "203.0.113.1")
                .await;
            assert_eq!(reply.status, StatusCode::OK, "join: {}", reply.text);
        }
    }

    pub async fn friend_tries_to_join_from(&self, token: &str, name: &str, network: &str) -> Reply {
        Visit::new(&self.app)
            .from(network)
            .send(
                "POST",
                &format!("/api/trip-invites/{token}/join"),
                Some(json!({"name": name})),
            )
            .await
    }

    pub async fn guest_tries_to_join(&self, token: &str, name: &str) -> Reply {
        Visit::new(&self.app)
            .send(
                "POST",
                &format!("/api/trip-invites/{token}/join"),
                Some(json!({"name": name})),
            )
            .await
    }

    pub async fn byron_with_priya_as_guest(&self) -> (String, Guest) {
        let trip_id = self.alex_starts_byron().await;
        let token = self.alex_invites_friends(&trip_id).await;
        let priya = self.guest_joins(&token, "Priya").await;
        (trip_id, priya)
    }
}

pub fn names_of_people(trip: &Value) -> Vec<String> {
    trip["people"]
        .as_array()
        .expect("people")
        .iter()
        .map(|person| text_at(person, &["name"]))
        .collect()
}

pub fn person_id(trip: &Value, name: &str) -> String {
    trip["people"]
        .as_array()
        .expect("people")
        .iter()
        .find(|person| person["name"] == json!(name))
        .map(|person| text_at(person, &["id"]))
        .unwrap_or_else(|| panic!("{name} is not on the trip"))
}
