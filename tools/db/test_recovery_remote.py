"""Exercise signed R2 backup/recovery against an isolated HTTP fixture."""
import io
import hashlib
import hmac
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
import tempfile
import threading
import unittest
from unittest.mock import patch
from urllib.error import HTTPError
from urllib.parse import parse_qs, quote, unquote, urlsplit
from xml.sax.saxutils import escape

from recovery_remote import capture_remote, restore_remote


class RemoteTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="accord-r2-fixture-")
        self.addCleanup(self.temporary.cleanup)
        self.stage = Path(self.temporary.name)
        self.objects = {"chat_media/a video+1": b"first-video", "chat_media/b": b"second-video"}
        self.puts = []
        self.gets = []
        self.modified = "2026-01-01T00:00:00.000Z"
        fixture = self

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *_):
                pass

            def authorize(self, body=b""):
                authorization = self.headers.get("Authorization", "")
                prefix, fields = authorization.split(" ", 1)
                fields = dict(part.split("=", 1) for part in fields.split(", "))
                credential = fields["Credential"].split("/")
                scope = "/".join(credential[1:])
                parsed = urlsplit(self.path)
                query = parse_qs(parsed.query, keep_blank_values=True)
                canonical_query = "&".join(quote(k, safe="-_.~") + "=" + quote(v[0], safe="-_.~")
                                            for k, v in sorted(query.items()))
                headers = fields["SignedHeaders"].split(";")
                canonical_headers = "".join(name + ":" + self.headers[name].strip() + "\n" for name in headers)
                content_hash = hashlib.sha256(body).hexdigest()
                canonical = "\n".join((self.command, parsed.path, canonical_query,
                                       canonical_headers, fields["SignedHeaders"], content_hash))
                to_sign = "\n".join((prefix, self.headers["X-Amz-Date"], scope,
                                     hashlib.sha256(canonical.encode()).hexdigest()))
                key = b"AWS4fixture-secret"
                for value in credential[1:]:
                    key = hmac.new(key, value.encode(), hashlib.sha256).digest()
                expected = hmac.new(key, to_sign.encode(), hashlib.sha256).hexdigest()
                fixture.assertEqual(fields["Signature"], expected)
                fixture.assertEqual(self.headers["X-Amz-Content-Sha256"], content_hash)

            def respond(self, code, body=b"", content_type="application/octet-stream"):
                self.send_response(code)
                self.send_header("Content-Length", str(len(body)))
                self.send_header("Content-Type", content_type)
                self.end_headers()
                self.wfile.write(body)

            def do_GET(self):
                self.authorize()
                parsed = urlsplit(self.path)
                query = parse_qs(parsed.query)
                if "list-type" in query:
                    keys = sorted(key for key in fixture.objects if key.startswith(query["prefix"][0]))
                    page = 1 if query.get("continuation-token") == ["next + token"] else 0
                    selected = keys[1:] if page else keys[:1]
                    more = not page and len(keys) > 1
                    contents = "".join(
                        f'<Contents><Key>{escape(key)}</Key><ETag>"{hashlib.sha256(fixture.objects[key]).hexdigest()}"</ETag>'
                        f'<LastModified>{fixture.modified}</LastModified>'
                        f'<Size>{len(fixture.objects[key])}</Size></Contents>' for key in selected)
                    body = ('<ListBucketResult xmlns="http://s3.amazonaws.com/doc/2006-03-01/">'
                            f'<KeyCount>{len(selected)}</KeyCount>{contents}'
                            f'<IsTruncated>{str(more).lower()}</IsTruncated>'
                            + ('<NextContinuationToken>next + token</NextContinuationToken>' if more else "")
                            + '</ListBucketResult>').encode()
                    self.respond(200, body, "application/xml")
                    return
                key = unquote(parsed.path.removeprefix("/bucket/"))
                fixture.gets.append(key)
                if key not in fixture.objects:
                    self.respond(404)
                    return
                self.respond(200, fixture.objects[key], "video/mp4")

            def do_PUT(self):
                body = self.rfile.read(int(self.headers["Content-Length"]))
                self.authorize(body)
                fixture.assertEqual(self.headers["If-None-Match"], "*")
                key = unquote(urlsplit(self.path).path.removeprefix("/bucket/"))
                if key in fixture.objects:
                    self.respond(412)
                    return
                fixture.objects[key] = body
                fixture.puts.append(key)
                self.respond(200)

        self.server = HTTPServer(("127.0.0.1", 0), Handler)
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()
        self.addCleanup(self.stop)
        self.env = {
            "MOBILE_CHAT_MEDIA_R2_ENDPOINT": f"http://127.0.0.1:{self.server.server_port}",
            "MOBILE_CHAT_MEDIA_R2_BUCKET": "bucket",
            "MOBILE_CHAT_MEDIA_R2_ACCESS_KEY_ID": "fixture-access",
            "MOBILE_CHAT_MEDIA_R2_SECRET_ACCESS_KEY": "fixture-secret",
        }

    def stop(self):
        self.server.shutdown()
        self.server.server_close()
        self.thread.join()

    def test_cache_revalidates_listing_metadata_and_bytes_before_reuse(self):
        from test_recovery_bundle import RecoveryFixture, bundle

        class Fixture(RecoveryFixture, unittest.TestCase):
            pass

        fixture = Fixture()
        self.addCleanup(fixture.doCleanups)
        fixture.setUp()
        root = fixture.base / "backups"
        cache = fixture.base / ".backups-r2-cache"
        env = {**fixture.env, **self.env, "MINI_ERP_BACKUP_DIR": str(root)}

        def snapshot(index, expected):
            self.gets.clear()
            fixture.output = root / str(index) / "fixture.accord-backup.tar.gz"
            fixture.create(env)
            self.assertCountEqual(self.gets, expected)
            destination = fixture.base / f"extract-{index}"
            destination.mkdir()
            manifest = bundle.verify(fixture.output, destination)
            items = manifest["remote"][0]["objects"]
            self.assertEqual({item["key"]: (destination / item["payload"]).read_bytes()
                              for item in items}, self.objects)
            self.assertTrue(all(item["content_type"] == "video/mp4" for item in items))
            self.assertFalse(any("r2-cache" in path for path in manifest["files"]))

        snapshot(1, self.objects)
        snapshot(2, [])
        key = "chat_media/b"
        bad = next(path for path in cache.glob("*.blob") if path.read_bytes() == self.objects[key])
        bad.write_bytes(b"x" * len(self.objects[key]))
        snapshot(3, [key])
        self.objects[key] = b"y" * len(self.objects[key])
        snapshot(4, [key])
        self.modified = "2026-02-01T00:00:00.000Z"
        snapshot(5, self.objects)
        env["MOBILE_CHAT_MEDIA_R2_ACCESS_KEY_ID"] = "second-fixture"
        snapshot(6, self.objects)
        del self.objects[key]
        self.objects["chat_media/new"] = b"new"
        snapshot(7, ["chat_media/new"])
        self.assertEqual(len(list(cache.glob("*.blob"))), 2)
        (cache / "index.json").write_text("{")
        snapshot(8, self.objects)
        with patch("recovery_remote.R2.objects", side_effect=RuntimeError("listing failed")):
            with self.assertRaisesRegex(RuntimeError, "listing failed"):
                snapshot(9, [])
        self.assertFalse(fixture.output.exists())
        with patch("recovery_media_cache.shutil.disk_usage") as usage:
            usage.return_value.free = 0
            snapshot(10, [])
        self.assertEqual(list(cache.glob("*.blob")), [])
        snapshot(11, self.objects)
        self.modified = ""
        snapshot(12, self.objects)
        snapshot(13, self.objects)

    def test_adaptive_window_and_retries_keep_order_and_reject_stale_objects(self):
        from recovery_remote import DownloadWindow
        window = DownloadWindow()
        self.assertEqual(window.limit, 8)
        for _ in range(64):
            window.success()
        self.assertEqual(window.limit, 16)
        window.slow_down()
        self.assertEqual(window.limit, 8)
        listed = [(key, "etag", len(data), None) for key, data in self.objects.items()]
        calls = []

        def throttled(method, key, headers):
            calls.append(key)
            if calls.count(key) == 1:
                raise HTTPError("fixture", 429, "slow down", {}, io.BytesIO())
            data = io.BytesIO(self.objects[key])
            data.headers = {}
            return data

        with patch("recovery_remote.R2.objects", return_value=iter(listed)), \
                patch("recovery_remote.R2.request", side_effect=throttled):
            items = capture_remote(self.env, self.stage)[0]["objects"]
        self.assertEqual([item["key"] for item in items], list(self.objects))
        self.assertCountEqual(calls, list(self.objects) * 2)
        with patch("recovery_remote.R2.objects", return_value=iter(listed[:1])), \
                patch("recovery_remote.R2.request", side_effect=HTTPError(
                    "fixture", 412, "changed", {}, io.BytesIO())) as request:
            with self.assertRaises(HTTPError):
                capture_remote(self.env, self.stage / "changed")
            self.assertEqual(request.call_count, 1)

    def test_downloads_overlap_but_inventory_keeps_listing_order(self):
        barrier = threading.Barrier(2, timeout=3)

        def download(method, key, headers):
            self.assertEqual(headers["if-match"], "etag-" + key)
            barrier.wait()
            body = io.BytesIO(self.objects[key])
            body.headers = {}
            return body

        listed = [(key, "etag-" + key, len(data), None) for key, data in self.objects.items()]
        with patch("recovery_remote.R2.objects", return_value=iter(listed)), \
                patch("recovery_remote.R2.request", side_effect=download):
            items = capture_remote(self.env, self.stage)[0]["objects"]
        self.assertEqual([item["key"] for item in items], list(self.objects))
        for item in items:
            self.assertEqual((self.stage / item["payload"]).read_bytes(), self.objects[item["key"]])

    def test_short_object_rejects_entire_inventory(self):
        listed = [(key, "etag", len(data) + i, None)
                  for i, (key, data) in enumerate(self.objects.items())]
        with patch("recovery_remote.R2.objects", return_value=iter(listed)):
            with self.assertRaisesRegex(RuntimeError, "size changed"):
                capture_remote(self.env, self.stage)

    def test_paginated_objects_are_saved_and_missing_objects_are_recovered(self):
        inventory = capture_remote(self.env, self.stage)
        items = inventory[0]["objects"]
        self.assertEqual(len(items), 2)
        for item in items:
            self.assertEqual((self.stage / item["payload"]).read_bytes(), self.objects[item["key"]])
        restore_remote(self.env, self.stage, inventory)
        self.assertEqual(self.puts, [])
        del self.objects["chat_media/a video+1"]
        restore_remote(self.env, self.stage, inventory)
        self.assertEqual(self.puts, ["chat_media/a video+1"])
        self.assertEqual(self.objects["chat_media/a video+1"], b"first-video")

    def test_missing_object_must_actually_be_recovered_after_successful_put(self):
        from recovery_remote import R2
        inventory = capture_remote(self.env, self.stage)
        del self.objects["chat_media/a video+1"]
        request = R2.request

        def drop_write(client, method, *args, **kwargs):
            if method == "PUT":
                return io.BytesIO()
            return request(client, method, *args, **kwargs)

        with patch.object(R2, "request", drop_write):
            with self.assertRaisesRegex(RuntimeError, "missing after recovery"):
                restore_remote(self.env, self.stage, inventory)

    def test_missing_object_is_not_written_before_detecting_later_conflict(self):
        inventory = capture_remote(self.env, self.stage)
        del self.objects["chat_media/a video+1"]
        self.objects["chat_media/b"] = b"other"
        with self.assertRaisesRegex(RuntimeError, "conflicting"):
            restore_remote(self.env, self.stage, inventory)
        self.assertEqual(self.puts, [])
        self.assertNotIn("chat_media/a video+1", self.objects)
        self.assertEqual(self.objects["chat_media/b"], b"other")

    def test_incomplete_listing_cannot_be_used_as_empty_or_final_page(self):
        for body in (b"<Error><Code>SlowDown</Code></Error>", b"<ListBucketResult/>",
                     b"<ListBucketResult><IsTruncated>?</IsTruncated></ListBucketResult>",
                     b"<ListBucketResult><IsTruncated>false</IsTruncated><KeyCount>1</KeyCount></ListBucketResult>"):
            with self.subTest(body=body), patch("recovery_remote.R2.backup_get", return_value=io.BytesIO(body)):
                with self.assertRaisesRegex(RuntimeError, "R2"):
                    capture_remote(self.env, self.stage)
        empty = b"<ListBucketResult><IsTruncated>false</IsTruncated><KeyCount>0</KeyCount></ListBucketResult>"
        with patch("recovery_remote.R2.backup_get", return_value=io.BytesIO(empty)):
            self.assertEqual(capture_remote(self.env, self.stage)[0]["objects"], [])

    def test_existing_different_object_is_never_overwritten(self):
        inventory = capture_remote(self.env, self.stage)
        self.objects["chat_media/a video+1"] = b"changed-content"
        with self.assertRaisesRegex(RuntimeError, "conflicting"):
            restore_remote(self.env, self.stage, inventory)
        self.assertEqual(self.objects["chat_media/a video+1"], b"changed-content")
        self.assertEqual(self.puts, [])

    def test_partial_remote_configuration_cannot_claim_complete_backup(self):
        del self.env["MOBILE_CHAT_MEDIA_R2_SECRET_ACCESS_KEY"]
        with self.assertRaisesRegex(RuntimeError, "Incomplete R2"):
            capture_remote(self.env, self.stage)


if __name__ == "__main__":
    unittest.main()
