use chrono::NaiveDateTime;
use libsql::{Connection, Row, params};

use super::model::{StoredTwoStep, WaitingSignIn};
use crate::platform::errors::HouseholdResult;
use crate::platform::rows::{count_of, fetch_optional, stored_time};

fn two_step_from_row(row: &Row) -> HouseholdResult<StoredTwoStep> {
    Ok(StoredTwoStep {
        sealed_key: row.get(0)?,
        waiting_key: row.get(1)?,
    })
}

fn waiting_sign_in_from_row(row: &Row) -> HouseholdResult<WaitingSignIn> {
    Ok(WaitingSignIn {
        account_id: row.get(0)?,
        device: row.get(1)?,
    })
}

pub async fn two_step_of(
    connection: &Connection,
    account_id: &str,
) -> HouseholdResult<Option<StoredTwoStep>> {
    fetch_optional(
        connection,
        "SELECT sealed_key, waiting_key FROM two_step WHERE account_id = ?1",
        params![account_id],
        two_step_from_row,
    )
    .await
}

pub async fn save_waiting_key(
    connection: &Connection,
    account_id: &str,
    sealed_key: &str,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO two_step (account_id, waiting_key) VALUES (?1, ?2) ON CONFLICT (account_id) DO UPDATE SET waiting_key = excluded.waiting_key",
            params![account_id, sealed_key],
        )
        .await?;
    Ok(())
}

pub async fn switch_on_waiting_key(
    connection: &Connection,
    account_id: &str,
    used_step: i64,
) -> HouseholdResult<bool> {
    let changed = connection
        .execute(
            "UPDATE two_step SET sealed_key = waiting_key, waiting_key = NULL, last_used_step = ?2 WHERE account_id = ?1 AND sealed_key IS NULL AND waiting_key IS NOT NULL",
            params![account_id, used_step],
        )
        .await?;
    Ok(changed == 1)
}

pub async fn claim_step(
    connection: &Connection,
    account_id: &str,
    step: i64,
) -> HouseholdResult<bool> {
    let changed = connection
        .execute(
            "UPDATE two_step SET last_used_step = ?2 WHERE account_id = ?1 AND last_used_step < ?2",
            params![account_id, step],
        )
        .await?;
    Ok(changed == 1)
}

pub async fn forget_two_step_of(connection: &Connection, account_id: &str) -> HouseholdResult<()> {
    for statement in [
        "DELETE FROM two_step WHERE account_id = ?1",
        "DELETE FROM backup_codes WHERE account_id = ?1",
        "DELETE FROM sign_ins_waiting_for_a_code WHERE account_id = ?1",
    ] {
        connection.execute(statement, params![account_id]).await?;
    }
    Ok(())
}

pub async fn replace_backup_codes(
    connection: &Connection,
    account_id: &str,
    code_hashes: &[String],
) -> HouseholdResult<()> {
    connection
        .execute(
            "DELETE FROM backup_codes WHERE account_id = ?1",
            params![account_id],
        )
        .await?;
    for code_hash in code_hashes {
        connection
            .execute(
                "INSERT INTO backup_codes (account_id, code_hash) VALUES (?1, ?2)",
                params![account_id, code_hash.as_str()],
            )
            .await?;
    }
    Ok(())
}

pub async fn use_up_backup_code(
    connection: &Connection,
    account_id: &str,
    code_hash: &str,
) -> HouseholdResult<bool> {
    let removed = connection
        .execute(
            "DELETE FROM backup_codes WHERE account_id = ?1 AND code_hash = ?2",
            params![account_id, code_hash],
        )
        .await?;
    Ok(removed == 1)
}

pub async fn backup_codes_left(connection: &Connection, account_id: &str) -> HouseholdResult<i64> {
    count_of(
        connection,
        "SELECT COUNT(*) FROM backup_codes WHERE account_id = ?1",
        params![account_id],
    )
    .await
}

pub async fn save_waiting_sign_in(
    connection: &Connection,
    token_hash: &str,
    waiting: &WaitingSignIn,
    expires_at: NaiveDateTime,
) -> HouseholdResult<()> {
    connection
        .execute(
            "INSERT INTO sign_ins_waiting_for_a_code (token_hash, account_id, device, expires_at) VALUES (?1, ?2, ?3, ?4)",
            params![token_hash, waiting.account_id.as_str(), waiting.device.as_str(), stored_time(expires_at)],
        )
        .await?;
    Ok(())
}

pub async fn waiting_sign_in(
    connection: &Connection,
    token_hash: &str,
    now: NaiveDateTime,
) -> HouseholdResult<Option<WaitingSignIn>> {
    connection
        .execute(
            "DELETE FROM sign_ins_waiting_for_a_code WHERE expires_at <= ?1",
            params![stored_time(now)],
        )
        .await?;
    fetch_optional(
        connection,
        "SELECT account_id, device FROM sign_ins_waiting_for_a_code WHERE token_hash = ?1",
        params![token_hash],
        waiting_sign_in_from_row,
    )
    .await
}

pub async fn finish_waiting_sign_in(
    connection: &Connection,
    token_hash: &str,
) -> HouseholdResult<bool> {
    let removed = connection
        .execute(
            "DELETE FROM sign_ins_waiting_for_a_code WHERE token_hash = ?1",
            params![token_hash],
        )
        .await?;
    Ok(removed == 1)
}
