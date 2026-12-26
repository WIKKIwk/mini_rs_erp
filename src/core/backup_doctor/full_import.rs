use super::*;
use std::path::Path;

impl BackupDoctor {
    // Never trust a digest supplied by the phone or the archive itself. Keep
    // local origin receipts beyond retention of the corresponding large files.
    pub(super) fn record_full_origin(&self, job: &AdminServerMonitorBackupSnapshot) {
        if !job.verified || !job.recovery_ready || job.source == "imported" {
            return;
        }
        let dir = self.inner.config.backup_root.join(".full-recovery-trust");
        if let Err(error) = fs::create_dir_all(&dir)
            .and_then(|_| fs::write(dir.join(&job.checksum_sha256), job.id.as_bytes()))
        {
            tracing::warn!(%error, "failed to persist local backup origin");
        }
    }

    pub(super) async fn queue_full_import(
        &self,
        job: &mut AdminServerMonitorBackupSnapshot,
        staged: &Path,
    ) -> Result<(), String> {
        let root = self.inner.config.backup_root.clone();
        let path = staged.to_owned();
        let digest = tokio::task::spawn_blocking(move || sha256_file(&path))
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?;
        if !root.join(".full-recovery-trust").join(&digest).is_file() {
            // Also recognize backups created before origin receipts were added.
            let report = self.report(OffsetDateTime::now_utc());
            let original = report
                .snapshots
                .iter()
                .find(|s| {
                    s.verified
                        && s.recovery_ready
                        && s.source != "imported"
                        && s.status == "ready"
                        && s.checksum_sha256 == digest
                })
                .ok_or("Arxiv buzilgan yoki bu serverda yaratilmagan")?;
            self.record_full_origin(original);
            if !root.join(".full-recovery-trust").join(&digest).is_file() {
                return Err("Arxiv kelib chiqishi tasdiqlanmadi".into());
            }
        }
        let safety = self.create_pre_restore_backup(job).await?;
        if !safety.job.recovery_ready {
            return Err("To‘liq xavfsizlik nusxasi olinmadi".into());
        }
        job.checksum_sha256 = digest;
        job.size_bytes = fs::metadata(staged).map_err(|e| e.to_string())?.len();
        self.persist_standalone_job(job)?;
        let tmp = root.join(&job.id).join("handoff.part");
        fs::write(&tmp, &job.id).map_err(|e| e.to_string())?;
        fs::rename(tmp, root.join(FULL_RESTORE_REQUEST)).map_err(|e| e.to_string())
    }
}

pub(super) struct PartialArchive {
    upload: BackupImportUpload,
    owner: String,
    total: u64,
    received: u64,
    touched: tokio::time::Instant,
}

impl BackupDoctor {
    #[cfg(test)]
    pub(crate) fn with_supervisor(mut self) -> Self {
        Arc::get_mut(&mut self.inner).unwrap().supervised = true;
        self
    }

    pub(crate) async fn archive_chunk(
        &self,
        owner: &str,
        requested_by: &str,
        id: Option<&str>,
        offset: u64,
        total: u64,
        bytes: &[u8],
    ) -> Result<AdminServerMonitorBackupSnapshot, BackupDoctorError> {
        use tokio::io::AsyncWriteExt;
        let end = offset
            .checked_add(bytes.len() as u64)
            .filter(|end| *end <= total && !bytes.is_empty())
            .ok_or(BackupDoctorError::InvalidImport)?;
        let mut pending = self.inner.partial_archive.lock().await;
        if offset == 0 && id.is_none() {
            let upload = self.prepare_import(requested_by, "import.accord-backup.tar.gz")?;
            let job_id = upload.job.id.clone();
            *pending = Some(PartialArchive {
                upload,
                owner: owner.to_string(),
                total,
                received: 0,
                touched: tokio::time::Instant::now(),
            });
            let doctor = self.clone();
            tokio::spawn(async move { doctor.expire_archive(job_id).await });
        }
        let state = pending.as_mut().ok_or(BackupDoctorError::InvalidImport)?;
        if state.owner != owner
            || state.total != total
            || state.received != offset
            || (offset != 0 && id != Some(state.upload.job.id.as_str()))
            || (offset == 0 && id.is_some())
        {
            return Err(BackupDoctorError::InvalidImport);
        }
        let write = async {
            let mut options = tokio::fs::OpenOptions::new();
            options.append(true).create_new(offset == 0);
            #[cfg(unix)]
            options.mode(0o600);
            let mut file = options.open(&state.upload.path).await?;
            if file.metadata().await?.len() != offset {
                return Err(std::io::Error::other("unexpected backup file length"));
            }
            file.write_all(bytes).await?;
            file.flush().await?;
            if end == total {
                file.sync_all().await?;
            }
            Ok::<_, std::io::Error>(())
        }
        .await;
        if write.is_err() {
            let failed = pending.take().unwrap();
            self.abort_import(&failed.upload.job.id, "Arxiv diskka yozilmadi");
            return Err(BackupDoctorError::Storage);
        }
        state.received = end;
        state.touched = tokio::time::Instant::now();
        if end == total {
            let upload = pending.take().unwrap().upload;
            let id = upload.job.id.clone();
            return self.complete_import(upload).inspect_err(|_| {
                self.abort_import(&id, "Arxiv importi boshlanmadi");
            });
        }
        Ok(state.upload.job.clone())
    }

    async fn expire_archive(&self, id: String) {
        let idle = StdDuration::from_secs(180);
        let mut deadline = tokio::time::Instant::now() + idle;
        loop {
            tokio::time::sleep_until(deadline).await;
            let mut pending = self.inner.partial_archive.lock().await;
            let Some(state) = pending.as_ref().filter(|p| p.upload.job.id == id) else {
                return;
            };
            deadline = state.touched + idle;
            if tokio::time::Instant::now() >= deadline {
                pending.take();
                self.abort_import(&id, "Arxiv yuborish uzildi");
                return;
            }
        }
    }
}
