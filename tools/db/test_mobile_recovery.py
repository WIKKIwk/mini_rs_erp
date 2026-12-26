"""Exercise rollback in isolation and opt in to a real loopback ERP cutover."""
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import Mock, patch

import mobile_recovery as mobile
import recovery_bundle as bundle
import test_recovery_bundle as fixtures


class SwitchTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name) / "backups"
        self.launcher = mobile.Supervisor(Path("unused"), root, "unused", {})
        self.launcher.process = Mock()
        self.launcher.process.poll.return_value = None
        self.job_id = "import-123-12345678"
        self.launcher.request.write_text(self.job_id)
        directory = root / self.job_id
        directory.mkdir()
        self.archive = directory / "uploaded.archive.part"
        self.archive.write_bytes(b"archive")
        self.job = directory / "backup-doctor.json"
        self.job.write_text(json.dumps(dict(id=self.job_id, source="imported", status="running",
                                            artifact_name="test.accord-backup.tar.gz",
                                            checksum_sha256=bundle.checksum(self.archive), size_bytes=7)))

    def test_missing_upload_does_not_interrupt_healthy_process(self):
        self.archive.unlink()
        with patch.object(mobile, "stop") as stop, patch.object(self.launcher, "start") as start, \
                patch.object(mobile, "ready"):
            self.launcher.handle()
            stop.assert_not_called()
            start.assert_not_called()
        self.assertEqual(json.loads(self.job.read_text())["status"], "failed")
        self.assertFalse(self.launcher.request.exists())

    def test_invalid_request_or_damaged_job_never_stops_erp(self):
        with patch.object(mobile, "stop") as stop, patch.object(self.launcher, "prepare") as prepare:
            self.launcher.request.write_text("../outside")
            self.launcher.handle()
            self.assertFalse(self.launcher.request.exists())
            self.assertTrue(self.archive.is_file())
            self.launcher.request.write_text(self.job_id)
            self.job.write_text("{")
            self.launcher.handle()
            self.assertFalse(self.launcher.request.exists())
            self.assertFalse(self.archive.exists())
            self.assertEqual(json.loads(self.job.read_text())["status"], "failed")
            stop.assert_not_called()
            prepare.assert_not_called()

    def test_installed_pending_job_only_finishes_status_after_publish_failure(self):
        real_publish = mobile.publish
        def fail_status(path, value):
            if path == self.job.resolve():
                raise OSError("fixture failure after cutover")
            real_publish(path, value)
        with patch.object(self.launcher, "prepare") as prepare, patch.object(self.launcher, "start") as start, \
                patch.object(mobile, "stop"), patch.object(mobile, "ready"):
            with patch.object(mobile, "publish", side_effect=fail_status):
                self.launcher.handle()
            self.assertTrue(self.launcher.request.exists())
            self.assertEqual(self.launcher.installed(), self.job_id)
            self.launcher.handle()
            self.assertFalse(self.launcher.request.exists())
            self.assertEqual(prepare.call_count, 1)
            self.assertEqual(start.call_count, 1)
            self.assertTrue(json.loads(self.job.read_text())["verified"])

    def test_unknown_origin_unchanged(self):
        with patch.object(mobile, "stop") as stop, patch.object(bundle, "psql") as psql:
            self.launcher.handle()
            stop.assert_not_called()
            psql.assert_not_called()
        self.assertEqual(json.loads(self.job.read_text())["status"], "failed")
        self.assertFalse(self.launcher.request.exists())

    def test_failed_start_returns_to_previous_installation(self):
        with patch.object(self.launcher, "prepare"), patch.object(self.launcher, "start") as start, \
                patch.object(mobile, "stop"), patch.object(mobile, "ready", side_effect=[RuntimeError(), None]):
            self.launcher.handle()
        self.assertEqual([c.args for c in start.call_args_list], [(self.job_id,), (None,)])
        self.assertIsNone(self.launcher.installed())
        self.assertFalse(json.loads(self.job.read_text())["verified"])

    def test_success_is_persistent_and_interrupted_job_is_not_replayed(self):
        with patch.object(self.launcher, "prepare") as prepare, patch.object(self.launcher, "start"), \
                patch.object(mobile, "stop"), patch.object(mobile, "ready"):
            self.launcher.handle()
            self.assertEqual(self.launcher.installed(), self.job_id)
            self.assertTrue(json.loads(self.job.read_text())["verified"])
            self.launcher.request.write_text(self.job_id)
            self.launcher.handle(interrupted=True)
            self.assertEqual(prepare.call_count, 1)
        self.assertFalse(self.launcher.request.exists())


