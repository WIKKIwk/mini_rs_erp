"""Bounded parallel compression into a single ordinary gzip member."""
from collections import deque
from concurrent.futures import ThreadPoolExecutor
import os
import struct
import tarfile
import time
import zlib

BLOCK_SIZE = 256 * 1024
CHECK_INTERVAL = 2.0
LEVEL = 3


def available_cpus():
    count = getattr(os, "process_cpu_count", os.cpu_count)() or 1
    if hasattr(os, "sched_getaffinity"):
        count = min(count, len(os.sched_getaffinity(0)))
    return count


def worker_limit():
    try:
        cpus = available_cpus()
        load = os.getloadavg()[0]
    except (AttributeError, OSError):
        return 1
    if cpus < 2 or load >= cpus * 0.85:
        return 1
    return 2 if cpus < 4 or load >= cpus * 0.5 else 4


def _compress(data, dictionary):
    # A raw DEFLATE block can refer to the last 32 KiB of the preceding
    # input. SYNC_FLUSH ends on a byte boundary without ending the member.
    encoder = zlib.compressobj(LEVEL, zlib.DEFLATED, -15, zdict=dictionary)
    return encoder.compress(data) + encoder.flush(zlib.Z_SYNC_FLUSH)


class _ThreadUnavailable(RuntimeError):
    pass


class _GzipWriter:
    def __init__(self, stream, pool, limit):
        self.stream = stream
        self.pool = pool
        self.limit = limit
        self.next_check = time.monotonic() + CHECK_INTERVAL
        self.pending = deque()
        self.dictionary = b""
        self.size = self.crc = 0
        # RFC 1952: DEFLATE, no extra fields, zero timestamp, unknown OS.
        stream.write(bytes.fromhex("1f8b08000000000000ff"))

    def write(self, data):
        now = time.monotonic()
        if now >= self.next_check:
            self.limit = worker_limit()
            self.next_check = now + CHECK_INTERVAL
        # Drain in submission order, including when reducing concurrency.
        while len(self.pending) >= self.limit:
            self.stream.write(self.pending.popleft().result())
        if self.limit == 1:
            self.stream.write(_compress(data, self.dictionary))
        else:
            try:
                future = self.pool.submit(_compress, data, self.dictionary)
            except RuntimeError as error:
                raise _ThreadUnavailable from error
            self.pending.append(future)
        self.dictionary = data[-32768:]
        self.crc = zlib.crc32(data, self.crc)
        self.size += len(data)
        return len(data)

    def finish(self):
        while self.pending:
            self.stream.write(self.pending.popleft().result())
        # One final empty DEFLATE block and one CRC32/ISIZE trailer for
        # the complete tar stream. ISIZE wraps for archives above 4 GiB.
        self.stream.write(zlib.compressobj(wbits=-15).flush(zlib.Z_FINISH))
        self.stream.write(struct.pack("<II", self.crc, self.size & 0xffffffff))


def write_tar_gz(path, populate):
    """Replay only immutable staging files if the parallel encoder is unavailable."""
    limit = worker_limit()
    with path.open("xb") as stream:
        os.fchmod(stream.fileno(), 0o600)
        if limit > 1:
            try:
                with ThreadPoolExecutor(max_workers=4) as pool:
                    writer = _GzipWriter(stream, pool, limit)
                    with tarfile.open(fileobj=writer, mode="w|", bufsize=BLOCK_SIZE) as archive:
                        populate(archive)
                    writer.finish()
                return
            except (MemoryError, _ThreadUnavailable, zlib.error):
                # Discard the entire partial member. Disk and source errors propagate.
                stream.seek(0)
                stream.truncate()
        with tarfile.open(fileobj=stream, mode="w:gz", compresslevel=LEVEL) as archive:
            populate(archive)
