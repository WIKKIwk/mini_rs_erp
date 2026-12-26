use super::*;
use std::path::Path;

use super::catalog::read_manifest;

#[test]
fn scanner_groups_dump_and_sql_as_one_snapshot() {
    let root = tempfile::tempdir().expect("backup root");
    let directory = root.path().join("20260717_020000");
    fs::create_dir_all(&directory).expect("backup directory");
    fs::write(directory.join("mini.dump"), b"dump").expect("dump");
    fs::write(directory.join("mini.sql"), b"sql").expect("sql");
    let checksum = sha256_file(&directory.join("mini.dump")).expect("checksum");
    fs::write(
        directory.join("SHA256SUMS"),
        format!("{checksum}  mini.dump\n"),
    )
    .expect("checksums");

    let report = scan_backup_root(
        root.path(),
        OffsetDateTime::now_utc(),
        DEFAULT_HEALTH_MAX_AGE_HOURS,
        None,
    )
    .report;

    assert_eq!(report.file_count, 2);
    assert_eq!(report.snapshot_count, 1);
    assert_eq!(report.snapshots.len(), 1);
    assert!(report.snapshots[0].verified);
    assert_eq!(report.snapshots[0].artifact_name, "mini.dump");
    assert!(
        !report.healthy,
        "database-only backups do not prove full recovery"
    );
}

#[test]
fn interrupted_manifest_is_marked_failed_on_startup() {
    let root = tempfile::tempdir().expect("backup root");
    let directory = root.path().join("backup-interrupted");
    let snapshot = AdminServerMonitorBackupSnapshot {
        id: "backup-interrupted".to_string(),
        status: "running".to_string(),
        created_at_unix: OffsetDateTime::now_utc().unix_timestamp(),
        ..Default::default()
    };
    write_manifest(&directory, &snapshot).expect("manifest");
    let _doctor = BackupDoctor::for_test(root.path(), "missing.sh", "postgres://test");

    let recovered = read_manifest(&directory.join(MANIFEST_NAME)).expect("recovered");
    assert_eq!(recovered.status, "failed");
    assert!(recovered.error.contains("qayta ishga"));
}

#[test]
fn retention_prunes_expired_managed_snapshots_but_not_legacy_directories() {
    let root = tempfile::tempdir().expect("backup root");
    let now = OffsetDateTime::now_utc();
    let recent = root.path().join("backup-recent");
    let expired = root.path().join("backup-expired");
    let failed = root.path().join("backup-failed");
    let legacy = root.path().join("legacy-without-manifest");

    write_test_snapshot(
        &recent,
        "backup-recent",
        "ready",
        now - time::Duration::days(2),
    );
    write_test_snapshot(
        &expired,
        "backup-expired",
        "ready",
        now - time::Duration::days(400),
    );
    write_test_snapshot(
        &failed,
        "backup-failed",
        "failed",
        now - time::Duration::days(8),
    );
    fs::create_dir_all(&legacy).expect("legacy directory");
    fs::write(legacy.join("legacy.dump"), b"legacy").expect("legacy dump");

    apply_retention(root.path(), now);

    assert!(recent.is_dir());
    assert!(!expired.exists());
    assert!(!failed.exists());
    assert!(legacy.is_dir());
}

#[test]
fn health_requires_a_recent_verified_snapshot() {
    let root = tempfile::tempdir().expect("backup root");
    let now = OffsetDateTime::now_utc();
    let directory = root.path().join("backup-recent");
    write_test_snapshot(
        &directory,
        "backup-recent",
        "ready",
        now - time::Duration::hours(2),
    );

    let healthy = scan_backup_root(root.path(), now, 30, None).report;
    let stale = scan_backup_root(root.path(), now + time::Duration::hours(31), 30, None).report;

    assert!(healthy.healthy);
    assert!(!stale.healthy);
}

