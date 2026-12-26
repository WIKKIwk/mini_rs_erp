#!/usr/bin/env python3
"""Single-node ERP launcher. Only this parent owns the recovery connection."""
import fcntl
import http.client
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import time
from urllib.parse import urlsplit, urlunsplit

import recovery_bundle as bundle
from recovery_state import environment, private_json

REQUEST = ".full-restore-request"
JOB = re.compile(r"import-[0-9]+-[0-9a-f]{8}")


def publish(path, value):
    tmp = path.with_suffix(".pending")
    tmp.unlink(missing_ok=True)
    private_json(tmp, value)
    tmp.replace(path)
    fd = os.open(path.parent, os.O_RDONLY)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def ready(process, addr, timeout=120):
    host, port = addr.rsplit(":", 1)
    host = host.strip("[]")
    if host in ("", "0.0.0.0", "::"):
        host = "127.0.0.1" if host != "::" else "::1"
    deadline = time.monotonic() + timeout
    while process.poll() is None and time.monotonic() < deadline:
        connection = http.client.HTTPConnection(host, int(port), timeout=2)
        try:
            connection.request("GET", "/readyz")
            response = connection.getresponse()
            if response.status == 200 and json.load(response).get("ok") is True:
                return
        except (OSError, ValueError, http.client.HTTPException):
            pass
        finally:
            connection.close()
        time.sleep(1)
    raise RuntimeError("ERP readiness check failed")


def stop(process):
    if process and process.poll() is None:
        process.terminate()
        try:
            process.wait(timeout=20)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()


