"""Offline DDL reader. Run as python3 -B .../schema.py with pglast 7.25.

No DB driver, DSN, network, shell command or service. Only explicit top-level
statements are folded. Function bodies are not evaluated. The JSON output is
a static interpretation, not a claim about a live installation.
"""
import json
import re
from pathlib import Path

from pglast import parse_sql
from pglast.stream import RawStream

ROOT = Path(__file__).resolve().parents[1]
ERP = ROOT.parents[1]
MIGRATIONS = ERP / "migrations/postgres"


def render(node):
    return " ".join(RawStream()(node).split())


def identifier(node):
    return ".".join(v.sval for v in node)


def strings(group):
    return [x.sval for x in group or ()]


def point(file, source, node, fallback=1):
    pos = getattr(node, "location", None)
    line = source.count("\n", 0, pos) + 1 if pos is not None and pos >= 0 else fallback
    return f"{file.relative_to(ERP)}:{line}"


def new_table(at, kind="TABLE"):
    return dict(at=at, kind=kind, columns={}, constraints={}, indexes={}, triggers={})


def constraint(table, name, node, column, at):
    kind = node.contype.name.removeprefix("CONSTR_")
    cols = table["columns"]
    if kind in {"DEFAULT", "NOTNULL", "NULL", "GENERATED", "IDENTITY"}:
        if kind == "NOTNULL":
            cols[column]["nn"] = True
        elif kind != "NULL":
            cols[column]["default"] = render(node)
        return
    if kind == "FOREIGN":
        keys = strings(node.fk_attrs) or [column]
    else:
        keys = strings(node.keys) or ([column] if column else [])
    if kind == "PRIMARY" and not keys and node.indexname:
        keys = table["indexes"][node.indexname]["columns"]
    if kind == "PRIMARY":
        for key in keys:
            cols[key]["nn"] = True
    suffix = {"PRIMARY": "pkey", "UNIQUE": "key", "FOREIGN": "fkey"}.get(kind)
    inferred = "_".join([name] + ([] if kind == "PRIMARY" else keys) + [suffix or at])
    cid = node.conname or (inferred[:63] if suffix else inferred)
    if not node.conname and not suffix:
        cid = "_".join([name] + keys + ["check"])
        if cid in table["constraints"]:
            cid += "/" + str(len(table["constraints"]))
    rule = dict(kind=kind, columns=keys, expression=render(node),
                inline=column, at=at, name=node.conname or "")
    if kind == "FOREIGN":
        rule["parent"] = node.pktable.relname
        rule["target"] = strings(node.pk_attrs)
        rule["delete"] = {"a": "NO ACTION", "c": "CASCADE", "r": "RESTRICT",
                          "n": "SET NULL", "d": "SET DEFAULT"}[node.fk_del_action]
    table["constraints"][cid] = rule


def add_field(table, name, obj, path, src, at):
    if type(obj).__name__ == "Constraint":
        constraint(table, name, obj, "", point(path, src, obj, int(at.rsplit(":", 1)[1])))
        return
    key = obj.colname
    if key in table["columns"]:
        return
    table["columns"][key] = dict(type=render(obj.typeName), nn=False, default="",
                                 at=point(path, src, obj))
    for node in obj.constraints or ():
        constraint(table, name, node, key, point(path, src, node, int(at.rsplit(":", 1)[1])))