fn write_test_snapshot(directory: &Path, id: &str, status: &str, completed: OffsetDateTime) {
    fs::create_dir_all(directory).expect("snapshot directory");
    let artifact = directory.join("mini_rs_erp.accord-backup.tar.gz");
    fs::write(&artifact, b"verified-backup").expect("snapshot artifact");
    let checksum = sha256_file(&artifact).expect("snapshot checksum");
    let snapshot = AdminServerMonitorBackupSnapshot {
        id: id.to_string(),
        status: status.to_string(),
        source: "automatic".to_string(),
        created_at_unix: completed.unix_timestamp(),
        started_at_unix: completed.unix_timestamp(),
        completed_at_unix: completed.unix_timestamp(),
        size_bytes: fs::metadata(&artifact).expect("metadata").len(),
        artifact_name: "mini_rs_erp.accord-backup.tar.gz".to_string(),
        checksum_sha256: checksum,
        verified: status == "ready",
        recovery_ready: status == "ready",
        ..Default::default()
    };
    write_manifest(directory, &snapshot).expect("snapshot manifest");
}

#[test]
fn download_prefers_complete_bundle_and_rechecks_its_bytes() {
    let root = tempfile::tempdir().unwrap();
    let directory = root.path().join("backup-complete");
    write_test_snapshot(
        &directory,
        "backup-complete",
        "ready",
        OffsetDateTime::now_utc(),
    );
    fs::write(directory.join("mini_rs_erp.dump"), b"database-only").unwrap();
    assert!(is_recovery_artifact(
        &preferred_artifact_in(&directory).unwrap()
    ));
    let doctor = BackupDoctor::for_test(root.path(), "missing.sh", "postgres://test");
    assert!(doctor.artifact("backup-complete").is_ok());
    fs::write(
        directory.join("mini_rs_erp.accord-backup.tar.gz"),
        b"tampered-backup",
    )
    .unwrap();
    assert!(matches!(
        doctor.artifact("backup-complete"),
        Err(BackupDoctorError::NotReady)
    ));
    assert!(!doctor.report(OffsetDateTime::now_utc()).healthy);
}

#[test]
fn missing_full_archive_never_falls_back_to_database_only_dump() {
    let root = tempfile::tempdir().unwrap();
    let directory = root.path().join("backup-missing");
    write_test_snapshot(
        &directory,
        "backup-missing",
        "ready",
        OffsetDateTime::now_utc(),
    );
    fs::remove_file(directory.join("mini_rs_erp.accord-backup.tar.gz")).unwrap();
    fs::write(directory.join("mini_rs_erp.dump"), b"database-only").unwrap();
    let report = scan_backup_root(root.path(), OffsetDateTime::now_utc(), 30, None).report;
    assert!(!report.healthy);
    assert_eq!(report.snapshots[0].status, "failed");
}

#[test]
fn command_line_full_backup_is_recognized_from_its_verified_summary() {
    let root = tempfile::tempdir().unwrap();
    let directory = root.path().join("command-line-backup");
    fs::create_dir(&directory).unwrap();
    let artifact = directory.join("mini.accord-backup.tar.gz");
    fs::write(&artifact, b"full-archive").unwrap();
    let checksum = sha256_file(&artifact).unwrap();
    fs::write(
        directory.join("SHA256SUMS"),
        format!("{checksum}  mini.accord-backup.tar.gz\n"),
    )
    .unwrap();
    fs::write(
        directory.join("mini.accord-backup.tar.gz.json"),
        serde_json::to_vec(&serde_json::json!({
            "format": "accord-full-recovery", "recovery_ready": true, "sha256": checksum
        }))
        .unwrap(),
    )
    .unwrap();
    let report = scan_backup_root(root.path(), OffsetDateTime::now_utc(), 30, None).report;
    assert!(report.healthy);
}

