"""Scan V2 from its checkout. Read-only. Print one record per previously inventoried screen."""
import csv
import re
import subprocess
import sys
from pathlib import Path

V2 = "23d3404308e5d666e50a5a6733ccb436229fb366"
PM = Path(__file__).resolve().parents[2] / "permission-matrix"
signals = {
    "Profile or capability": r"AppSession\.|hasCapability\(|currentSessionReadScope\(",
    "Session listener": r"AppSession\.instance\.revision\.(?:addListener|removeListener)",
    "Lifecycle": r"\bdidChangeAppLifecycleState\(",
    "Mounted": r"\bmounted\b",
    "Dispose": r"\bdispose\(\)",
    "Loader": r"FutureBuilder|initState\(|\b_load\(",
    "Live": r"StreamSubscription|\blive[A-Z]|_start\w*Live\(",
}
git = lambda *args: subprocess.check_output(["git", *args], text=True)
if git("diff", "--name-only", V2, "--", "lib").strip():
    raise RuntimeError("Run from the stated V2 source snapshot")
tracked = set(git("ls-tree", "-r", "--name-only", V2, "--", "lib").splitlines())
def library(file):
    root = Path(file)
    match = re.search(r"^part of ['\"]([^'\"]+)['\"]", root.read_text(), re.M)
    if match:
        root = root.parent / match[1]
    def walk(path, seen):
        rel = path.resolve().relative_to(Path.cwd().resolve()).as_posix()
        if rel in seen:
            return
        assert rel in tracked, rel
        seen.add(rel)
        source = path.read_text()
        yield rel, source
        for part in re.findall(r"^part ['\"]([^'\"]+)['\"]", source, re.M):
            yield from walk(path.parent / part, seen)
    return list(walk(root, set()))

out = csv.writer(sys.stdout, lineterminator="\n")
out.writerow(["Class", "Definition", "Library", "File count", "Action IDs", *signals, "Commit"])
with (PM / "mobile/screens.csv").open(encoding="utf-8") as stream:
    for row in csv.DictReader(stream):
        files = library(row["Definition"].split(":")[0])
        refs = []
        for regex in signals.values():
            first = next((f"{name}:{text.count(chr(10), 0, hit.start()) + 1}"
                          for name, text in files if (hit := re.search(regex, text))), "")
            refs.append(first or "—")
        out.writerow([row["Class"], row["Definition"], files[0][0], len(files),
                      row["Action IDs"], *refs, V2])
