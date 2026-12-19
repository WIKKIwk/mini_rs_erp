//! The order projection spans several existing pool-backed repositories. A read
//! lends them a single PostgreSQL session with one outer MVCC transaction.
//! Repository transactions become savepoints through SQLx's transaction manager.
use sqlx::postgres::{PgConnectOptions, PgPoolOptions, PgTransactionManager};
use sqlx::{PgPool, TransactionManager};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

#[derive(Clone)]
pub(crate) struct OrderPageDatabase {
    maps: super::postgres_production_map::PageMapCaches,
    options: Arc<PgConnectOptions>,
    slots: Arc<Semaphore>,
    timeout: Duration,
    idle: Arc<Mutex<Vec<ReadSession>>>,
}

struct ReadSession {
    pool: PgPool,
    pinned: Arc<AtomicBool>,
}

pub(crate) struct PageTransaction {
    maps: super::postgres_production_map::PageMapCaches,
    session: ReadSession,
    idle: Arc<Mutex<Vec<ReadSession>>>,
    _slot: OwnedSemaphorePermit,
}

impl OrderPageDatabase {
    // Mixed SQLite/PostgreSQL and separate database deployments keep their
    // original readers; one PostgreSQL snapshot cannot cover both backends.
    pub(crate) fn for_stores(
        source: &PgPool,
        calculate: Option<&PgPool>,
        pending: Option<&PgPool>,
    ) -> Option<Self> {
        let source_options = source.connect_options();
        let same = |pool: &PgPool| {
            let other = pool.connect_options();
            source_options.get_host() == other.get_host()
                && source_options.get_port() == other.get_port()
                && source_options.get_socket() == other.get_socket()
                && source_options.get_database() == other.get_database()
                && source_options.get_username() == other.get_username()
                && source_options.get_options() == other.get_options()
        };
        (same(calculate?) && pending.is_none_or(same)).then(|| Self::new(source))
    }

    pub(crate) fn new(source: &PgPool) -> Self {
        Self {
            maps: Default::default(),
            options: source.connect_options(),
            idle: Default::default(),
            slots: Arc::new(Semaphore::new(
                source.options().get_max_connections() as usize
            )),
            timeout: source.options().get_acquire_timeout(),
        }
    }

    pub(crate) async fn begin(&self) -> Result<PageTransaction, sqlx::Error> {
        let slot = tokio::time::timeout(self.timeout, self.slots.clone().acquire_owned())
            .await
            .map_err(|_| sqlx::Error::PoolTimedOut)?
            .map_err(|_| sqlx::Error::PoolClosed)?;
        let session = self
            .idle
            .lock()
            .expect("order page session cache")
            .pop()
            .unwrap_or_else(|| self.new_session());
        let mut conn = tokio::time::timeout(self.timeout, session.pool.acquire())
            .await
            .map_err(|_| sqlx::Error::PoolTimedOut)??;
        PgTransactionManager::begin(
            &mut conn,
            Some("BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY".into()),
        )
        .await?;
        session.pinned.store(true, Ordering::Release);
        drop(conn);
        Ok(PageTransaction {
            maps: self.maps.clone(),
            session,
            idle: self.idle.clone(),
            _slot: slot,
        })
    }

    fn new_session(&self) -> ReadSession {
        let pinned = Arc::new(AtomicBool::new(false));
        let in_use = pinned.clone();
        let pool = PgPoolOptions::new()
            .max_connections(1)
            .min_connections(0)
            .idle_timeout(None)
            .max_lifetime(None)
            // The caller already owns this backend. A parallel domain read
            // queued behind the WIP sort is part of the same read operation;
            // the shared pool's admission timeout only applies when entering.
            .acquire_timeout(self.timeout.max(Duration::from_secs(15)))
            .test_before_acquire(true)
            .after_connect(move |_, _| {
                // An idle backend may reconnect before the next read begins.
                // Once a snapshot is pinned, a replacement must never serve it.
                let replacement = in_use.load(Ordering::Acquire);
                Box::pin(async move {
                    if replacement {
                        Err(sqlx::Error::Protocol(
                            "order snapshot session was lost".into(),
                        ))
                    } else {
                        Ok(())
                    }
                })
            })
            .connect_lazy_with(
                self.options
                    .as_ref()
                    .clone()
                    .application_name("mini_erp_order_page"),
            );
        ReadSession { pool, pinned }
    }
}

impl PageTransaction {
    pub(crate) fn production_maps(&self) -> super::postgres_production_map::PostgresProductionMapStore {
        self.maps.reader(self.pool().clone())
    }

    pub(crate) fn pool(&self) -> &PgPool {
        &self.session.pool
    }

    pub(crate) async fn finish(&self) -> Result<(), sqlx::Error> {
        let mut conn = self.pool().acquire().await?;
        // A swallowed optional-query error can leave PostgreSQL in a failed
        // transaction. Do not publish a partial projection in that case.
        sqlx::query("SELECT 1").execute(&mut *conn).await?;
        PgTransactionManager::commit(&mut conn).await?;
        self.session.pinned.store(false, Ordering::Release);
        Ok(())
    }
}

impl Drop for PageTransaction {
    fn drop(&mut self) {
        // Cancelled/failed reads discard their physical backend. A successful
        // read returns an idle, committed session only after it releases scope.
        if !self.session.pinned.load(Ordering::Acquire) {
            self.idle
                .lock()
                .expect("order page session cache")
                .push(ReadSession {
                    pool: self.session.pool.clone(),
                    pinned: self.session.pinned.clone(),
                });
        }
    }
}