class RecoveryTests(unittest.TestCase):
    def test_mobile_archive_restores_db_runtime_keys_and_binary_without_replacing_source(self):
        fixture = fixtures.PostgresRecoveryTests()
        self.addCleanup(fixture.doCleanups)
        fixture.setUp()
        binary = fixture.base / "mini_rs_erp"
        binary.write_bytes(b"fixture application")
        binary.chmod(0o700)
        # The privileged restore must use the installed script, never the upload.
        (fixture.root / "tools/db/restore_postgres.sh").write_text("exit 1\n")
        fixture.create({**fixture.env, "MINI_ERP_BACKUP_EXECUTABLE": str(binary)})
        root = fixture.base / "backups"
        launcher = mobile.Supervisor(binary, root, fixture.admin, fixture.pg_env)
        digest = bundle.checksum(fixture.output)
        trust = root / ".full-recovery-trust"
        trust.mkdir()
        (trust / digest).write_text("backup-local")
        name = "import-123-12345678"
        job = dict(id=name, checksum_sha256=digest, size_bytes=fixture.output.stat().st_size)
        archive = root / "uploaded.archive.part"
        fixture.output.rename(archive)
        bundle.psql(fixture.source, "UPDATE mini_work_sessions SET state='{}';", fixture.pg_env)
        launcher.prepare(job, archive)
        install = launcher.storage / name
        env = json.loads((install / "recovery-environment.json").read_text())
        restored = env["MINI_ERP_DATABASE_URL"]
        self.assertNotEqual(restored, fixture.source)
        sql = "SELECT state->>'order' FROM mini_work_sessions;"
        self.assertEqual(bundle.psql(restored, sql, fixture.pg_env), "order-830")
        self.assertEqual(bundle.psql(fixture.source, sql, fixture.pg_env), "")
        self.assertEqual(env["MINI_ERP_ACCESS_CODE_KEY"], fixture.key)
        self.assertEqual((install / "data/mobile_telegram.key").read_text(), "separate-telegram-key")
        self.assertEqual((install / "bin/mini_rs_erp").read_bytes(), binary.read_bytes())
        self.assertTrue(os.access(install / "bin/mini_rs_erp", os.X_OK))


