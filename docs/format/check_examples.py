"""Offline checks on the supplied design examples. No system input or app integration."""
import json
import re
from pathlib import Path
from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parent
RULES = json.loads((ROOT / "panel.schema.json").read_text(encoding="utf-8"))
Draft202012Validator.check_schema(RULES)
SCHEMA = Draft202012Validator(RULES)

class BadData(ValueError):
    pass

def unique(pairs):
    obj = {}
    for field, value in pairs:
        if field in obj:
            raise BadData("duplicate-key")
        obj[field] = value
    return obj

def noninteger(token):
    raise BadData("number")

def check_tree(value, depth=0):
    # The native importer will need to check its depth while parsing.
    if isinstance(value, (dict, list)):
        if depth >= 12:
            raise BadData("depth")
        children = value.values() if isinstance(value, dict) else value
        for child in children:
            check_tree(child, depth + 1)
    if isinstance(value, str) and re.search(r"[\x00-\x1f\x7f-\x9f\u202a-\u202e\u2066-\u2069\ud800-\udfff]", value):
        raise BadData("schema")

def validate(raw):
    if len(raw) > 65536:
        return "size"
    try:
        data = json.loads(raw.decode("utf-8"), object_pairs_hook=unique, parse_constant=noninteger, parse_float=noninteger)
        check_tree(data)
    except BadData as exc:
        return str(exc)
    except (ValueError, RecursionError):
        return "json"
    if isinstance(data, dict) and type(data.get("version")) is int and data["version"] > 1:
        return "version"
    if not SCHEMA.is_valid(data):
        return "schema"
    ids, occupied = set(), set()
    if not data["name"].strip():
        return "label"
    for item in data["buttons"]:
        ident = item["id"]
        if not re.fullmatch("[a-z][a-z0-9_-]{0,31}", ident):
            return "schema"
        if ident in ids:
            return "duplicate-id"
        ids.add(ident)
        if not item["label"].strip():
            return "label"
        start = item["slot"]
        if start % 3 + item["span"] > 3:
            return "row-overflow"
        cells = set(range(start, start + item["span"]))
        if cells & occupied:
            return "overlap"
        occupied.update(cells)
    return "ok"

def main():
    expected = json.loads((ROOT / "expected.json").read_text(encoding="utf-8"))
    checks = [(name, (ROOT/"examples"/name).read_bytes(), result) for name, result in expected.items()]
    checks.extend([
        ("duplicate key", b'{"version":1,"version":1}', "duplicate-key"),
        ("oversized", b'x' * 65537, "size"),
        ("truncated", b'{"version":', "json"),
        ("non-integer", b'{"version":1.0}', "number"),
        ("invalid UTF-8", b'\xff', "json"),
    ])
    errors = 0
    for name, raw, want in checks:
        got = validate(raw)
        if got != want:
            errors += 1
        print("PASS" if got == want else "FAIL", name, got, "(expected " + want + ")")
    print(f"{len(checks)-errors}/{len(checks)} checks passed")
    if errors:
        raise SystemExit(1)

if __name__ == "__main__":
    main()