class Supervisor:
    def __init__(self, binary, root, admin, env):
        self.binary = binary.resolve()
        self.cwd = Path.cwd()
        self.root = root.resolve()
        self.admin = admin
        self.env = env
        self.addr = env.get("MOBILE_API_ADDR", ":8081")
        self.root.mkdir(mode=0o700, parents=True, exist_ok=True)
        self.storage = self.root.with_name("." + self.root.name + "-installations")
        self.storage.mkdir(mode=0o700, exist_ok=True)
        self.current = self.storage / "current.json"
        self.request = self.root / REQUEST
        self.process = None

    def installed(self):
        if not self.current.exists():
            return None
        name = json.loads(self.current.read_text())["id"]
        if not JOB.fullmatch(name):
            raise RuntimeError("Invalid installation pointer")
        return name

    def start(self, name):
        env = dict(self.env)
        cwd, binary = self.cwd, self.binary
        if name:
            cwd = self.storage / name
            binary = cwd / "bin/mini_rs_erp"
            saved = json.loads((cwd / "recovery-environment.json").read_text())
            # No stale application credentials or state paths from the old process.
            import recovery_state
            env = {k: v for k, v in env.items()
                   if not k.startswith(recovery_state.PREFIXES) and k not in recovery_state.EXTRA_ENV}
            env.update(saved)
            for key, value in self.env.items():
                if key.startswith(("MINI_ERP_DOCTOR_DOMAIN_", "MINI_ERP_BACKUP_")):
                    env[key] = value
            env["MINI_ERP_BACKUP_RUNTIME_ROOT"] = str(cwd)
            env["MINI_ERP_BACKUP_STATE_HELPER"] = str(cwd / "bin/mini_rs_backup_state")
        env.update(MINI_ERP_BACKUP_DIR=str(self.root), MINI_ERP_RESTORE_SUPERVISED="1",
                   MOBILE_API_ADDR=self.addr)
        self.process = subprocess.Popen([str(binary)], cwd=cwd, env=env)

    def prepare(self, job, archive):
        digest = bundle.checksum(archive)
        if (digest != job["checksum_sha256"] or archive.stat().st_size != job["size_bytes"]
                or not (self.root / ".full-recovery-trust" / digest).is_file()):
            raise RuntimeError("Untrusted archive")
        manifest = bundle.verify(archive)
        source = manifest["source"]
        if (source["platform"] != sys.platform or source["machine"] != os.uname().machine
                or not manifest["files"].get("bin/mini_rs_erp", {}).get("executable")):
            raise RuntimeError("Incompatible server executable")
        # No DROP, replacement, or mutations against the live database. Keep
        # the old installation and database available even after successful cutover.
        name = "accord_" + job["id"].replace("-", "_")
        parts = urlsplit(self.admin)
        target = urlunsplit(parts._replace(path="/" + name))
        bundle.psql(self.admin, f'CREATE DATABASE "{name}" TEMPLATE template0;', self.env)
        install = self.storage / job["id"]
        recovery_env = {**self.env, "MINI_ERP_RESTORE_DATABASE_URL": target}
        recovery_env.pop("MINI_ERP_RECOVERY_RUNTIME_DATABASE_URL", None)
        bundle.restore(archive, install, recovery_env, supervised_manifest=manifest)

    def handle(self, interrupted=False):
        # A damaged handoff or a status write failure must not take down a
        # healthy ERP. Leave the marker for retry on transient storage errors.
        try:
            self._handle(interrupted)
        except OSError as exc:
            print("Full restore handoff failed:", type(exc).__name__, file=sys.stderr, flush=True)

    def _handle(self, interrupted):
        try:
            name = self.request.read_text(encoding="ascii") if not self.request.is_symlink() else ""
        except UnicodeDecodeError:
            name = ""
        if not JOB.fullmatch(name):
            self.request.unlink(missing_ok=True)
            return
        directory = self.root / name
        if not directory.is_dir() or directory.is_symlink():
            self.request.unlink(missing_ok=True)
            return
        path = directory / "backup-doctor.json"
        archive = directory / "uploaded.archive.part"
        try:
            if path.is_symlink():
                raise ValueError("Invalid restore manifest")
            job = json.loads(path.read_text())
            filename = job["artifact_name"]
            if (job["id"] != name or job["source"] != "imported"
                    or job["status"] not in ("running", "ready", "failed")
                    or not re.fullmatch(r"[A-Za-z0-9_.-]+\.accord-backup\.tar\.gz", filename)):
                raise ValueError("Invalid restore job")
        except (ValueError, TypeError, KeyError, FileNotFoundError):
            archive.unlink(missing_ok=True)
            publish(path, dict(id=name, source="imported", status="failed", requested_by="",
                               created_at_unix=0, started_at_unix=0, completed_at_unix=int(time.time()),
                               artifact_name="", size_bytes=0, checksum_sha256="", verified=False,
                               recovery_ready=False, error="Tiklash so‘rovi yaroqsiz."))
            self.request.unlink(missing_ok=True)
            return
        if job["status"] in ("ready", "failed"):
            self.request.unlink(missing_ok=True)
            return
        previous = self.installed()
        error = "To‘liq tiklash uzildi. Avvalgi tizim saqlandi."
        switched = previous == name
        if not interrupted and not switched:
            cutover_started = False
            try:
                error = "Arxiv, server mosligi, media yoki yangi bazani tekshirish muvaffaqiyatsiz tugadi."
                if archive.is_symlink() or not archive.is_file():
                    raise RuntimeError("Missing restore upload")
                self.prepare(job, archive)
                archive.rename(directory / filename)
                error = "Tiklangan ERP ishga tushmadi. Avvalgi tizimga qaytildi."
                cutover_started = True
                stop(self.process)
                self.start(name)
                ready(self.process, self.addr)
                publish(self.current, {"id": name})
                switched = True
            except Exception as exc:
                print("Full restore failed:", name, type(exc).__name__, file=sys.stderr, flush=True)
                # The pointer may already be committed if only directory fsync failed.
                switched = self.installed() == name
                if cutover_started and not switched:
                    stop(self.process)
                    self.start(previous)
                    ready(self.process, self.addr)
        if not switched:
            archive.unlink(missing_ok=True)
        job.update(status="ready" if switched else "failed", verified=switched,
                   recovery_ready=switched, completed_at_unix=int(time.time()),
                   error="" if switched else error)
        publish(path, job)
        self.request.unlink(missing_ok=True)

    def run(self):
        with (self.storage / "supervisor.lock").open("a") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            try:
                self.start(self.installed())
                if self.request.exists():
                    ready(self.process, self.addr)
                    self.handle(interrupted=True)
                while self.process.poll() is None:
                    if self.request.exists():
                        self.handle()
                    time.sleep(0.5)
                return self.process.returncode
            finally:
                stop(self.process)


def main():
    os.umask(0o077)
    def terminate(*_):
        raise SystemExit(0)
    signal.signal(signal.SIGTERM, terminate)
    binary = Path(sys.argv[1]).resolve()
    credential = Path(os.environ.pop("ACCORD_RECOVERY_ADMIN_FILE"))
    if not credential.is_file() or credential.stat().st_mode & 0o077:
        raise RuntimeError("Recovery connection file must be private")
    admin = credential.read_text().strip()
    bundle.connection_env(admin, {})
    helper = binary.with_name("mini_rs_backup_state")
    env = dict(os.environ)
    env.update(environment(Path.cwd(), env, helper if helper.is_file() else None))
    default = Path("backups/mini_rs_erp_db")
    if not default.is_dir() and (Path("..") / default).is_dir():
        default = Path("..") / default
    root = Path(env.get("MINI_ERP_BACKUP_DIR") or default)
    return Supervisor(binary, root, admin, env).run()


if __name__ == "__main__":
    sys.exit(main())