@unittest.skipUnless(os.getenv("ACCORD_TEST_RECOVERY_SCHEMA"), "requires compiled test and ERP binaries")
class LiveSwitchTests(unittest.TestCase):
    def test_admin_download_upload_restart_and_reopen(self):
        import http.client
        import shutil
        import socket
        import subprocess
        import sys
        import tarfile
        import time
        from test_recovery_remote import RemoteTests

        fixture = fixtures.PostgresRecoveryTests()
        self.addCleanup(fixture.doCleanups)
        fixture.setUp()
        binary = bundle.ROOT / "target/debug/mini_rs_erp"
        runtime = fixture.root
        root = fixture.base / "backups"
        # Reuse the current-schema test's real migrations and fixture identity.
        env = {key: fixture.pg_env[key] for key in ("PATH", "HOME", "TMPDIR", "LANG") if key in fixture.pg_env}
        env.update(PYTHONDONTWRITEBYTECODE="1", MINI_ERP_AUTO_BACKUP_ENABLED="0",
                   MINI_ERP_DATABASE_URL=fixture.source, MINI_ERP_BACKUP_DIR=str(root))
        subprocess.run([os.environ["ACCORD_TEST_RECOVERY_SCHEMA"], "--ignored", "--exact",
                        "current_schema_survives_full_recovery", "--nocapture"],
                       cwd=bundle.ROOT, env={**env, "MINI_ERP_RECOVERY_TEST_SOURCE": fixture.source,
                       "MINI_ERP_RECOVERY_TEST_TARGET": fixture.target,
                       "MINI_ERP_RECOVERY_TEST_RUNTIME": str(runtime),
                       "MINI_ERP_RECOVERY_TEST_PG_DUMP": bundle.pg_tool("pg_dump")}, check=True)
        bundle.psql(fixture.source, """
            INSERT INTO mini_auth_accounts(principal_ref,credential_hash)
            SELECT 'admin',credential_hash FROM mini_auth_accounts WHERE principal_ref='recovery-fixture-worker';
            INSERT INTO mini_auth_builtin_identities VALUES('admin','+998901234567','Fixture');
            INSERT INTO mini_auth_cutovers(name) VALUES('legacy_access_codes_v1');
            CREATE TABLE recovery_sentinel(value text);
            INSERT INTO recovery_sentinel VALUES('snapshot');
        """, env)
        for path in (runtime / "data").iterdir():
            if path.name != "access-code.key":
                path.unlink()
        media = runtime / "data/fixture.bin"
        media.write_bytes(b"snapshot")
        for path in (bundle.ROOT / "tools/db").iterdir():
            if path.suffix in (".sh", ".py"):
                shutil.copy2(path, runtime / "tools/db" / path.name)
        with socket.socket() as sock:
            sock.bind(("127.0.0.1", 0))
            port = sock.getsockname()[1]
        addr = f"127.0.0.1:{port}"
        credential = fixture.base / "test-connection"
        credential.write_text(fixture.admin)
        credential.chmod(0o600)
        remote = RemoteTests()
        self.addCleanup(remote.doCleanups)
        remote.setUp()
        env.update(remote.env, ACCORD_RECOVERY_ADMIN_FILE=str(credential), MOBILE_API_ADDR=addr)
        log = fixture.base / "erp.log"
        def launch():
            with log.open("ab") as out:
                process = subprocess.Popen([sys.executable, "-B", str(bundle.ROOT / "tools/db/mobile_recovery.py"),
                                            str(binary)], cwd=runtime, env=env, stdout=out, stderr=out)
            self.addCleanup(mobile.stop, process)
            try:
                mobile.ready(process, addr)
            except Exception:
                print(log.read_text()[-1400:])
                raise
            return process

        path = "/v1/mobile/admin/system/backups"
        def call(method, route, expected, body=b"", **headers):
            conn = http.client.HTTPConnection("127.0.0.1", port, timeout=120)
            try:
                conn.request(method, route, body=body, headers=headers)
                response = conn.getresponse()
                data = response.read()
                self.assertEqual(response.status, expected, data[:150] if len(data) < 500 else "bad status")
                return data
            finally:
                conn.close()

        def login():
            data = call("POST", "/v1/mobile/auth/login", 200,
                        b'{"phone":"+998901234567","code":"401234567890"}', **{"Content-Type": "application/json"})
            return {"Authorization": "Bearer " + json.loads(data)["token"]}

        def wait_job(job):
            end = time.monotonic() + 480
            status = root / job / "backup-doctor.json"
            while time.monotonic() < end:
                row = json.loads(status.read_text())
                if row["status"] in ("failed", "ready"):
                    if row["status"] == "failed":
                        print(log.read_text()[-1400:])
                    self.assertEqual(row["status"], "ready", row.get("error", "")[:250])
                    return row
                time.sleep(0.5)
            self.fail("backup did not complete")

        process = launch()
        auth = login()
        # Warm the cache, then exercise the archive produced entirely from hits.
        wait_job(json.loads(call("POST", path, 202, **auth))["id"])
        self.assertCountEqual(remote.gets, remote.objects)
        remote.gets.clear()
        job = json.loads(call("POST", path, 202, **auth))["id"]
        snapshot = wait_job(job)
        data = call("GET", f"{path}/{job}/download", 200,
                    **auth, **{"X-Backup-Sha256": snapshot["checksum_sha256"]})
        self.assertEqual(len(data), snapshot["size_bytes"])
        self.assertEqual(remote.gets, [])
        shutil.rmtree(fixture.base / ".backups-r2-cache")
        # Only the recovered ERP should accept the original phone on both boots.
        bundle.psql(fixture.source, """
            UPDATE recovery_sentinel SET value='newer';
            UPDATE mini_auth_builtin_identities SET phone='+998901234568' WHERE principal_ref='admin';
        """, env)
        media.write_bytes(b"newer")
        missing = "chat_media/a video+1"
        original = remote.objects.pop(missing)
        remote.objects["chat_media/new"] = b"newer"
        headers = {**auth, "X-Backup-Filename": "import.accord-backup.tar.gz",
                   "Content-Type": "application/octet-stream", "X-Backup-Total": str(len(data))}
        for start in range(0, len(data), 8 << 20):
            part = data[start:start + (8 << 20)]
            final = start + len(part) == len(data)
            headers["X-Backup-Offset"] = str(start)
            result = json.loads(call("POST", path + "/import", 202 if final else 200, part, **headers))
            if not final:
                headers["X-Backup-Upload-Id"] = result["upload_id"]
        restored = wait_job(result["id"])
        self.assertTrue(restored["recovery_ready"])
        active = root.parent / ".backups-installations" / result["id"]
        saved = json.loads((active / "recovery-environment.json").read_text())
        self.assertEqual(bundle.checksum(binary), bundle.checksum(active / "bin/mini_rs_erp"))
        self.assertEqual((active / "data/access-code.key").read_text(), fixture.key)
        self.assertEqual((active / "data/fixture.bin").read_bytes(), b"snapshot")
        self.assertEqual(media.read_bytes(), b"newer")
        self.assertEqual(remote.puts, [missing])
        self.assertEqual(remote.objects[missing], original)
        self.assertEqual(remote.objects["chat_media/new"], b"newer")
        query = "SELECT value FROM recovery_sentinel;"
        self.assertEqual(bundle.psql(saved["MINI_ERP_DATABASE_URL"], query, env), "snapshot")
        self.assertEqual(bundle.psql(fixture.source, query, env), "newer")
        login()
        mobile.stop(process)
        launch()
        auth = login()
        # A restored installation must also be able to produce the next complete backup.
        followup = wait_job(json.loads(call("POST", path, 202, **auth))["id"])
        self.assertTrue(followup["recovery_ready"])
        followup_archive = root / followup["id"] / followup["artifact_name"]
        self.assertEqual(bundle.checksum(followup_archive), followup["checksum_sha256"])
        manifest = bundle.verify(followup_archive)
        with tarfile.open(followup_archive, "r:gz") as contents:
            with contents.extractfile(manifest["database_dump"]) as dump:
                sentinel = subprocess.run([bundle.pg_tool("pg_restore"), "--data-only", "--file=-",
                                           "--table=recovery_sentinel"], input=dump.read(),
                                          check=True, capture_output=True)
                self.assertIn(b"\nsnapshot\n", sentinel.stdout)
        files = manifest["files"]
        self.assertEqual(files["state/data/fixture.bin"]["sha256"], bundle.checksum(active / "data/fixture.bin"))
        self.assertEqual(files["bin/mini_rs_erp"]["sha256"], bundle.checksum(binary))
        self.assertEqual({item["key"] for item in manifest["remote"][0]["objects"]}, set(remote.objects))
