"""Copy application R2 objects into the recovery archive, never just URLs."""
from __future__ import annotations

from concurrent.futures import FIRST_COMPLETED, ThreadPoolExecutor, wait
from datetime import datetime, timezone
import hashlib
import hmac
from pathlib import Path
import shutil
import threading
import time
from urllib.error import HTTPError, URLError
from urllib.parse import quote, urlsplit
from urllib.request import Request, urlopen
import xml.etree.ElementTree as ET

from recovery_media_cache import MediaCache


class R2NetworkError(RuntimeError):
    pass


class DownloadWindow:
    """Bound outstanding requests. Grow after a healthy window and halve on congestion."""
    maximum = 16

    def __init__(self):
        self.limit = 8
        self.completed = 0
        self.lock = threading.Lock()

    def success(self):
        with self.lock:
            self.completed += 1
            if self.completed >= self.limit:
                self.limit = min(self.maximum, self.limit + 4)
                self.completed = 0

    def slow_down(self):
        with self.lock:
            self.limit = max(1, self.limit // 2)
            self.completed = 0


class R2:
    def __init__(self, env, prefix):
        self.window = DownloadWindow()
        self.endpoint = env[prefix + "_ENDPOINT"].rstrip("/")
        self.bucket = env[prefix + "_BUCKET"]
        self.access = env[prefix + "_ACCESS_KEY_ID"]
        self.secret = env[prefix + "_SECRET_ACCESS_KEY"]
        self.region = env.get(prefix + "_REGION", "auto") or "auto"

    def request(self, method, key="", query=None, headers=None, content=None):
        endpoint = urlsplit(self.endpoint)
        if endpoint.scheme not in ("https", "http") or endpoint.query or endpoint.fragment:
            raise RuntimeError("Invalid R2 backup endpoint")
        path = quote(endpoint.path.rstrip("/") + "/" + self.bucket + "/" + key, safe="/-_.~")
        query_string = "&".join(quote(k, safe="-_.~") + "=" + quote(v, safe="-_.~")
                                for k, v in sorted((query or {}).items()))
        url = endpoint.scheme + "://" + endpoint.netloc + path
        if query_string:
            url += "?" + query_string
        now = datetime.now(timezone.utc)
        stamp, day = now.strftime("%Y%m%dT%H%M%SZ"), now.strftime("%Y%m%d")
        digest = hashlib.sha256()
        if content:
            with Path(content).open("rb") as stream:
                for block in iter(lambda: stream.read(1024 * 1024), b""):
                    digest.update(block)
        signed = {"host": endpoint.netloc, "x-amz-date": stamp,
                  "x-amz-content-sha256": digest.hexdigest(), **(headers or {})}
        signed_names = ";".join(sorted(signed))
        canonical_headers = "".join(k + ":" + signed[k].strip() + "\n" for k in sorted(signed))
        canonical = "\n".join((method, path, query_string, canonical_headers,
                               signed_names, digest.hexdigest()))
        scope = day + "/" + self.region + "/s3/aws4_request"
        to_sign = "AWS4-HMAC-SHA256\n" + stamp + "\n" + scope + "\n" + hashlib.sha256(canonical.encode()).hexdigest()
        signing_key = ("AWS4" + self.secret).encode()
        for value in (day, self.region, "s3", "aws4_request"):
            signing_key = hmac.new(signing_key, value.encode(), hashlib.sha256).digest()
        signature = hmac.new(signing_key, to_sign.encode(), hashlib.sha256).hexdigest()
        signed["Authorization"] = ("AWS4-HMAC-SHA256 Credential=" + self.access + "/" + scope
                                    + ", SignedHeaders=" + signed_names + ", Signature=" + signature)
        stream = Path(content).open("rb") if content else None
        try:
            return urlopen(Request(url, data=stream, headers=signed, method=method), timeout=120)
        except HTTPError:
            raise
        except (URLError, OSError) as error:
            raise R2NetworkError("R2 recovery request failed") from error
        finally:
            if stream:
                stream.close()

    def backup_get(self, *args, **kwargs):
        # Only retry transient GET failures. A failed If-Match invalidates the snapshot.
        for attempt in range(3):
            delay = 0.25 * 2 ** attempt
            try:
                return self.request("GET", *args, **kwargs)
            except HTTPError as error:
                error.close()
                if error.code not in (408, 429, 500, 502, 503, 504) or attempt == 2:
                    raise
                retry = (error.headers or {}).get("Retry-After", "")
                if retry.isdigit():
                    if int(retry) > 30:
                        raise
                    delay = max(delay, int(retry))
            except (R2NetworkError, TimeoutError, ConnectionError):
                if attempt == 2:
                    raise
            self.window.slow_down()
            time.sleep(delay)

    def objects(self, prefix):
        token = None
        seen = set()
        while True:
            query = {"list-type": "2", "prefix": prefix}
            if token:
                query["continuation-token"] = token
            with self.backup_get(query=query) as response:
                tree = ET.fromstring(response.read())
            ns = {"s": tree.tag.partition("}")[0][1:]} if "}" in tree.tag else {}
            def field(element, name):
                return element.findtext(("s:" if ns else "") + name, namespaces=ns)
            truncated = field(tree, "IsTruncated")
            items = tree.findall(("s:" if ns else "") + "Contents", ns)
            count = field(tree, "KeyCount")
            if (tree.tag.rsplit("}", 1)[-1] != "ListBucketResult" or truncated not in ("true", "false")
                    or field(tree, "Prefix") not in (None, prefix)
                    or (count is not None and count != str(len(items)))
                    or field(tree, "CommonPrefixes") is not None):
                raise RuntimeError("Invalid R2 listing; complete inventory required")
            for item in items:
                key, etag, size = field(item, "Key"), field(item, "ETag"), field(item, "Size")
                if not key or not key.startswith(prefix) or not etag or not size or not size.isdecimal():
                    raise RuntimeError("Invalid R2 inventory")
                yield key, etag, int(size), field(item, "LastModified")
            if truncated == "false":
                return
            token = field(tree, "NextContinuationToken")
            if not token or token in seen:
                raise RuntimeError("Invalid R2 pagination")
            seen.add(token)


def _capture_object(client, stage, payload, key, etag, size, cache, identity):
    path = stage / payload
    path.parent.mkdir(parents=True, exist_ok=True, mode=0o700)
    content_type = cache.copy(identity, path, size) if identity else None
    if content_type is None:
        with client.backup_get(key, headers={"if-match": etag}) as response:
            content_type = response.headers.get("Content-Type", "application/octet-stream")
            with path.open("xb") as target:
                shutil.copyfileobj(response, target, 1024 * 1024)
        if path.stat().st_size != size:
            raise RuntimeError("R2 object size changed during backup")
        client.window.success()
    return {"key": key, "payload": payload, "content_type": content_type, "size": size}


def _collect(pending, objects):
    done, _ = wait(pending, return_when=FIRST_COMPLETED)
    for future in done:
        objects[pending.pop(future)] = future.result()


def capture_remote(env, stage, cache=None):
    if cache is None:
        cache = MediaCache(None)
    inventories = []
    for name, object_prefix in (("MOBILE_CHAT_MEDIA_R2", "chat_media/"),
                                ("MOBILE_PROFILE_AVATAR_R2", "profile_avatars/")):
        required = [name + suffix for suffix in ("_ENDPOINT", "_BUCKET", "_ACCESS_KEY_ID", "_SECRET_ACCESS_KEY")]
        configured = [bool(env.get(key)) for key in required]
        if not any(configured):
            continue
        if not all(configured):
            raise RuntimeError("Incomplete R2 configuration: " + name)
        client = R2(env, name)
        objects = []
        # Refill on any completion, but preserve listing order in the manifest.
        pending = {}
        with ThreadPoolExecutor(max_workers=client.window.maximum) as pool:
            for key, etag, size, modified in client.objects(object_prefix):
                while len(pending) >= client.window.limit:
                    _collect(pending, objects)
                payload = "remote/" + name + "/" + hashlib.sha256(key.encode()).hexdigest()
                identity = cache.register(client, payload, key, etag, size, modified)
                future = pool.submit(_capture_object, client, stage, payload, key, etag, size, cache, identity)
                pending[future] = len(objects)
                objects.append(None)
            while pending:
                _collect(pending, objects)
        inventories.append({"configuration": name, "objects": objects})
    return inventories


def _matches_remote(client, item, path):
    try:
        with client.backup_get(item["key"]) as response:
            existing = hashlib.sha256()
            for block in iter(lambda: response.read(1024 * 1024), b""):
                existing.update(block)
    except HTTPError as error:
        if error.code == 404:
            return False
        raise RuntimeError("Cannot validate R2 recovery destination") from error
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    if existing.digest() != digest.digest():
        raise RuntimeError("R2 recovery found conflicting existing content; no object overwritten")
    return True


def restore_remote(env, stage, inventories):
    """Check all destinations before writing any missing object, then verify each upload."""
    missing = []
    for inventory in inventories:
        client = R2(env, inventory["configuration"])
        for item in inventory["objects"]:
            path = stage / item["payload"]
            if not _matches_remote(client, item, path):
                missing.append((client, item, path))
    for client, item, path in missing:
        headers = {"if-none-match": "*", "content-type": item["content_type"],
                   "content-length": str(path.stat().st_size)}
        try:
            with client.request("PUT", item["key"], headers=headers, content=path):
                pass
        except HTTPError as error:
            error.close()
            if error.code != 412:
                raise
            # A concurrent writer may have restored identical bytes first.
        if not _matches_remote(client, item, path):
            raise RuntimeError("R2 object missing after recovery upload")
