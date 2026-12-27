#!/usr/bin/env python3
"""Compares PointSlate's reader with the kit's checker on damaged copies of the example files. Usage: compare_checkers.py [count [seed]]

Both must agree on which files are panels, and on the reason if one isn't. Known differences are in allowed(). Every panel that PointSlate
reads, it also writes: the kit's checker has to accept that file, and it has to say the same as the file that was read. Needs Python's jsonschema.
"""
import collections, copy, json, random, re, subprocess, sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "docs/kit/spec"))
from check_examples import validate  # noqa: E402

COUNT = int(sys.argv[1]) if len(sys.argv) > 1 else 10_000
random.seed(int(sys.argv[2]) if len(sys.argv) > 2 else 1)
EXAMPLES = [path.read_bytes() for path in sorted((ROOT / "docs/kit/spec/examples").glob("*.json"))]
PANELS = [json.loads(raw) for raw in EXAMPLES]
# These say that a file can't even be read. With several such faults, it depends on the reader which one it meets first.
UNREADABLE = {"json", "number", "duplicate-key", "depth"}

VALUES = [None, True, False, 0, 1, 2, 3, 4, 5, 6, -1, 2**31, 2**63, 2**64 - 1, "", " ", "x", "Ctrl", "Shift", "Tab", "T", "t", "Alt", "chord", "media", "next",
          "previous", "play_pause", "plus", "globe", "mint", "slate", "new", "a" * 18, "a" * 19, "a" * 32, "a" * 33, "é" * 18, "🎵" * 18, "🎵" * 19, "\u00a0", "\u3000", "\u200b",
          "a\u202eb", "a\u2066b", "a\u200eb", "a\u0007b", "a\nb", "a\u0085b", "a\u2028b", [], {}, ["Ctrl", "T"], ["Ctrl", "Shift", "T"], ["Ctrl", "Shift"], ["Ctrl"],
          {"type": "media", "command": "next"}, {"type": "chord", "keys": ["Ctrl", "L"]}, {"columns": 3, "rows": 2}]
for levels in range(6, 13): VALUES.append(json.loads("[" * levels + "]" * levels))
NAMES = ["version", "name", "grid", "buttons", "columns", "rows", "id", "slot", "span", "label", "icon", "color", "action", "type", "keys", "command", "extra", ""]
PIECES = [b"{", b"}", b"[", b"]", b",", b":", b'"', b"\\", b"\\u0041", b"\\u202e", b"\\ud800", b"\\ud83c\\udfb5", b"null", b"true", b"NaN", b"-", b"0", b"1", b".0", b"e1", b" ", b"\n",
          b"\x00", b"\xff", b"\xc3", b"\xe2\x80\xae", b"\xef\xbb\xbf", b'"version":1,', b'"extra":1,', b"1e999", b"18446744073709551616", b"[" * 13]

def places(value, found):
    """Every list and object in a value."""
    if isinstance(value, (dict, list)):
        found.append(value)
        for inner in value.values() if isinstance(value, dict) else value: places(inner, found)
    return found

def damage_tree():
    """A panel with some of its values, fields or buttons changed."""
    panel = copy.deepcopy(random.choice(PANELS))
    for _ in range(random.choice([1, 1, 1, 2, 3])):
        spot = random.choice(places(panel, []) if isinstance(panel, (dict, list)) else [[panel]])
        value = copy.deepcopy(random.choice(VALUES))
        if random.random() < .3 and (buttons := [b for b in places(panel, []) if isinstance(b, dict) and "slot" in b]):
            # Likely enough to stay a panel, or to break a rule between buttons.
            button = random.choice(buttons); field = random.choice(["slot", "span", "id", "label"])
            button[field] = {"slot": random.randrange(6), "span": random.choice([1, 2]), "id": random.choice("abc"), "label": random.choice(["x", " ", "ok"])}[field]
        elif isinstance(spot, dict):
            how = random.randrange(4); name = random.choice(list(spot) or [""])
            if how == 0: spot.pop(name, None)
            elif how == 1: spot[random.choice(NAMES)] = value
            elif how == 2: items = list(spot.items()); random.shuffle(items); spot.clear(); spot.update(items)
            else: spot[name] = value
        elif spot:
            how = random.randrange(4); at = random.randrange(len(spot))
            if how == 0: del spot[at]
            elif how == 1: spot.insert(at, value)
            elif how == 2: spot.append(copy.deepcopy(spot[at]))
            else: spot[at] = value
        else: spot.append(value)
    return json.dumps(panel, ensure_ascii=random.random() < .5, indent=random.choice([None, 1])).encode()