#[test]
fn truncated_artifact_is_not_healthy_or_downloadable() {
    let root = tempfile::tempdir().unwrap();
    let directory = root.path().join("backup-truncated");
    write_test_snapshot(
        &directory,
        "backup-truncated",
        "ready",
        OffsetDateTime::now_utc(),
    );
    fs::write(directory.join("mini_rs_erp.accord-backup.tar.gz"), b"x").unwrap();
    let doctor = BackupDoctor::for_test(root.path(), "missing.sh", "postgres://test");
    assert!(!doctor.report(OffsetDateTime::now_utc()).healthy);
    assert!(matches!(
        doctor.artifact("backup-truncated"),
        Err(BackupDoctorError::NotReady)
    ));
}

#[test]
fn full_import_names_and_legacy_dumps_are_unambiguous() {
    assert_eq!(safe_import_name("old.dump").as_deref(), Some("old.dump"));
    assert_eq!(safe_import_name("mini.accord-backup.tar.gz").as_deref(), Some("mini.accord-backup.tar.gz"));
    assert_eq!(safe_import_name("mini.accord-backup (1).tar.gz").as_deref(), Some("import.accord-backup.tar.gz"));
    assert_eq!(safe_import_name("📦.accord-backup.tar.gz").as_deref(), Some("import.accord-backup.tar.gz"));
    assert!(safe_import_name("mini.tar.gz.zip").is_none());
    assert!(safe_import_name("test.sql").is_none());
}

