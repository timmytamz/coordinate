use super::model::{ChangeReceipt, NotUndone, UndoReport};
use crate::household::Household;
use crate::platform::errors::{HouseholdError, HouseholdResult};

impl ChangeReceipt {
    pub fn of(change_ids: Vec<String>) -> ChangeReceipt {
        ChangeReceipt {
            cleared: change_ids.len(),
            change_ids,
        }
    }
}

impl Household {
    pub async fn undo_changes(&self, change_ids: &[String]) -> HouseholdResult<UndoReport> {
        let mut report = UndoReport::default();
        for change_id in change_ids {
            match self.undo(change_id).await {
                Ok(entry) => report.undone.push(entry),
                Err(problem @ (HouseholdError::NotFound(_) | HouseholdError::Conflict(_))) => {
                    report.not_undone.push(NotUndone {
                        change_id: change_id.clone(),
                        reason: problem.to_string(),
                    })
                }
                Err(problem) => return Err(problem),
            }
        }
        Ok(report)
    }
}
