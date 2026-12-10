use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use libsql::{Builder, Connection};
use tokio::sync::{Mutex, MutexGuard};

use super::clock::{Clock, SystemClock};
use super::errors::HouseholdResult;
use super::location::DatabaseLocation;
use super::migrations::bring_up_to_date;
use super::rows::stored_time;

const LOCAL_FILE_SETTINGS: &str =
    "PRAGMA journal_mode = WAL; PRAGMA foreign_keys = OFF; PRAGMA secure_delete = ON;";
const WRITE_THROUGH: &str = "PRAGMA wal_checkpoint(TRUNCATE);";
const CHECK_LINKS: &str = "PRAGMA foreign_keys = ON;";
const IN_MEMORY: &str = ":memory:";
const CLOUD_CONNECTIONS: usize = 6;

pub(crate) type Reconnect = Arc<dyn Fn() -> libsql::Result<Connection> + Send + Sync>;

#[derive(Clone)]
pub struct Database {
    connections: Arc<Vec<Mutex<Connection>>>,
    next_to_wait_for: Arc<AtomicUsize>,
    is_in_the_cloud: bool,
    reconnect: Option<Reconnect>,
}

impl Database {
    pub async fn open(location: &DatabaseLocation) -> HouseholdResult<Database> {
        match location {
            DatabaseLocation::LocalFile(path) => {
                let file = Builder::new_local(path).build().await?;
                Database::prepare(file.connect()?, Some(LOCAL_FILE_SETTINGS)).await
            }
            DatabaseLocation::Turso { address, token } => {
                let cloud = Builder::new_remote(address.clone(), token.clone())
                    .build()
                    .await?;
                let connections = (0..CLOUD_CONNECTIONS)
                    .map(|_| cloud.connect())
                    .collect::<Result<Vec<_>, _>>()?;
                let cloud = Arc::new(cloud);
                let reconnect: Reconnect = Arc::new(move || cloud.connect());
                Ok(Database::prepare_all(connections, None)
                    .await?
                    .fresh_on_every_lock(reconnect))
            }
        }
    }

    pub async fn in_memory() -> HouseholdResult<Database> {
        let memory = Builder::new_local(IN_MEMORY).build().await?;
        Database::prepare(memory.connect()?, Some(LOCAL_FILE_SETTINGS)).await
    }

    async fn prepare(
        connection: Connection,
        local_settings: Option<&str>,
    ) -> HouseholdResult<Database> {
        Database::prepare_all(vec![connection], local_settings).await
    }

    async fn prepare_all(
        connections: Vec<Connection>,
        local_settings: Option<&str>,
    ) -> HouseholdResult<Database> {
        let connection = &connections[0];
        if let Some(settings) = local_settings {
            connection.execute_batch(settings).await?;
        }
        bring_up_to_date(connection, &stored_time(SystemClock.now())).await?;
        if local_settings.is_some() {
            connection.execute_batch(WRITE_THROUGH).await?;
            connection.execute_batch(CHECK_LINKS).await?;
        }
        Ok(Database {
            connections: Arc::new(connections.into_iter().map(Mutex::new).collect()),
            next_to_wait_for: Arc::default(),
            is_in_the_cloud: local_settings.is_none(),
            reconnect: None,
        })
    }

    // why: a Turso stream can expire between requests (a frozen Lambda's clock stops), giving "stream not found"; a new stream costs no extra round trip
    pub(crate) fn fresh_on_every_lock(mut self, reconnect: Reconnect) -> Database {
        self.reconnect = Some(reconnect);
        self
    }

    fn freshen(&self, connection: &mut MutexGuard<'_, Connection>) {
        if let Some(reconnect) = &self.reconnect
            && let Ok(fresh) = reconnect()
        {
            **connection = fresh;
        }
    }

    pub fn is_in_the_cloud(&self) -> bool {
        self.is_in_the_cloud
    }

    // why: each Turso round trip is slow, so requests take whichever connection is free instead of queueing behind one
    pub async fn lock(&self) -> MutexGuard<'_, Connection> {
        let mut connection = match self
            .connections
            .iter()
            .find_map(|connection| connection.try_lock().ok())
        {
            Some(free) => free,
            None => {
                let slot =
                    self.next_to_wait_for.fetch_add(1, Ordering::Relaxed) % self.connections.len();
                self.connections[slot].lock().await
            }
        };
        self.freshen(&mut connection);
        connection
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use libsql::Builder;

    use super::Database;

    #[tokio::test]
    async fn a_second_request_does_not_wait_while_another_is_using_the_database() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = Builder::new_local(folder.path().join("shared.db"))
            .build()
            .await
            .expect("a database file");
        let connections = vec![file.connect().unwrap(), file.connect().unwrap()];
        let database = Database::prepare_all(connections, None).await.unwrap();

        let _busy = database.lock().await;
        let second = tokio::time::timeout(Duration::from_millis(200), database.lock()).await;

        assert!(second.is_ok());
    }

    async fn shared_file_database() -> (tempfile::TempDir, libsql::Database) {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = Builder::new_local(folder.path().join("shared.db"))
            .build()
            .await
            .expect("a database file");
        (folder, file)
    }

    fn counting_reconnect(
        file: Arc<libsql::Database>,
        count: Arc<AtomicUsize>,
    ) -> super::Reconnect {
        Arc::new(move || {
            count.fetch_add(1, Ordering::SeqCst);
            file.connect()
        })
    }

    #[tokio::test]
    async fn every_request_to_the_cloud_gets_a_fresh_connection() {
        let (_folder, file) = shared_file_database().await;
        let file = Arc::new(file);
        let reconnects = Arc::new(AtomicUsize::new(0));
        let database = Database::prepare_all(vec![file.connect().unwrap()], None)
            .await
            .unwrap()
            .fresh_on_every_lock(counting_reconnect(file.clone(), reconnects.clone()));

        drop(database.lock().await);
        drop(database.lock().await);

        assert_eq!(reconnects.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn a_fresh_cloud_connection_still_answers() {
        let (_folder, file) = shared_file_database().await;
        let file = Arc::new(file);
        let database = Database::prepare_all(vec![file.connect().unwrap()], None)
            .await
            .unwrap()
            .fresh_on_every_lock(counting_reconnect(file.clone(), Arc::default()));

        let fresh = database.lock().await;

        assert!(fresh.query("SELECT 1", ()).await.is_ok());
    }

    #[tokio::test]
    async fn a_file_on_this_computer_keeps_its_one_connection() {
        let database = Database::in_memory().await.unwrap();
        database
            .lock()
            .await
            .execute("CREATE TEMP TABLE kept (id INTEGER)", ())
            .await
            .unwrap();

        let same = database.lock().await;

        assert!(same.query("SELECT id FROM kept", ()).await.is_ok());
    }
}