fn write_full_safety_script(path: &Path, corrupt_dump: bool) {
    use sha2::{Digest, Sha256};

    let checksum = format!("{:x}", Sha256::digest(b"full"));
    let dump_checksum = format!("{:x}", Sha256::digest(b"safety"));
    let dump = if corrupt_dump { "damage" } else { "safety" };
    let summary = serde_json::json!({
        "format": "accord-full-recovery", "recovery_ready": true, "sha256": checksum,
    });
    fs::write(
        path,
        format!(r#"
set -eu
dir="$MINI_ERP_BACKUP_DIR/$MINI_ERP_BACKUP_TIMESTAMP"
printf {dump} > "$dir/safety.dump"
printf full > "$dir/safety.accord-backup.tar.gz"
echo "{checksum}  safety.accord-backup.tar.gz" > "$dir/SHA256SUMS"
echo "{dump_checksum}  safety.dump" >> "$dir/SHA256SUMS"
echo '{summary}' > "$dir/safety.accord-backup.tar.gz.json"
"#),
    )
    .unwrap();
}

#[tokio::test]
async fn full_import_requires_supervision_and_trusted_bytes_and_never_runs_dump_restore() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let backup = root.join("safety.sh");
    let restore = root.join("restore.sh");
    write_full_safety_script(&backup, false);
    fs::write(&restore, r#"touch "$MINI_ERP_BACKUP_DIR/incorrect-restore"; exit 1"#).unwrap();
    let mut doctor = BackupDoctor::for_test_with_restore(root, backup, restore, "postgres://test");
    let name = "mini_rs_erp.accord-backup.tar.gz";
    assert!(matches!(doctor.prepare_import("Admin", name), Err(BackupDoctorError::EngineUnavailable)));
    Arc::get_mut(&mut doctor.inner).unwrap().supervised = true;
    let bad = doctor.prepare_import("Admin", name).unwrap();
    fs::write(&bad.path, b"untrusted").unwrap();
    doctor.run_import(bad.job.clone(), bad.path.clone()).await;
    assert!(!bad.path.exists());
    assert!(!root.join(FULL_RESTORE_REQUEST).exists());
    assert_eq!(read_manifest(&root.join(bad.job.id).join(MANIFEST_NAME)).unwrap().status, "failed");

    let known = root.join("backup-local");
    write_test_snapshot(&known, "backup-local", "ready", OffsetDateTime::now_utc());
    let good = doctor.prepare_import("Admin", name).unwrap();
    fs::write(&good.path, b"verified-backup").unwrap();
    doctor.run_import(good.job.clone(), good.path.clone()).await;
    assert_eq!(fs::read_to_string(root.join(FULL_RESTORE_REQUEST)).unwrap(), good.job.id);
    assert_eq!(fs::read(&good.path).unwrap(), b"verified-backup");
    assert!(matches!(doctor.prepare_import("Admin", "x.dump"), Err(BackupDoctorError::AlreadyRunning)));
    let report = doctor.report(OffsetDateTime::now_utc());
    assert!(report.snapshots.iter().any(|job| job.source == "pre_restore" && job.verified));
    assert!(report.snapshots.iter().any(|job| job.id == good.job.id && job.status == "running" && !job.verified));
}

#[test]
fn retention_preserves_unfinished_jobs_and_last_good_copy() {
    let root = tempfile::tempdir().unwrap();
    let now = OffsetDateTime::now_utc();
    let last = root.path().join("backup-last");
    write_test_snapshot(
        &last,
        "backup-last",
        "ready",
        now - time::Duration::days(400),
    );
    write_test_snapshot(&root.path().join("failed"), "failed", "failed", now);
    let broken = root.path().join("broken");
    write_test_snapshot(&broken, "broken", "ready", now);
    let mut invalid = read_manifest(&broken.join(MANIFEST_NAME)).unwrap();
    invalid.checksum_sha256 = "not-a-checksum".into();
    write_manifest(&broken, &invalid).unwrap();
    for status in ["queued", "running", "verifying"] {
        let dir = root.path().join(status);
        write_manifest(
            &dir,
            &AdminServerMonitorBackupSnapshot {
                id: status.into(),
                status: status.into(),
                ..Default::default()
            },
        )
        .unwrap();
        fs::write(dir.join("uploaded.archive.part"), b"pending").unwrap();
    }
    apply_retention(root.path(), now);
    for status in ["queued", "running", "verifying"] {
        assert!(
            root.path()
                .join(status)
                .join("uploaded.archive.part")
                .exists()
        );
    }
    assert!(last.is_dir());
}

#[tokio::test]
async fn produced_full_archive_requires_matching_verified_summary_before_trust() {
    for case in [
        "missing",
        "wrong",
        "correct",
        "missing_archive",
        "corrupt",
        "wrong_sums",
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let dir = root.join("backup-1");
        fs::create_dir_all(&dir).unwrap();
        let script = root.join("backup.sh");
        fs::write(&script, "exit 0").unwrap();
        let doctor = BackupDoctor::for_test(root, script, "postgres://test");
        let name = "mini.accord-backup.tar.gz";
        fs::write(dir.join(name), b"new archive").unwrap();
        let hash = sha256_file(&dir.join(name)).unwrap();
        fs::write(dir.join("SHA256SUMS"), format!("{hash}  {name}\n")).unwrap();
        fs::write(dir.join("backup.meta"), "scope=full_recovery\n").unwrap();
        fs::write(dir.join("mini.dump"), b"db").unwrap();
        if case != "missing" {
            let digest = if case == "wrong" {
                "0".repeat(64)
            } else {
                hash.clone()
            };
            fs::write(
                dir.join(format!("{name}.json")),
                serde_json::to_vec(&serde_json::json!({
                    "format":"accord-full-recovery", "sha256":digest, "recovery_ready":true
                }))
                .unwrap(),
            )
            .unwrap();
        }
        match case {
            "missing_archive" => fs::remove_file(dir.join(name)).unwrap(),
            "corrupt" => fs::write(dir.join(name), b"bad archive").unwrap(),
            "wrong_sums" => fs::write(dir.join("SHA256SUMS"), "invalid").unwrap(),
            _ => {}
        }
        doctor
            .run_backup(AdminServerMonitorBackupSnapshot {
                id: "backup-1".into(),
                source: "manual".into(),
                ..Default::default()
            })
            .await;
        let row = read_manifest(&dir.join(MANIFEST_NAME)).unwrap();
        let expected = case == "correct";
        assert_eq!(row.verified, expected, "{case}");
        assert_eq!(row.recovery_ready, expected, "{case}");
        assert_eq!(
            root.join(".full-recovery-trust").join(hash).is_file(),
            expected,
            "{case}"
        );
        assert_eq!(doctor.artifact("backup-1").is_ok(), expected, "{case}");
    }
}

#[test]
fn scan_skips_private_staging_tree_and_rejects_unverified_or_missing_artifacts() {
    let root = tempfile::tempdir().unwrap();
    let now = OffsetDateTime::now_utc();
    let dir = root.path().join("backup-1");
    write_test_snapshot(&dir, "backup-1", "ready", now);
    let staging = dir.join(".recovery-test/source");
    write_test_snapshot(&staging, "staged", "ready", now);
    let mut row = read_manifest(&dir.join(MANIFEST_NAME)).unwrap();
    row.verified = false;
    write_manifest(&dir, &row).unwrap();
    let report = scan_backup_root(root.path(), now, 30, None).report;
    assert_eq!(report.file_count, 1);
    assert_eq!(report.snapshots.len(), 1);
    assert!(!report.healthy);
    assert!(!report.snapshots[0].recovery_ready);
    fs::remove_file(dir.join(&row.artifact_name)).unwrap();
    let report = scan_backup_root(root.path(), now, 30, None).report;
    assert!(!report.snapshots[0].recovery_ready);
}

#[tokio::test]
async fn interrupted_upload_cleanup_preserves_only_supervisor_handoff() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let doctor = BackupDoctor::for_test(root, "missing.sh", "postgres://test").with_supervisor();
    for id in ["import-1", "import-2"] {
        let dir = root.join(id);
        write_manifest(
            &dir,
            &AdminServerMonitorBackupSnapshot {
                id: id.into(),
                source: "imported".into(),
                status: "running".into(),
                ..Default::default()
            },
        )
        .unwrap();
        fs::write(dir.join("uploaded.archive.part"), b"incomplete").unwrap();
    }
    fs::write(root.join(FULL_RESTORE_REQUEST), "import-2").unwrap();
    doctor.reconcile_interrupted_jobs();
    assert!(!root.join("import-1/uploaded.archive.part").exists());
    assert!(root.join("import-2/uploaded.archive.part").exists());
    assert_eq!(
        doctor
            .report(OffsetDateTime::now_utc())
            .active_job
            .unwrap()
            .id,
        "import-2"
    );
}

