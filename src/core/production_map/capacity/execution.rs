use super::{ApparatusDowntime, ApparatusScheduleReservation, ApparatusScheduleStatus};
use crate::core::apparatus_standard::ApparatusCapacityProjection;
use crate::core::production_map::{ProductionMapError, service_capacity_scheduler};
use std::collections::{BTreeMap, BTreeSet};

/// Current occupancy is per order. A paused reservation does not occupy a
/// slot, but resuming will activate its original interval again.
pub(crate) struct ExecutionCapacity<'a> {
    available: Result<(), ProductionMapError>,
    slots: Option<usize>,
    occupied: BTreeSet<String>,
    reservations: Vec<&'a ApparatusScheduleReservation>,
}

impl<'a> ExecutionCapacity<'a> {
    pub(crate) fn new(
        profile: &ApparatusCapacityProjection,
        now: i64,
        downtimes: &[ApparatusDowntime],
        reservations: &'a [ApparatusScheduleReservation],
    ) -> Self {
        let available = if downtimes.iter().any(|d| {
            d.active
                && d.apparatus_id == profile.apparatus_id
                && d.starts_at_unix <= now
                && now < d.ends_at_unix
        }) {
            Err(ProductionMapError::CapacityUnavailable)
        } else if !service_capacity_scheduler::fits_windows(
            profile
                .working_windows
                .iter()
                .map(|w| (w.weekday, w.start_minute, w.end_minute)),
            now,
            now + 60,
        ) {
            Err(ProductionMapError::CapacityNoWorkingWindow)
        } else {
            Ok(())
        };
        let reservations: Vec<_> = reservations
            .iter()
            .filter(|r| {
                r.apparatus_id == profile.apparatus_id
                    && (r.status.reserves_capacity() || r.status == ApparatusScheduleStatus::Paused)
            })
            .collect();
        let occupied = reservations
            .iter()
            .filter(|r| {
                r.status.reserves_capacity() && r.starts_at_unix <= now && now < r.ends_at_unix
            })
            .map(|r| r.order_id.trim().to_owned())
            .collect();
        Self {
            available,
            slots: profile
                .finite_capacity
                .then_some(usize::from(profile.capacity_slots)),
            occupied,
            reservations,
        }
    }

    pub(crate) fn occupy(&mut self, order: &str) {
        self.occupied.insert(order.trim().to_owned());
    }

    pub(crate) fn check(&self, order: &str) -> Result<(), ProductionMapError> {
        self.available.clone()?;
        let Some(slots) = self.slots else {
            return Ok(());
        };
        if self
            .occupied
            .iter()
            .filter(|id| !id.eq_ignore_ascii_case(order))
            .count()
            >= slots
        {
            return Err(ProductionMapError::CapacityConflict);
        }
        // Start / Resume activates every paused interval for this order. Only
        // check intervals being restored, not unrelated historical overlaps.
        for paused in self
            .reservations
            .iter()
            .filter(|r| r.status == ApparatusScheduleStatus::Paused && r.order_id == order)
        {
            let mut changes = BTreeMap::<i64, i64>::new();
            for r in &self.reservations {
                if !r.status.reserves_capacity() && r.order_id != order {
                    continue;
                }
                let start = r.starts_at_unix.max(paused.starts_at_unix);
                let end = r.ends_at_unix.min(paused.ends_at_unix);
                if start < end {
                    *changes.entry(start).or_default() += 1;
                    *changes.entry(end).or_default() -= 1;
                }
            }
            let mut count = 0;
            for change in changes.values() {
                count += change;
                if count > slots as i64 {
                    return Err(ProductionMapError::CapacityConflict);
                }
            }
        }
        Ok(())
    }
}
