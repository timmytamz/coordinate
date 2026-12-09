use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use crate::feedback::model::SentFeedback;
use crate::households::model::HouseholdSummary;
use crate::members::model::Role;
use crate::oauth::model::ConnectedApp;
use crate::security_activity::model::SecurityActivity;
use crate::two_step::model::TwoStepStatus;

#[derive(Debug, Clone)]
pub struct Account {
    pub id: String,
    pub email: String,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct StoredAccount {
    pub account: Account,
    pub password_hash: String,
    pub recovery_hash: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SignUp {
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(Clone, Copy)]
pub struct NewAccount<'new> {
    pub name: &'new str,
    pub email: &'new str,
    pub password: &'new str,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SignIn {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PasswordReset {
    pub email: String,
    pub recovery_code: String,
    pub new_password: String,
    #[serde(default)]
    pub code: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PasswordChange {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AccountDeletion {
    pub password: String,
    #[serde(default)]
    pub code: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RecoveryCode {
    pub recovery_code: String,
}

pub struct SignedInSession {
    pub token: String,
    pub recovery_code: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub struct ComingFrom<'from> {
    pub network: &'from str,
    pub device: &'from str,
}

pub enum SignInOutcome {
    SignedIn(SignedInSession),
    CodeNeeded { sign_in_token: String },
}

#[derive(Debug, Clone, Serialize)]
pub struct AccountOverview {
    pub name: String,
    pub email: String,
    pub households: Vec<HouseholdSummary>,
    pub signed_in_devices: i64,
}

pub struct NewAccountRow<'row> {
    pub id: &'row str,
    pub email: &'row str,
    pub name: &'row str,
    pub password_hash: &'row str,
    pub recovery_hash: &'row str,
    pub created_at: &'row str,
}

#[derive(Debug, Clone, Serialize)]
pub struct SignedInDevice {
    pub id: String,
    pub name: String,
    pub last_used_at: NaiveDateTime,
    pub is_this_device: bool,
}

#[derive(Debug, Serialize)]
pub struct MyAccount {
    pub name: String,
    pub email: String,
}

#[derive(Debug, Serialize)]
pub struct MyHouseholdData {
    pub name: String,
    pub role: Role,
    pub connected_apps: Vec<ConnectedApp>,
    pub feedback: Vec<SentFeedback>,
}

#[derive(Debug, Serialize)]
pub struct MyData {
    pub account: MyAccount,
    pub two_step: TwoStepStatus,
    pub households: Vec<MyHouseholdData>,
    pub devices: Vec<SignedInDevice>,
    pub security_activity: Vec<SecurityActivity>,
}
