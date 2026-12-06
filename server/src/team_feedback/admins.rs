use std::sync::Arc;

const ADMINS_SETTING: &str = "COORDINATE_TEAM_FEEDBACK_ADMINS";

#[derive(Clone, Default)]
pub struct TeamInboxAdmins {
    emails: Arc<Vec<String>>,
}

impl TeamInboxAdmins {
    pub fn from_environment() -> TeamInboxAdmins {
        TeamInboxAdmins::from_list(&std::env::var(ADMINS_SETTING).unwrap_or_default())
    }

    pub fn from_list(list: &str) -> TeamInboxAdmins {
        let emails = list
            .split(',')
            .map(|email| email.trim().to_lowercase())
            .filter(|email| email.contains('@'))
            .collect();
        TeamInboxAdmins {
            emails: Arc::new(emails),
        }
    }

    pub fn is_inbox_open(&self) -> bool {
        !self.emails.is_empty()
    }

    pub fn includes(&self, email: &str) -> bool {
        let email = email.trim().to_lowercase();
        self.emails.contains(&email)
    }
}
