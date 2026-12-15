"""Temporal overlay for the committed Permission Matrix. No server, app or database."""
import ast
import csv
import io
import re
import sys
from collections import Counter
from functools import lru_cache
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
PM = HERE.parent / "permission-matrix"
TRACES = "0123456789abcdefghijklmnopqrstuv"
CLOSED = set("BSRZW")
MASKS = "decision-tables/combinations.csv"


def rows(path):
    with (PM / path).open(encoding="utf-8", newline="") as f:
        yield from csv.DictReader(f)


def write(name, columns, records):
    buf = io.StringIO(newline="")
    writer = csv.writer(buf, lineterminator="\n")
    writer.writerow(columns.split("|"))
    writer.writerows(records)
    path = HERE / "decision-tables" / (name + ".csv")
    content = buf.getvalue().encode("utf-8")
    if "--write" in sys.argv:
        path.write_bytes(content)
    else:
        assert path.read_bytes() == content, path
    print(f"{name}: {len(records)}")


def aliases():
    text = (PM / "permissions/aliases.md").read_text(encoding="utf-8")
    defs = dict(re.findall(r"^\| `(\w+)` \| `([^\n`]+)` \|$", text, re.M))
    names = dict(re.findall(r"^\| CAP-\d+ \| (\w+) \| `([^`]+)`", text, re.M))
    assert len(names) == 52 and "work" in defs
    return names, {name: text.replace(r"\|", "|") for name, text in defs.items()}


CODES, ALIASES = aliases()
CATALOG = {r["Permission identifier"]: r for r in rows("permission-inventory.csv")}


@lru_cache(None)
def expression(source):
    # These are PM names and Boolean operators. No eval or Python name resolution.
    raw = re.sub(r"@([A-Z]+)", r"role_\1", source).replace("!", "~")
    return ast.parse(raw, mode="eval").body


def evaluate(node, role, enabled, all_bits):
    if isinstance(node, ast.Constant):
        assert node.value in (0, 1)
        return all_bits if node.value else 0
    if isinstance(node, ast.Name):
        if node.id.startswith("role_"):
            return all_bits if role in node.id[5:] else 0
        if node.id in ALIASES:
            return evaluate(expression(ALIASES[node.id]), role, enabled, all_bits)
        return enabled.get(CODES[node.id], 0)
    if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.Invert):
        return all_bits ^ evaluate(node.operand, role, enabled, all_bits)
    assert isinstance(node, ast.BinOp)
    a = evaluate(node.left, role, enabled, all_bits)
    b = evaluate(node.right, role, enabled, all_bits)
    if isinstance(node.op, ast.BitAnd):
        return a & b
    assert isinstance(node.op, ast.BitOr)
    return a | b


def permitted(role, name, code):
    return role != "I" and (role not in CLOSED or
        name in CATALOG[code]["Default principals"].split(", "))


@lru_cache(None)
def toggle_bits(k, index):
    # Bit n stores the result for local input mask n.
    step = 1 << index
    return int(("1" * step + "0" * step) * (1 << (k-index-1)), 2)


def bitset(trace, number):
    # L (no fresh login) is not an assertion about an ongoing session.
    chars = {ord(c): str((i >> number) & 1) for i, c in enumerate(TRACES)}
    chars.update({ord("L"): "0", ord("Z"): "0"})
    return int(trace[::-1].translate(chars), 2)


def mask_codes(mask, codes):
    return " ".join(CATALOG[c]["ID"] for i, c in enumerate(codes) if mask & (1 << i)) or "∅"


def popcount(value):
    return bin(value).count("1")


