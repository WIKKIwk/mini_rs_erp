use super::*;
use crate::core::apparatus_standard::RuntimeApparatusConfiguration;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

impl ProductionMapService {
    // The calendar can change command eligibility without a database write.
    // Share a single earliest boundary across global and scoped snapshots.
    pub(in crate::core::production_map) fn watch_capacity_boundaries(
        &self,
        now: i64,
        apparatuses: &[Arc<RuntimeApparatusConfiguration>],
        downtimes: &[ApparatusDowntime],
        reservations: &[ApparatusScheduleReservation],
    ) {
        let windows = apparatuses
            .iter()
            .flat_map(|a| &a.capacity.working_windows)
            .flat_map(|w| window_edges(now, w.weekday, w.start_minute, w.end_minute));
        let next = downtimes
            .iter()
            .filter(|d| d.active)
            .flat_map(|d| [d.starts_at_unix, d.ends_at_unix])
            .chain(
                reservations
                    .iter()
                    .filter(|r| r.status.reserves_capacity())
                    .flat_map(|r| [r.starts_at_unix, r.ends_at_unix]),
            )
            .chain(windows)
            .filter(|time| *time > now)
            .min();
        let Some(next) = next else {
            return;
        };
        let Some(deadline) = UNIX_EPOCH.checked_add(Duration::from_secs(next as u64)) else {
            return;
        };
        let next = next as u64;
        if self
            .snapshot_cache
            .capacity_boundary
            .fetch_min(next, Ordering::AcqRel)
            <= next
        {
            return;
        }
        let cache = Arc::downgrade(&self.snapshot_cache);
        let events = self.live_notify.downgrade();
        tokio::spawn(async move {
            while let Ok(delay) = deadline.duration_since(SystemTime::now()) {
                tokio::time::sleep(delay).await;
            }
            if let Some(cache) = cache.upgrade()
                && cache
                    .capacity_boundary
                    .compare_exchange(next, u64::MAX, Ordering::AcqRel, Ordering::Acquire)
                    .is_ok()
            {
                cache.revision.fetch_add(1, Ordering::AcqRel);
                if let Some(sender) = events.upgrade() {
                    let _ = sender.send(ProductionMapLiveEvent::Invalidate);
                }
            }
        });
    }
}

// fits_windows checks the entire next 60 seconds in UTC. The last valid
// claim is therefore exactly one minute before the exclusive end.
fn window_edges(now: i64, weekday: u8, start: u16, end: u16) -> [i64; 2] {
    const DAY: i64 = 86400;
    const WEEK: i64 = 7 * DAY;
    let monday = (now.div_euclid(DAY) + 3).div_euclid(7) * WEEK - 3 * DAY;
    let day = monday + (i64::from(weekday) - 1) * DAY;
    [day + i64::from(start) * 60, day + i64::from(end) * 60 - 59]
        .map(|edge| if edge <= now { edge + WEEK } else { edge })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn next_window_edges_include_the_last_valid_start_and_wrap_weeks() {
        let monday = 4 * 86400;
        let start = monday + 8 * 3600;
        let last = monday + 10 * 3600 - 60;
        assert_eq!(window_edges(start - 1, 1, 480, 600), [start, last + 1]);
        assert_eq!(window_edges(last, 1, 480, 600), [start + 604800, last + 1]);
        assert_eq!(
            window_edges(last + 1, 1, 480, 600),
            [start + 604800, last + 604801]
        );
    }
}
