#!/usr/bin/env python3
"""Writes docs/third-party.md: every crate that PointSlate is built from, with its version and license, and whether it
is in the program or only used to build it. From what Cargo builds for Linux on x86-64 with the locked versions: not
from the lock file alone, which also has what other systems and unused features would need.

Usage: tools/third_party.py            write the list anew
       tools/third_party.py --check    only say whether the list is up to date, for check.sh
"""
import json
import os
import re
import subprocess
import sys

from licenses import texts_in

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
LIST = os.path.join(ROOT, "docs", "third-party.md")
MANIFEST = os.path.join(ROOT, "packaging", "com.dlnkd.PointSlate.yml")
TARGET = "x86_64-unknown-linux-gnu"


def cargo(*args):
    told = subprocess.run(["cargo", *args], cwd=ROOT, capture_output=True, text=True)
    if told.returncode:
        raise SystemExit(f"cargo {' '.join(args)} failed:\n{told.stderr}")
    return told.stdout


def tree(edges):
    """The crates that Cargo reaches from the program along these kinds of edges, as (name, version)."""
    lines = cargo("tree", "--locked", "--package", "pointslate-app", "--target", TARGET, "--edges", edges, "--prefix", "none", "--format", "{p}").splitlines()
    return {(m[1], m[2]) for m in (re.match(r"(\S+) v(\S+)", line) for line in lines) if m}


def page():
    manifest = open(MANIFEST).read()
    shell, runtime = re.search(r"tag: v(\S+)", manifest)[1], re.search(r"runtime-version: '(\d+)'", manifest)[1]
    # Only for names and licenses, and only of what this system needs: Cargo would fetch the rest of the lock file for it.
    packages = json.loads(cargo("metadata", "--format-version", "1", "--locked", "--filter-platform", TARGET))
    own = {(p["name"], p["version"]) for p in packages["packages"] if p["id"] in packages["workspace_members"]}
    license = {(p["name"], p["version"]): p["license"] or "not stated" for p in packages["packages"]}
    folder = {(p["name"], p["version"]): os.path.dirname(p["manifest_path"]) for p in packages["packages"]}
    # What ends up in the program: not what only builds something, and not macros, which only write code.
    inside = tree("normal,no-proc-macro") - own
    building = tree("normal,build") - own - inside
    lines = [f"""# What PointSlate is built from

PointSlate is built from other people's free software. This is the list, with the license that each part states. The
texts themselves are in the package, in `share/licenses/com.dlnkd.PointSlate/`, with a folder for each part that is in
the package or in the program.

## In the package, next to the program

| Part | Version | License |
|---|---|---|
| gtk4-layer-shell | {shell} | MIT |

## Needed, and not in the package

The GNOME Platform runtime, version {runtime}, from Flathub: GTK 4 and everything that it needs. Flatpak installs it
once for all programs that use it.

## In the program

Rust's standard library, of the Rust that the runtime's SDK has (MIT OR Apache-2.0, with parts under other licenses
that its own notices name), and {len(inside)} crates. {len(building)} more crates are only used to build it, and their
texts are not in the package.

| Crate | Version | License | |
|---|---|---|---|
"""]
    for name, version in sorted(inside | building):
        lines.append(f"| {name} | {version} | {license[(name, version)]} | {'in the program' if (name, version) in inside else 'to build it'} |\n")
    # A crate states one license for itself. What it is made from can have others, with their texts further down in it.
    more = {crate: [inner for inner, _ in texts_in(folder[crate]) if "/" in inner] for crate in sorted(inside)}
    more = {crate: inner for crate, inner in more.items() if inner}
    if more:
        lines.append("""
## Crates in the program that carry more than their own license

These crates make Rust code from files that describe Wayland protocols, and those files have licenses of their own.
Their texts are in the package too, in the crate's folder.

| Crate | Also in it |
|---|---|
""")
        for (name, version), inner in more.items():
            lines.append(f"| {name} {version} | {', '.join(f'`{path}`' for path in inner)} |\n")
    # The one of those files that PointSlate's own code uses. Its license is read from the file, so that this sentence
    # can't go on saying what is no longer so.
    plasma = next((crate for crate in inside if crate[0] == "wayland-protocols-plasma"), None)
    if plasma:
        described = os.path.join(folder[plasma], "plasma-wayland-protocols", "src", "protocols", "keystate.xml")
        stated = re.search(r"SPDX-License-Identifier: (\S+)", open(described).read()) if os.path.isfile(described) else None
        if not stated:
            raise SystemExit(f"{described} doesn't state its license any more. Look at what PointSlate uses of wayland-protocols-plasma, and change this.")
        lines.append(f"""
PointSlate uses one of them itself: `keystate` from wayland-protocols-plasma, which tells it whether Shift, Ctrl, Alt
or Meta is held. The file that describes it, `keystate.xml`, states {stated[1]}.
""")
    lines.append("""
## How this page is made

`tools/third_party.py` writes it from what Cargo builds with the versions in `Cargo.lock`, and `check.sh` holds it
against that. `tools/licenses.py` puts the texts into the package while it is built.
""")
    return "".join(lines)


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["--check"]):
        raise SystemExit(__doc__)
    wanted = page()
    if sys.argv[1:] == ["--check"]:
        have = open(LIST).read() if os.path.exists(LIST) else ""
        if have != wanted:
            raise SystemExit("docs/third-party.md isn't the list of what Cargo builds. Run tools/third_party.py and commit the result.")
        print("The list of what PointSlate is built from is that of Cargo.lock.")
    else:
        with open(LIST, "w") as out:
            out.write(wanted)
        print("Wrote docs/third-party.md.")
