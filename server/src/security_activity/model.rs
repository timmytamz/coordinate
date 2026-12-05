use chrono::NaiveDateTime;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SecurityEvent {
    SignedUp,
    SignedIn,
    WrongPassword,
    WrongTwoStepCode,
    BackupCodeUsed,
    TwoStepOn,
    TwoStepOff,
    BackupCodesRenewed,
    PasswordChanged,
    PasswordReset,
    DeviceSignedOut,
    SignedOutOtherDevices,
    SignedOutEverywhere,
}

#[derive(Debug, Clone, Serialize)]
pub struct SecurityActivity {
    pub what: String,
    pub device: String,
    pub at: NaiveDateTime,
}
