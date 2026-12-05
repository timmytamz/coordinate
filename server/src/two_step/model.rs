use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct TwoStepStatus {
    pub is_on: bool,
    pub backup_codes_left: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct AuthenticatorSetUp {
    pub key: String,
    pub address: String,
    pub picture: Vec<Vec<bool>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BackupCodes {
    pub backup_codes: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PasswordCheck {
    pub password: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CodeCheck {
    pub code: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PasswordAndCode {
    pub password: String,
    pub code: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SecondStep {
    pub sign_in_token: String,
    pub code: String,
}

pub struct StoredTwoStep {
    pub sealed_key: Option<String>,
    pub waiting_key: Option<String>,
}

pub struct WaitingSignIn {
    pub account_id: String,
    pub device: String,
}
