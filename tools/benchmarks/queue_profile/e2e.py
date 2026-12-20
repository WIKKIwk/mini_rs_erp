"""Join local ERP and V2 queue traces. Output aggregate durations only."""

import json
import math
import statistics
import sys
from collections import defaultdict
from pathlib import Path


def check(ok, reason):
    if not ok:
        raise ValueError(reason)


def quantiles(values):
    data = sorted(values)
    return [round(value / 1000, 3) for value in (
        statistics.median(data), data[math.ceil(len(data) * .95) - 1], data[-1])]


def marks(path):
    stages = defaultdict(list)
    frames = {}
    if path.exists():
        for line in path.read_text().splitlines():
            if line.startswith("qp "):
                _, stamp, name, revision = line.split()
                stages[name].append((int(stamp), int(revision)))
            elif line.startswith("qps "):
                rev, peer, *times = json.loads(line[4:])
                check((rev, peer) not in frames, "duplicate server delivery")
                frames[rev, peer] = times
    return stages, frames


def ordered(points):
    return all(a <= b for a, b in zip(points, points[1:]))


def profile(folder):
    def read(key):
        return json.loads((folder / key).read_text())

    data = read("results")
    check(not (folder / "abort").exists(), "aborted wave")
    check("All tests passed" in (folder / "flutter.log").read_text(), "V2 failed")
    check(data["kinds"] == ["queue"] * 22, "unexpected notification sequence")
    check(len(data["commits"]) == len(data["notify"]) == 22, "missing commit")
    check(min(data["connections"]) >= 1000, "connection count")
    stages, frames = marks(folder / "marks")
    tracing = (folder / "marks").exists()
    totals, clients, diagnostics = [], [], defaultdict(list)
    previous, peers, barrier = None, None, 0
    for i in range(22):
        action = "cancel" if i % 2 else "start"
        begin, ack, ok = read(f"http{i}")
        check(ok and barrier <= begin < ack, "worker response or broken barrier")
        commit = data["commits"][i]
        notification, verified = data["notify"][i]
        check(ordered([begin, commit, notification, verified]), "commit times")
        ui = read(f"ui{i}")
        revision = ui[3]
        check(previous is None or revision == previous + 1, "revision gap")
        previous = revision
        rows = [ui[:4] + ui[5:]]
        for group in (1, 2, 3):
            fan = read(f"fan{group}_{i}")
            check(len(fan) == 333, "incomplete fan group")
            if tracing and i >= 2:
                ordered_fan = sorted(fan, key=lambda r: r[5])
                diagnostics["group_arrival_spread"].append(ordered_fan[-1][5] - ordered_fan[0][5])
                if len(fan[0]) == 8:
                    # Diagnostic sums of wall spans. Never add to the critical path.
                    diagnostics["group_count_cost"].append(sum(r[7] - r[1] for r in fan))
                    diagnostics["group_apply_cost"].append(sum(r[1] - r[0] for r in fan))
            rows.extend(fan)
        check(ui[1] <= ui[4], "widget applied out of order")
        barrier = max(ack, verified, ui[4], max(row[1] for row in rows))
        if tracing:
            check(all(len(row) == len(ui) - 1 and len(row) in (7, 8) for row in rows), "missing client trace")
            ids = {row[4] for row in rows}
            check(len(ids) == 1000 and (peers is None or ids == peers), "peer mismatch")
            peers = ids
        if i >= 2:
            diagnostics[action + "_ack"].append(ack - begin)
            diagnostics[action + "_commit"].append(commit - begin)
            diagnostics["commit_to_listener"].append(notification - commit)
            diagnostics["widget_apply_to_pump"].append(ui[4] - ui[1])
        if tracing:
            def stamp(name, low=begin, high=ui[1], rev=revision):
                hits = [t for t, r in stages[name] if low <= t <= high and r in (0, rev)]
                check(len(hits) == 1, f"{action} {i}: {name} matched {len(hits)}")
                return hits[0]

            handler = stamp(action)
            invalidate = stamp("invalidate")
            window = stamp("window")
            done = stamp("window_done")
            encoded = stamp("encoded")
            built = stamp("complete", window, done)
            inputs = stamp("inputs", window, built)
            projection = stamp("projection", window, built)
            controls = stamp("controls", window, built)
            output = stamp("output", window, built)
            shared = dict(
                ingress=handler - begin,
                handler_to_commit=commit - handler,
                commit_to_signal=invalidate - commit,
                signal_to_window=window - invalidate,
                window_and_inputs=inputs - window,
                stage_controls=projection - inputs,
                topology=controls - projection,
                controls_and_histories=output - controls,
                snapshot_output=built - output,
                finish_window=done - built,
                delta=encoded - done,
            )
            if i >= 2:
                diagnostics["window_to_snapshot_end"].append(built - window)
                diagnostics["window"].append(done - window)
                diagnostics["commit_to_encoded"].append(encoded - commit)
                diagnostics["to_encoded"].append(encoded - begin)
            if "parallel" in stages:
                transaction = stamp("transaction", handler, commit)
                committing = stamp("committing", transaction, commit)
                def inside(name):
                    return stamp(name, controls, output)

                ready_rules = inside("rules_loaded")
                parallel = inside("parallel")
                joined = inside("joined")
                work = inside("stage_work")
                work_done = inside("stage_done")
                stations = inside("stations")
                rules_done = inside("rules_done")
                if i >= 2:
                    deep = {
                        action + "_before_tx": transaction - handler,
                        action + "_tx_work": committing - transaction,
                        action + "_commit_record": commit - committing,
                        "controls_setup": ready_rules - controls,
                        "select_orders": parallel - ready_rules,
                        "parallel_reads": joined - parallel,
                        "index_wip": work - joined,
                        "stage_work": work_done - work,
                        "index_stations": stations - work_done,
                        "station_loop": rules_done - stations,
                        "join_tail": output - rules_done,
                    }
                    # Replace the parent spans so each path still sums exactly once.
                    del shared["handler_to_commit"], shared["controls_and_histories"]
                    shared.update(
                        handler_to_tx=transaction - handler,
                        tx_to_commit=commit - transaction,
                        controls_before_stations=stations - controls,
                        station_loop=rules_done - stations,
                        join_tail=output - rules_done,
                    )
                    if action == "start":
                        execute = stamp("execute", handler, transaction)
                        guard = stamp("guard", handler, execute)
                        deep.update(before_guard=guard - handler, guard_to_execute=execute - guard,
                                    execute_to_tx=transaction - execute)
                    for name in ("logs", "lifecycles"):
                        deep[name + "_ready"] = inside(name) - controls
                    for name in ("materials", "opening", "sessions", "batches", "downtimes", "reservations"):
                        deep[name + "_ready"] = stamp(name, parallel, joined) - parallel
                    for name, elapsed in deep.items():
                        check(elapsed >= 0, "out-of-order " + name)
                        diagnostics[name].append(elapsed)
        for position, row in enumerate(rows):
            event, applied, _, rev = row[:4]
            check(rev == revision and begin <= event <= applied, "bad V2 event")
            if i >= 2:
                totals.append(applied - begin)
                diagnostics[action + "_applied"].append(applied - begin)
            if not tracing:
                continue
            peer, arrived, decoded = row[4:7]
            if len(row) == 8:
                check(row[7] >= applied, 'count before apply')
            check((rev, peer) in frames, "missing server delivery")
            entry, locked, read_at, ready, auth, send, a, b, framed, flushed = frames.pop((rev, peer))
            check(ordered([entry, locked, read_at, ready, auth, send, framed, flushed]), "server clocks")
            check(ordered([framed, arrived, decoded, event, applied]), "client clocks")
            check((a == b == 0) or ordered([send, a, b, framed]), "codec span")
            if i < 2:
                continue
            source = "group" if position else "widget"
            diagnostics[source + "_delivery_to_dart"].append(arrived - framed)
            diagnostics[source + "_ready_to_frame"].append(framed - ready)
            diagnostics["feed_lock_wait"].append(locked - entry)
            diagnostics["flush"].append(flushed - framed)
            diagnostics["deflate"].append(b - a)
            diagnostics["framing_other"].append(framed - send - (b - a))
            parts = dict(shared)
            parts.update(
                fanout=ready - encoded,
                prepare_and_authorize=auth - ready,
                sink_ready=send - auth,
                frame=framed - send,
                delivery_to_dart=arrived - framed,
                decode=decoded - arrived,
                dispatch=event - decoded,
                apply=applied - event,
            )
            check(min(parts.values()) >= 0 and sum(parts.values()) == applied - begin,
                  "overlap or missing time on critical path")
            parts["total"] = applied - begin
            clients.append((action, parts))
    check(not frames, "unmatched Rust frames")
    check(len(totals) == 20000, "incomplete client population")
    result = {"all": quantiles(totals), "observations": len(totals)}
    result.update({k: quantiles(v) for k, v in diagnostics.items()})
    if tracing:
        clients.sort(key=lambda pair: pair[1]["total"])
        result["p94_to_p96_starts"] = sum(action == "start" for action, _ in clients[18800:19200])
        clients = [row for _, row in clients]
        result["at_p95"] = {key: value / 1000 for key, value in clients[18999].items()}
        band = clients[18800:19200]
        result["p94_to_p96_mean"] = {
            key: round(statistics.mean(row[key] for row in band) / 1000, 4)
            for key in band[0]
        }
        result["stages"] = {key: quantiles(row[key] for row in clients) for key in band[0]}
    return result


if __name__ == "__main__":
    print(json.dumps({Path(arg).name: profile(Path(arg)) for arg in sys.argv[1:]}, indent=2))
