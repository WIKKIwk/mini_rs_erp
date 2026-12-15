"""Per-capability, per-role lifecycle controls. Run alongside grant_edges.py."""
from collections import defaultdict
from grant_edges import CATALOG, rows, permitted, write

# HTTP login gates, distinct from capability restrictions on a continuing principal.
GATES = dict(R=3, T=11, Q=50, Y=20, B=4, H=10, S=5, Z=2, W=1)
ROLES = {r["Scenario ID"].split("-")[1]: r["Role"]
         for r in rows("decision-tables/counts.csv")}


def pair(a, b):
    return f"{int(a)}→{int(b)}"


def main():
    local = defaultdict(set)
    objects = defaultdict(set)
    for row in rows("decision-tables/combinations.csv"):
        key, codes, _, _ = row.values()
        for code in codes.split():
            local[key.split("-")[1], code].add(key)
    for row in rows("decision-tables/objects.csv"):
        objects[row["Scenario context"]].add(row["ID"])
    output = []
    for role, name in ROLES.items():
        for code, entry in CATALOG.items():
            cap = entry["ID"]
            bit = permitted(role, name, code)
            default = name in entry["Default principals"].split(", ")
            standard = name in entry["System packages"].split(", ")
            gate = int(cap[-2:]) == GATES.get(role)
            assert (default == standard or role == "A")
            contexts = local[role, code]
            obj = sorted({obj for key in contexts for obj in objects[key]})
            # The low package contains an unrelated valid filler, plus the
            # mandatory gate when the tested bit is not itself that gate.
            filler = "CAP-36" if cap != "CAP-36" else "CAP-32"
            low = [filler] + ([f"CAP-{GATES[role]:02d}"] if role in GATES and not gate else [])
            ordered = sorted(set(low))
            low_pkg = " ".join(ordered)
            high_pkg = " ".join(sorted(set(ordered + [cap])))
            assert set(high_pkg.split()) - set(low_pkg.split()) == {cap}
            output.append([
                role, cap, code, len(contexts), int(default), "—" if role == "I" else int(standard),
                low_pkg, high_pkg, int(gate), pair(bit, 0), pair(0, bit),
                " ".join(obj) or "—", "—" if role == "I" else pair(bit, standard),
                "—" if role == "I" else pair(standard, bit), pair(bit, 0), pair(0, bit),
                "No HTTP DELETE", pair(bit, 0), "directory-roles.csv" if role in GATES else "—",
                "scope independent", "A: PL-CHANGE-008/009" if role == "A" else "PL-CHANGE-014 (access flag)",
                "M: PL-CHANGE-003/010" if role == "M" else "No general group hook",
                "E04 E12 E15 E16 E17 E18 E19 E22 E30 E31 E67 M05 M07",
            ])
    assert len(output) == 728
    write("role-code-transitions", "Role|CAP|Code|PM local action count|No assignment|System bit|"
          "Low package|High package|Required at login|A remove|B add|C-D nearby object controls|"
          "E high→system|F system→high|G high→low different ID|H low→high same ID|I delete|"
          "J high→inactive|K role change|L assignment keeping code|M employee deletion|N group|Evidence", output)
    directory = []
    for source in GATES:
        for target in GATES:
            if source != target:
                directory.append([source, target, ROLES[source], ROLES[target], source,
                                  source, f"CAP-{GATES[target]:02d}", target,
                                  "E21 E22 E23 E07 E32 E04", "PL-CHANGE-006"])
    assert len(directory) == 72
    write("directory-roles", "Initial|Updated|Principal name T0|Directory name T1|"
          "Session role T2 without revoke|Profile role after successful GET|"
          "Target login gate|New session on valid login|Source evidence|Scenario family", directory)


if __name__ == "__main__":
    main()
