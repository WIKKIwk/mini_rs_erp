use std::collections::HashSet;
use std::fs;
use std::path::Path;

use time::OffsetDateTime;

use super::catalog::{
    collect_manifest_paths, is_recovery_artifact, read_manifest, terminal_status, valid_checksum,
};

pub(super) fn apply_retention(root: &Path, now: OffsetDateTime) {
    let mut manifests = Vec::new();
    collect_manifest_paths(root, &mut manifests);
    let mut snapshots = manifests
        .into_iter()
        .filter_map(|path| read_manifest(&path).map(|snapshot| (path, snapshot)))
        .filter(|(_, snapshot)| terminal_status(&snapshot.status) && snapshot.completed_at_unix > 0)
        .collect::<Vec<_>>();
    snapshots.sort_by_key(|(_, snapshot)| std::cmp::Reverse(snapshot.completed_at_unix));
    let mut kept_weeks = HashSet::new();
    let mut kept_months = HashSet::new();
    let mut kept_verified = false;
    let mut kept_full = false;
    for (manifest_path, snapshot) in snapshots {
        let verified = snapshot.status == "ready"
            && snapshot.verified
            && snapshot.size_bytes > 0
            && valid_checksum(&snapshot.checksum_sha256)
            && manifest_path.parent().is_some_and(|dir| {
                dir.join(&snapshot.artifact_name)
                    .symlink_metadata()
                    .is_ok_and(|file| file.is_file() && file.len() == snapshot.size_bytes)
            });
        // Failed jobs and database-only imports must never displace the last full copy.
        let full = verified
            && snapshot.recovery_ready
            && is_recovery_artifact(Path::new(&snapshot.artifact_name));
        let protect = (verified && !kept_verified) || (full && !kept_full);
        kept_verified |= verified;
        kept_full |= full;
        let completed = OffsetDateTime::from_unix_timestamp(snapshot.completed_at_unix).ok();
        let age_days = completed
            .map(|value| (now - value).whole_days().max(0))
            .unwrap_or(i64::MAX);
        let keep = if matches!(snapshot.status.as_str(), "failed" | "cancelled") {
            age_days <= 7
        } else if age_days <= 14 {
            true
        } else if age_days <= 56 {
            completed.is_some_and(|value| kept_weeks.insert((value.year(), value.iso_week())))
        } else if age_days <= 365 {
            completed
                .is_some_and(|value| kept_months.insert((value.year(), u8::from(value.month()))))
        } else {
            false
        };
        if !keep
            && !protect
            && let Some(directory) = manifest_path.parent()
            && directory.parent() == Some(root)
            && fs::remove_dir_all(directory).is_ok()
        {
            tracing::info!(backup_id = %snapshot.id, "backup doctor pruned snapshot");
        }
    }
}
