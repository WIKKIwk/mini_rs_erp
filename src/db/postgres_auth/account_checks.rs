//! Share the PostgreSQL read only among checks queued before it starts.
//! No session, role grant, credential or completed access decision is cached.
use super::{AdminPortError, AdminState, PgPool};
use std::collections::BTreeMap;
use std::sync::Mutex;
use tokio::sync::{mpsc, oneshot};

const MAX_PENDING: usize = 1024;
type Request = (String, oneshot::Sender<bool>);
type Batch = BTreeMap<String, Vec<oneshot::Sender<bool>>>;

#[derive(Default)]
pub(super) struct AccountChecks {
    pending: Mutex<Option<mpsc::Sender<Request>>>,
    #[cfg(test)]
    reads: std::sync::atomic::AtomicUsize,
}

impl AccountChecks {
    pub(super) async fn active(&self, pool: &PgPool, id: &str) -> Result<bool, AdminPortError> {
        self.submit(pool, id.trim())
            .await
            .map_err(|_| AdminPortError::LookupFailed)
    }

    fn submit(&self, pool: &PgPool, id: &str) -> oneshot::Receiver<bool> {
        let (reply, result) = oneshot::channel();
        let mut request = (id.to_owned(), reply);
        let mut pending = self.pending.lock().unwrap();
        if let Some(sender) = pending.as_ref() {
            match sender.try_send(request) {
                Ok(()) => return result,
                Err(error) => request = error.into_inner(), // Full or already sealed.
            }
        }
        let (tx, rx) = mpsc::channel(MAX_PENDING);
        tx.try_send(request).expect("new batch has space");
        *pending = Some(tx);
        drop(pending);

        // The task owns the batch even if the first socket disconnects.
        // Dropping a reply on any error makes that caller fail closed.
        let pool = pool.clone();
        #[cfg(test)]
        self.reads
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        tokio::spawn(async move {
            tokio::task::yield_now().await;
            if dispatch(pool, rx).await.is_err() {
                tracing::warn!("account validation query failed");
            }
        });
        result
    }
}

async fn seal(rx: &mut mpsc::Receiver<Request>) -> Batch {
    rx.close();
    let mut batch = Batch::new();
    while let Some((id, reply)) = rx.recv().await {
        if !reply.is_closed() {
            batch.entry(id).or_default().push(reply);
        }
    }
    batch
}

async fn dispatch(pool: PgPool, mut rx: mpsc::Receiver<Request>) -> Result<(), sqlx::Error> {
    let mut conn = pool.acquire().await?;
    // Requests may join while the pool is busy, never once SQL is in flight.
    let mut batch = seal(&mut rx).await;
    if batch.is_empty() {
        return Ok(());
    }
    let ids = batch.keys().map(String::as_str).collect::<Vec<_>>();
    let rows = sqlx::query_as::<_, (String, bool, Option<serde_json::Value>)>(
        "SELECT requested.ref, a.principal_ref IS NOT NULL AS present, a.access_state
         FROM unnest($1::text[]) AS requested(ref)
         LEFT JOIN mini_auth_accounts a ON a.principal_ref = requested.ref",
    )
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?;
    drop(conn);
    for (id, present, payload) in rows {
        // Only an explicit SQL miss gets the directory-account default.
        // A malformed row must not authorize its account or deny other IDs.
        let state = match (present, payload) {
            (false, None) => AdminState::default(),
            (true, Some(value)) => match serde_json::from_value::<AdminState>(value) {
                Ok(state) => state,
                Err(_) => continue,
            },
            _ => continue,
        };
        if let Some(replies) = batch.remove(&id) {
            for reply in replies {
                let _ = reply.send(state.is_active());
            }
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "account_checks_tests.rs"]
mod tests;
