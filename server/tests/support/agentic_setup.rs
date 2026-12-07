use super::*;

pub struct NewAgenticHome {
    pub app: Router,
    pub tim: Person,
    pub sam: Person,
    pub household_id: String,
}

impl NewAgenticHome {
    pub async fn set_up() -> NewAgenticHome {
        let app = fresh_app().await;
        let tim = Person::signs_up(&app, "Tim").await;
        let household = tim.starts_agentic_household("Tim's agents").await;
        let sam = Person::signs_up(&app, "Sam").await;
        sam.joins_with(&household.join_code).await;
        NewAgenticHome {
            app,
            tim,
            sam,
            household_id: household.id,
        }
    }

    pub async fn connects_an_ai(&self, person: &Person, app_name: &str) -> String {
        let key = person.new_agent_key(&self.household_id).await;
        introduce(&self.app, &key, app_name).await;
        key
    }

    pub async fn setup_for(&self, person: &Person) -> Value {
        person
            .in_household(&self.household_id, "GET", "/api/agentic-setup", None)
            .await
            .body
    }

    pub async fn skips(&self, person: &Person, step: &str) -> Reply {
        person
            .in_household(
                &self.household_id,
                "POST",
                "/api/agentic-setup/skip",
                Some(json!({"step": step})),
            )
            .await
    }

    pub async fn sends(&self, person: &Person, path: &str) -> Reply {
        person
            .in_household(&self.household_id, "POST", path, None)
            .await
    }
}

pub fn setup_step<'setup>(setup: &'setup Value, step: &str) -> &'setup Value {
    setup["steps"]
        .as_array()
        .expect("setup steps")
        .iter()
        .find(|each| each["step"] == json!(step))
        .expect("that setup step")
}

pub async fn setup_seen_by(person: &Person, household_id: &str) -> Value {
    person
        .in_household(household_id, "GET", "/api/agentic-setup", None)
        .await
        .body
}
