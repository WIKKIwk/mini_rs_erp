"""Summarize paired macOS heap -s --noContent --showSizes and vmmap -summary captures."""

import argparse
import json
from pathlib import Path
import re


def mib(value):
    return round(float(value[:-1]) * {"K": 1 / 1024, "M": 1, "G": 1024}[value[-1]], 2)


def sample(prefix):
    heap = prefix.with_suffix(".heap").read_text()
    vm = prefix.with_suffix(".vm").read_text()
    allocated = re.search(r"All zones: \d+ nodes \((\d+) bytes\)", heap)
    footprint = re.search(r"Physical footprint:\s+(\S+)", vm)
    totals = [line.split() for line in vm.splitlines() if line.startswith("TOTAL ")]
    if not allocated or not footprint or len(totals) < 2 or totals[-1][-2][-1] != "%":
        raise ValueError(f"Expected heap and vmmap malloc zone summary for {prefix}")
    sizes = {}
    for count, size in re.findall(r"^\s*(\d+)\s+\d+\s+(\d+)\.0\s+non-object", heap, re.M):
        sizes[int(size)] = int(count)
    if not sizes:
        raise ValueError("Missing malloc size classes. Use heap --showSizes.")
    return {
        "live_mib": round(int(allocated[1]) / 1048576, 2),
        "footprint_mib": mib(footprint[1]),
        "malloc_frag_mib": mib(totals[-1][-3]),
    }, sizes


def compare(opened, closed):
    active, before = sample(opened)
    idle, after = sample(closed)
    released = []
    for size, count in before.items():
        delta = count - after.get(size, 0)
        if delta > 0:
            released.append((size * delta, size, delta))
    return {
        "open": active,
        "closed": idle,
        "largest_net_decreases": [
            {"bytes_per_block": size, "blocks": count, "mib": round(total / 1048576, 2)}
            for total, size, count in sorted(released, reverse=True)[:6]
        ],
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("opened", type=Path, help="active capture prefix without .vm or .heap")
    parser.add_argument("closed", type=Path, help="disconnected capture prefix")
    args = parser.parse_args()
    print(json.dumps(compare(args.opened, args.closed), indent=2))
