use super::*;
use coordinate::platform::clock::Clock;
use coordinate::two_step::authenticator::{code_for_step, step_at};
use coordinate::two_step::base32::bytes_from_base32;

pub struct HomeWithClock {
    pub app: Router,
    pub clock: MovableClock,
    pub alex: Person,
    recovery_code: String,
}

impl HomeWithClock {
    pub async fn set_up() -> HomeWithClock {
        let clock = MovableClock::at(SATURDAY_MORNING);
        let app = app_with_clock(&clock).await;
        HomeWithClock::set_up_on(app, clock).await
    }

    pub async fn set_up_on(app: Router, clock: MovableClock) -> HomeWithClock {
        let (alex, recovery_code) =
            Person::signs_up_keeping_recovery_code(&app, "Alex", HOME_ADDRESS).await;
        HomeWithClock {
            app,
            clock,
            alex,
            recovery_code,
        }
    }

    pub async fn alex_recovery_code(&self) -> String {
        self.recovery_code.clone()
    }

    pub async fn alex_resets_password(&self, recovery_code: &str, code: Option<&str>) -> Reply {
        Visit::new(&self.app)
            .send(
                "POST",
                "/api/account/reset-password",
                Some(json!({"email": email_for("Alex"), "recovery_code": recovery_code, "new_password": NEW_PASSWORD, "code": code})),
            )
            .await
    }

    pub fn code_now(&self, authenticator_key: &str) -> String {
        self.code_steps_from_now(authenticator_key, 0)
    }

    pub fn code_steps_from_now(&self, authenticator_key: &str, steps: i64) -> String {
        let secret = bytes_from_base32(authenticator_key).expect("base32 key");
        code_for_step(
            &secret,
            step_at(self.clock.now().and_utc().timestamp()) + steps,
        )
    }

    pub async fn alex_starts_two_step(&self) -> Reply {
        self.alex
            .send(
                "POST",
                "/api/account/two-step/start",
                Some(json!({"password": PASSWORD})),
            )
            .await
    }

    pub async fn alex_turns_on_two_step(&self) -> TurnedOn {
        let started = self.alex_starts_two_step().await;
        let authenticator_key = text_at(&started.body, &["key"]);
        let confirmed = self
            .alex
            .send(
                "POST",
                "/api/account/two-step/confirm",
                Some(json!({"code": self.code_now(&authenticator_key)})),
            )
            .await;
        assert_eq!(confirmed.status, StatusCode::OK, "{}", confirmed.text);
        self.clock.move_on(chrono::Duration::seconds(30));
        TurnedOn {
            authenticator_key,
            backup_codes: confirmed.body["backup_codes"]
                .as_array()
                .expect("backup codes")
                .iter()
                .map(|code| code.as_str().expect("code").to_string())
                .collect(),
        }
    }

    pub async fn alex_two_step_status(&self) -> Value {
        self.alex
            .send("GET", "/api/account/two-step", None)
            .await
            .body
    }

    pub async fn sign_in_token_for_alex(&self) -> String {
        let reply = sign_in(&self.app, &email_for("Alex"), PASSWORD).await;
        text_at(&reply.body, &["sign_in_token"])
    }

    pub async fn finish_sign_in(&self, sign_in_token: &str, code: &str) -> Reply {
        Visit::new(&self.app)
            .send(
                "POST",
                "/api/account/sign-in/two-step",
                Some(json!({"sign_in_token": sign_in_token, "code": code})),
            )
            .await
    }
}

pub struct TurnedOn {
    pub authenticator_key: String,
    pub backup_codes: Vec<String>,
}

pub struct SydneyWallClock {
    pub world_time: MovableClock,
}

impl coordinate::platform::clock::Clock for SydneyWallClock {
    fn now(&self) -> chrono::NaiveDateTime {
        self.world_time.now() + chrono::Duration::hours(11)
    }

    fn now_utc(&self) -> chrono::DateTime<chrono::Utc> {
        self.world_time.now().and_utc()
    }
}