#[tokio::test]
async fn unsupervised_restart_does_not_leave_failed_handoff_blocking_all_backups() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let id = "import-123-12345678";
    write_manifest(
        &root.join(id),
        &AdminServerMonitorBackupSnapshot {
            id: id.into(),
            source: "imported".into(),
            status: "running".into(),
            ..Default::default()
        },
    )
    .unwrap();
    fs::write(root.join(FULL_RESTORE_REQUEST), id).unwrap();
    let script = root.join("test.sh");
    fs::write(&script, "exit 1").unwrap();
    let doctor = BackupDoctor::for_test_with_restore(root, &script, &script, "postgres://test");
    assert_eq!(
        read_manifest(&root.join(id).join(MANIFEST_NAME))
            .unwrap()
            .status,
        "failed"
    );
    assert!(!root.join(FULL_RESTORE_REQUEST).exists());
    assert!(doctor.prepare_import("Admin", "new.dump").is_ok());
}

#[tokio::test]
async fn corrupt_rollback_dump_stops_database_import_before_restore() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let backup = root.join("safety.sh");
    let restore = root.join("restore.sh");
    write_full_safety_script(&backup, true);
    fs::write(&restore, r#"touch "$(dirname "$0")/restore-started""#).unwrap();
    let doctor = BackupDoctor::for_test_with_restore(root, backup, restore, "postgres://test");
    let upload = doctor.prepare_import("Admin", "old.dump").unwrap();
    fs::write(&upload.path, b"restore").unwrap();
    doctor
        .run_import(upload.job.clone(), upload.path.clone())
        .await;
    assert!(!root.join("restore-started").exists());
    assert!(!upload.path.exists());
    let result = read_manifest(&root.join(upload.job.id).join(MANIFEST_NAME)).unwrap();
    assert_eq!(result.status, "failed");
    assert!(!result.verified);
}
