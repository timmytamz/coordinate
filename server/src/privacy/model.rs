use chrono::NaiveDateTime;
use serde::Serialize;

use crate::security_activity::model::SecurityActivity;
use crate::two_step::model::TwoStepStatus;

#[derive(Debug, Serialize)]
pub struct DeviceForAgents {
    pub name: String,
    pub last_used_at: NaiveDateTime,
}

#[derive(Debug, Serialize)]
pub struct PrivacyForAgents {
    pub two_step: TwoStepStatus,
    pub devices: Vec<DeviceForAgents>,
    pub security_activity: Vec<SecurityActivity>,
    pub browser_only: &'static str,
}
