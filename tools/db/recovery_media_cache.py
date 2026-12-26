"""Disposable R2 payloads outside both the backup catalog and recovery archive."""
from __future__ import annotations

import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import tempfile


def _digest(value):
    return hashlib.sha256(json.dumps(value, separators=(",", ":")).encode()).hexdigest()


class MediaCache:
    def __init__(self, backup_root):
        self.directory = None
        self.entries = {}
        self.identities = {}
        if not backup_root:
            return
        try:
            root = Path(backup_root).resolve()
            if not root.name:
                return
            directory = root.with_name("." + root.name + "-r2-cache")
            directory.mkdir(mode=0o700, exist_ok=True)
            info = directory.lstat()
            if (directory.is_symlink() or not directory.is_dir() or
                    info.st_uid != os.getuid() or info.st_mode & 0o077):
                return
            self.directory = directory
            index = json.loads((directory / "index.json").read_bytes())
            entries = index["entries"]
            if isinstance(entries, dict) and _digest(entries) == index["sha256"]:
                self.entries = entries
        except (OSError, ValueError, KeyError, TypeError, RecursionError):
            # Missing, unavailable or damaged cache. Always use the live listing.
            pass

    def register(self, client, payload, key, etag, size, modified):
        if payload in self.identities:
            raise RuntimeError("Duplicate R2 object in listing")
        identity = None
        if self.directory and modified:
            identity = _digest([client.endpoint, client.bucket, client.access, payload,
                                key, etag, size, modified])
        self.identities[payload] = identity
        return identity

    def copy(self, identity, target, size):
        entry = self.entries.get(identity)
        if not isinstance(entry, list) or len(entry) != 2:
            return None
        expected, content_type = entry
        source = self.directory / (identity + ".blob")
        try:
            if source.is_symlink() or not source.is_file() or source.stat().st_size != size:
                return None
            digest = hashlib.sha256()
            with source.open("rb") as stream, target.open("xb") as out:
                for block in iter(lambda: stream.read(1024 * 1024), b""):
                    out.write(block)
                    digest.update(block)
            if digest.hexdigest() == expected and target.stat().st_size == size:
                return content_type
        except OSError:
            pass
        target.unlink(missing_ok=True)
        return None

    def publish(self, stage, inventory, files, archive_size):
        """Recycle verified staging files. A failed refresh cannot invalidate a backup."""
        if not self.directory:
            return
        directory = self.directory
        entries = {}
        try:
            # Leave room for a second staging tree and archive on the next run.
            reserve = archive_size + sum(item["size"] for item in files.values()) + (1 << 30)
            if shutil.disk_usage(directory).free >= reserve:
                for group in inventory:
                    for item in group["objects"]:
                        payload = item["payload"]
                        identity = self.identities.get(payload)
                        if identity:
                            (stage / payload).replace(directory / (identity + ".blob"))
                            entries[identity] = [files[payload]["sha256"], item["content_type"]]
            with tempfile.TemporaryDirectory(dir=directory) as tmp:
                index = Path(tmp) / "index.json"
                index.write_text(json.dumps({"entries": entries, "sha256": _digest(entries)}))
                index.replace(directory / "index.json")
            for path in directory.glob("*.blob"):
                if re.fullmatch("[0-9a-f]{64}", path.stem) and path.stem not in entries:
                    path.unlink(missing_ok=True)
        except OSError:
            # Concurrent cleanup or a read-only volume only costs cache hits.
            pass