def main():
    actions = {r["Action ID"]: r for r in rows("end-to-end/actions.csv")}
    base = {r["Scenario ID"]: r for r in rows("decision-tables/standard.csv")}
    assert len(base) == 7651 and len(actions) == 619
    stats = Counter()
    examples = {}
    results = []
    subtotals = {code: Counter() for code in CATALOG}
    for row in rows(MASKS):
        key, local, trace, statuses = row.values()
        x, role = key.split("-")
        a = actions[x]
        name = base[key]["Role"]
        codes = local.split()
        k = len(codes)
        assert len(trace) == len(statuses) == 1 << k and trace[0] == "Z"
        all_bits = (1 << (1 << k)) - 1
        storable = all_bits ^ 1
        login = storable ^ int("".join("1" if c == "L" else "0" for c in trace[::-1]), 2)
        ui = bitset(trace, 2)
        route = bitset(trace, 0)
        old_erp = bitset(trace, 4)
        variables = {c: toggle_bits(k, j) for j, c in enumerate(codes) if permitted(role, name, c)}
        # For ordinary requests, only R adds a grant to the role/path middleware.
        # For R private live GET without its gate the protected live session fails too.
        middleware = all_bits if base[key]["Middleware"] == "1" else 0
        if role == "R":
            middleware &= variables.get("rezka.master.access", 0)
        handler = evaluate(expression(a["ERP condition"]), role, variables, all_bits)
        erp = middleware & handler
        assert old_erp == erp & login, (key, "ERP formula vs committed masks")
        assert bitset(trace, 3) == middleware & login, (key, "middleware")
        stats["masks"] += len(trace)
        stats["fresh"] += popcount(login)
        unknown = base[key]["Mobile"] == "?"
        for j, code in enumerate(codes):
            step = 1 << j
            cap = CATALOG[code]["ID"]
            low = storable & ~toggle_bits(k, j)
            high_login = login >> step
            both = low & login & high_login
            lost_login = low & ~login & high_login
            neither = low & ~login & ~high_login
            assert not (low & login & ~high_login)
            assert both | lost_login | neither == low
            # Each represented pair is oriented low (absent) -> high (present).
            # The reverse direction is removal. Zero packages are never counted.
            high_erp = erp >> step
            gain = low & ~erp & high_erp
            loss = low & erp & ~high_erp
            gain_both = both & gain
            same_erp = low & ~(gain | loss)
            high_ui = ui >> step
            high_route = route >> step
            metrics = {
                "Pairs": popcount(low),
                "Login both": popcount(both),
                "Login only high": popcount(lost_login),
                "No fresh login": popcount(neither),
                "ERP 0→1": popcount(gain),
                "ERP 1→0": popcount(loss),
                "ERP 0→0": popcount((same_erp & ~erp)),
                "ERP 1→1": popcount((same_erp & erp)),
                "ERP 0→1 both login": popcount(gain_both),
                "Lost login ERP still 1": popcount((lost_login & same_erp & erp)),
                "Lost login ERP 1→0 on revoke": popcount((lost_login & gain)),
                "UI unknown pairs": popcount(both) if unknown else 0,
                "UI 0→1": 0 if unknown else popcount((both & ~ui & high_ui)),
                "UI 1→0": 0 if unknown else popcount((both & ui & ~high_ui)),
                "Stale positive on removal": 0 if unknown else popcount((gain & high_login & high_ui)),
                "Stale negative on addition": 0 if unknown else popcount((gain_both & ~ui)),
            }
            assert sum(metrics[n] for n in ("ERP 0→1", "ERP 1→0", "ERP 0→0", "ERP 1→1")) == metrics["Pairs"]
            stats.update(metrics)
            subtotals[code].update(metrics)
            results.append([cap, key, int(code in variables), *metrics.values()])
            # One reproducible counterfactual per local code. Prefer supported
            # role/action pairs where both logins work and the action passes.
            for rank, candidates in enumerate((
                gain_both & high_ui & route & ~ui, gain_both & high_ui & route,
                gain_both & high_ui, gain_both, gain & lost_login & high_ui,
                gain & lost_login, lost_login & high_erp, lost_login,
                both & high_ui & ~ui, both & high_ui, both,
            )):
                if not candidates or code not in variables:
                    continue
                m = (candidates & -candidates).bit_length() - 1
                h = m + step
                priority = (rank, name not in CATALOG[code]["Default principals"].split(", "),
                            role in "SL", a["Type"] != "button", popcount(m), key)
                if code not in examples or priority < examples[code][0]:
                    def view(mask, bits, mobile=False):
                        if trace[mask] == "L":
                            return "L"
                        if unknown and mobile:
                            return "?"
                        return str((bits >> mask) & 1)
                    examples[code] = priority, [cap, code, key, name, m, h, mask_codes(m, codes),
                        mask_codes(h, codes), int(bool(login & (1 << m))), 1,
                        (erp >> m) & 1, (erp >> h) & 1, view(m, route), view(h, route),
                        view(m, ui, True), view(h, ui, True), a["Action"], a["Findings"]]
                break
    assert stats["masks"] == 1990551 and stats["fresh"] == 1244883
    assert len(results) == 35649
    headings = "|".join(metrics)
    write("grant-edges", "CAP|PM scenario|Effective bit|" + headings, results)
    write("by-permission", "CAP|Code|Local X-role count|" + headings, [
        [entry["ID"], code, sum(r[0] == entry["ID"] for r in results),
         *(subtotals[code][field] for field in metrics)] for code, entry in CATALOG.items()])
    write("witnesses", "CAP|Code|PM scenario|Role|Low mask|High mask|Low package|High package|"
          "Fresh low|Fresh high|Bearer ERP low|Bearer ERP high|Route low|Route high|UI low|UI high|Action|PM at action",
          [examples[code][1] for code in CATALOG if code in examples])
    for label, count in stats.items():
        print(f"{label}: {count}")


if __name__ == "__main__":
    main()
