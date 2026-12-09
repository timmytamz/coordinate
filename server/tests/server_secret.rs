use chrono::NaiveDate;
use coordinate::coordinate::Coordinate;
use coordinate::platform::clock::FixedClock;
use coordinate::platform::database::Database;
use libsql::params;

const A_DIFFERENT_SECRET: &str = "a-different-secret-that-is-long-enough-0123456789";

fn saturday_morning() -> FixedClock {
    FixedClock::at(
        NaiveDate::from_ymd_opt(2026, 12, 5)
            .and_then(|day| day.and_hms_opt(9, 0, 0))
            .expect("a real moment"),
    )
}

async fn secret_kept_in_the_database(database: &Database) -> Option<String> {
    let connection = database.lock().await;
    let mut rows = connection
        .query(
            "SELECT value FROM settings WHERE name = 'server_secret'",
            params![],
        )
        .await
        .expect("settings can be read");
    let row = rows.next().await.expect("a row or none");
    row.map(|row| row.get::<String>(0).expect("the secret text"))
}

async fn a_database_that_made_its_own_secret() -> (Database, String) {
    let database = Database::in_memory().await.expect("in-memory database");
    Coordinate::start_holding(database.clone(), saturday_morning(), None)
        .await
        .expect("Coordinate starts");
    let secret = secret_kept_in_the_database(&database)
        .await
        .expect("a secret was made");
    (database, secret)
}

#[tokio::test]
async fn with_no_secret_from_outside_coordinate_keeps_its_own_in_the_database() {
    let (database, secret) = a_database_that_made_its_own_secret().await;

    assert_eq!(
        (
            secret.len() >= 32,
            secret_kept_in_the_database(&database).await
        ),
        (true, Some(secret))
    );
}

#[tokio::test]
async fn once_the_same_secret_is_held_outside_the_copy_in_the_database_is_removed() {
    let (database, secret) = a_database_that_made_its_own_secret().await;

    Coordinate::start_holding(database.clone(), saturday_morning(), Some(secret))
        .await
        .expect("Coordinate starts");

    assert_eq!(secret_kept_in_the_database(&database).await, None);
}

#[tokio::test]
async fn a_different_secret_from_outside_never_removes_the_one_in_the_database() {
    let (database, secret) = a_database_that_made_its_own_secret().await;

    Coordinate::start_holding(
        database.clone(),
        saturday_morning(),
        Some(A_DIFFERENT_SECRET.into()),
    )
    .await
    .expect("Coordinate starts");

    assert_eq!(secret_kept_in_the_database(&database).await, Some(secret));
}