def damage_bytes():
    """A panel with pieces of its text removed, repeated or put in."""
    raw = bytearray(random.choice(EXAMPLES))
    for _ in range(random.choice([1, 1, 2, 4])):
        at = random.randrange(len(raw) + 1); end = min(len(raw), at + random.choice([1, 1, 2, 5, 40]))
        how = random.randrange(5)
        if how == 0: del raw[at:end]
        elif how == 1: raw[at:at] = random.choice(PIECES)
        elif how == 2: raw[at:end] = random.choice(PIECES)
        elif how == 3: raw[at:at] = raw[at:end]
        else:
            # In the place of a number or a text, where it is most likely to be read.
            spots = list(re.finditer(rb'(?<=: )(\d+|"[^"]*")', raw))
            if spots: spot = random.choice(spots); raw[spot.start():spot.end()] = random.choice(PIECES + [b"1.0", b"-0", b"-1", b"5e0", b'"\\u0054"', b'"\\ud800"', b'"a\\u0000"'])
    return bytes(raw)

def allowed(raw, kit, rust):
    """Files that both refuse, for another reason. The last one is accepted by the kit alone."""
    if kit in UNREADABLE and rust in UNREADABLE: return "both unreadable, another fault first"
    if rust == "depth" and kit in {"schema", "version"}: return "nested too deeply, and the kit looks at that last"
    if rust == "json" and kit in {"schema", "version"} and re.search(rb"\\u[dD][89a-fA-F]", raw): return "half of a character pair (\\ud800)"
    if rust == "number" and re.search(rb"\d{20}", raw) and kit in {"schema", "version"}: return "a number of 20 digits or more"
    if kit == "version" and re.search(rb'"version": ?[345]\b', raw): return "version 3 to 5, which came after the kit"
    if rust == "number" and re.search(rb"-0(?![.\deE])", raw): return "minus zero (-0)"
    return None

files = [random.choice([damage_tree, damage_tree, damage_bytes])() for _ in range(COUNT)] + EXAMPLES
run = subprocess.run(["cargo", "run", "--quiet", "--release", "--locked", "-p", "pointslate-core", "--example", "verdict"], cwd=ROOT, check=True, stdout=subprocess.PIPE,
                     input=b"".join(len(raw).to_bytes(4, "big") + raw for raw in files))
rusts = run.stdout.decode().split()
assert len(rusts) == len(files), "one result for each file"
same, known, wrong, written = collections.Counter(), collections.Counter(), [], 0
for raw, rust in zip(files, rusts):
    kit = validate(raw)
    if rust.startswith("ok:"):
        again = bytes.fromhex(rust[3:]); rust = "ok"; written += 1
        if (validate(again) != "ok" and json.loads(again)["version"] not in (3, 4, 5)) or (kit == "ok" and json.loads(again) != json.loads(raw)): wrong.append(("ok for what PointSlate wrote from it, with the same content", validate(again), again))
    if kit == rust: same[kit] += 1
    elif why := allowed(raw, kit, rust): known[why + (" - THE KIT ACCEPTS IT" if kit == "ok" else "")] += 1
    else: wrong.append((kit, rust, raw))
print(f"{len(files)} files: {sum(same.values())} with the same result ({', '.join(f'{name} {n}' for name, n in same.most_common())})")
for why, n in known.most_common(): print(f"  {n} known differences: {why}")
print(f"  {written} panels written again by PointSlate: the kit's checker accepts each that is of version 1, with the same content")
for kit, rust, raw in wrong[:5]: print(f"DIFFERENT: the kit says {kit}, PointSlate says {rust}:\n{raw.decode(errors='replace')}\n")
if wrong: sys.exit(f"{len(wrong)} files with different results")