def load():
    tables = {}
    missed = []
    files = sorted(MIGRATIONS.glob("*.sql"))
    for path in files:
        src = path.read_text(encoding="utf-8")
        for statement in parse_sql(src):
            node = statement.stmt
            kind = type(node).__name__
            rel = getattr(node, "relation", None)
            if kind == "ViewStmt":
                rel = node.view
            name = rel.relname if rel else ""
            line = src.count("\n", 0, statement.stmt_location) + 1
            at = point(path, src, rel, line)
            if kind == "CreateStmt" and name.startswith("mini_"):
                tab = tables.setdefault(name, new_table(at))
                for obj in node.tableElts or ():
                    add_field(tab, name, obj, path, src, at)
            elif kind == "ViewStmt":
                tables[name] = new_table(at, "VIEW")
                tables[name]["sql"] = render(node.query)
            elif kind == "AlterTableStmt" and name in tables:
                tab = tables[name]
                cols = tab["columns"]
                for cmd in node.cmds:
                    op, key, obj = cmd.subtype.name, cmd.name, cmd.def_
                    ref = point(path, src, obj, int(at.rsplit(":", 1)[1]))
                    if op in ("AT_AddColumn", "AT_AddConstraint"):
                        add_field(tab, name, obj, path, src, ref)
                    elif op == "AT_DropConstraint":
                        found = tab["constraints"].pop(key, None)
                        # 0190 replaces the old catalog-level FK with a two-column FK.
                        # Its original Postgres-generated name was truncated to 63 bytes.
                        if found is None and key in {
                            "mini_preparation_order_formu_variant_id_owner_ref_product_fkey1",
                            "mini_preparation_order_formul_variant_id_owner_ref_product_fkey",
                        }:
                            old = [k for k, c in tab["constraints"].items()
                                   if c["kind"] == "FOREIGN" and c["columns"] ==
                                   ["variant_id", "owner_ref", "product_code", "material_id"]]
                            assert len(old) == 1
                            found = tab["constraints"].pop(old[0])
                        if found is None and not cmd.missing_ok:
                            missed.append((name, key, at))
                    elif op == "AT_DropColumn":
                        cols.pop(key, None)
                        for group in ("constraints", "indexes"):
                            for cid, c in list(tab[group].items()):
                                if key in c["columns"] or re.search(r"\b"+re.escape(key)+r"\b", c["expression"]):
                                    del tab[group][cid]
                    elif op == "AT_AlterColumnType":
                        cols[key]["type"] = render(obj.typeName)
                        cols[key]["cast"] = ref
                    elif op in ("AT_SetNotNull", "AT_DropNotNull"):
                        cols[key]["nn"] = op == "AT_SetNotNull"
                    elif op == "AT_ColumnDefault":
                        cols[key]["default"] = "DEFAULT "+render(obj) if obj else ""
                    elif op not in {"AT_ValidateConstraint", "AT_ChangeOwner"}:
                        raise ValueError((op, key, at))
            elif kind == "IndexStmt" and name in tables:
                tables[name]["indexes"][node.idxname] = dict(
                    kind="UNIQUE INDEX" if node.unique else "INDEX", at=at,
                    columns=[v.name or render(v.expr) for v in node.indexParams],
                    expression=render(node), where=render(node.whereClause) if node.whereClause else "")
            elif kind == "CreateTrigStmt" and name in tables:
                tables[name]["triggers"][node.trigname] = dict(
                    kind="TRIGGER", at=at, expression=render(node), columns=strings(node.columns))
            elif kind == "DropStmt":
                for group in node.objects:
                    what = node.removeType.name
                    if what not in {"OBJECT_TRIGGER", "OBJECT_INDEX", "OBJECT_TABLE", "OBJECT_VIEW"}:
                        continue
                    full = identifier(group).split(".")
                    if what == "OBJECT_TRIGGER" and full[-2] in tables:
                        tables[full[-2]]["triggers"].pop(full[-1], None)
                    if what == "OBJECT_INDEX":
                        for tab in tables.values():
                            tab["indexes"].pop(full[-1], None)
                    if what in {"OBJECT_TABLE", "OBJECT_VIEW"}:
                        tables.pop(full[-1], None)
    return tables, missed, len(files)


if __name__ == "__main__":
    relations, unmatched, count = load()
    if unmatched:
        raise SystemExit(f"Unresolved non-optional constraint drops: {unmatched}")
    print(json.dumps(relations, sort_keys=True))
