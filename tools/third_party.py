#!/usr/bin/env python3
"""Writes docs/third-party.md: every crate that PointSlate is built from, with its version and license, and whether it
is in the program or only used to build it. From what Cargo builds for Linux on x86-64 with the locked versions: not
from the lock file alone, which also has what other systems and unused features would need. And the same for Windows,
in docs/third-party-windows.md.

Usage: tools/third_party.py            write the lists anew
       tools/third_party.py --check    only say whether the lists are up to date, for check.sh
"""
import json
import os
import re
import subprocess
import sys

from licenses import NOTICES, notices_in, texts_in

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
LIST = os.path.join(ROOT, "docs", "third-party.md")
MANIFEST = os.path.join(ROOT, "packaging", "com.dlnkd.PointSlate.yml")
TARGET = "x86_64-unknown-linux-gnu"
WINDOWS = "x86_64-pc-windows-gnu"
LIST_WINDOWS = os.path.join(ROOT, "docs", "third-party-windows.md")


def cargo(*args):
    told = subprocess.run(["cargo", *args], cwd=ROOT, capture_output=True, text=True)
    if told.returncode:
        raise SystemExit(f"cargo {' '.join(args)} failed:\n{told.stderr}")
    return told.stdout


def tree(edges, target=TARGET):
    """The crates that Cargo reaches from the program along these kinds of edges, as (name, version)."""
    lines = cargo("tree", "--locked", "--package", "pointslate-app", "--target", target, "--edges", edges, "--prefix", "none", "--format", "{p}").splitlines()
    return {(m[1], m[2]) for m in (re.match(r"(\S+) v(\S+)", line) for line in lines) if m}


def windows():
    packages = json.loads(cargo("metadata", "--format-version", "1", "--locked", "--filter-platform", WINDOWS))
    own = {(p["name"], p["version"]) for p in packages["packages"] if p["id"] in packages["workspace_members"]}
    license = {(p["name"], p["version"]): p["license"] or "not stated" for p in packages["packages"]}
    inside = tree("normal,no-proc-macro", WINDOWS) - own
    building = tree("normal,build", WINDOWS) - own - inside
    rows = "".join(f"| {name} | {version} | {license[(name, version)]} | {'in the program' if (name, version) in inside else 'to build it'} |\n"
                   for name, version in sorted(inside | building))
    return f"""# What PointSlate for Windows is built from

PointSlate itself is free software under the MIT license: the file `LICENSE` has its text. It is built from other
people's free software. The license texts of all of it are in the folder `licenses` of the installed program.

## Next to the program

GTK 4 and the libraries that it needs, as Fedora builds them for Windows. `licenses/LIBRARIES.txt` in the installed
program names each file with the package that it is from, its version and its license. Several are under the LGPL: they
are files of their own, so that they can be replaced, and their sources are Fedora's source packages of those versions.

## In the program

Rust's standard library, of the Rust that Fedora has (MIT OR Apache-2.0, with parts under other licenses that its own
notices name), and {len(inside)} crates. {len(building)} more crates are only used to build it.

| Crate | Version | License | |
|---|---|---|---|
{rows}
The pictures for buttons come from [Lucide](https://lucide.dev), under the ISC License, and some of those from Feather,
under the MIT License.

`tools/third_party.py` writes this page from what Cargo builds with the versions in `Cargo.lock`, and `check.sh` holds
it against that.
"""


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

PointSlate itself is free software under the MIT license: the file `LICENSE` has its text.

It is built from other people's free software. This is the list, with the license that each part states. The texts
themselves are in the package, in `share/licenses/com.dlnkd.PointSlate/`, with a folder for each part that is in the
package or in the program, and one for PointSlate's own.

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
    # A crate states one license for itself. What it is made from can have others: texts further down in it, and
    # notices inside the files that describe protocols, which the package gets as one text for the crate.
    more = {}
    for crate in sorted(inside):
        inner = [f"`{path}`" for path, _ in texts_in(folder[crate]) if "/" in path]
        said = notices_in(folder[crate]).count("\n\n    ") and len(re.findall(r"^\S.*\.xml$", notices_in(folder[crate]), re.M))
        if said:
            inner.append(f"`{NOTICES}`, with what {said} protocol file{'s say' if said > 1 else ' says'} about {'themselves' if said > 1 else 'itself'}")
        if inner:
            more[crate] = inner
    if more:
        lines.append("""
## Crates in the program that carry more than their own license

What a crate's code is made from can have a license of its own. For these crates the package has those texts too, in
the crate's folder.

| Crate | Also in the package for it |
|---|---|
""")
        for (name, version), inner in more.items():
            lines.append(f"| {name} {version} | {', '.join(inner)} |\n")
    # What PointSlate's own code uses of the protocols that KDE describes, read from its source, and what each of those
    # files states, read from the file: so that this can't go on saying what is no longer so.
    plasma = next((crate for crate in inside if crate[0] == "wayland-protocols-plasma"), None)
    if plasma:
        used = set()
        for top, _, names in os.walk(os.path.join(ROOT, "crates")):
            for name in names:
                if name.endswith(".rs"):
                    used |= set(re.findall(r"wayland_protocols_plasma::(\w+)::", open(os.path.join(top, name)).read()))
        described = dict(re.findall(r'pub mod (\w+) \{.*?"\./(plasma-wayland-protocols/[^"]+\.xml)"', open(os.path.join(folder[plasma], "src", "lib.rs")).read(), re.S))
        for module in sorted(used):
            path = os.path.join(folder[plasma], described.get(module, "?"))
            stated = re.search(r"SPDX-License-Identifier:\s*(.+?)\s*$", open(path).read(), re.M) if os.path.isfile(path) else None
            if not stated:
                raise SystemExit(f"PointSlate uses wayland_protocols_plasma::{module}, and the file that describes it wasn't found or doesn't state its license. Look at it, and change this.")
            lines.append(f"""
PointSlate's own code uses `{module}` from wayland-protocols-plasma. The file that describes it,
`{os.path.basename(path)}`, states {stated[1]}. For that part, every build that is passed on has its source at the
same place, so that it can be changed and built again.
""")
    lines.append("""
## Pictures

Most of the pictures for buttons come from [Lucide](https://lucide.dev), under the ISC License, and some of those from
Feather, under the MIT License. The package has both texts, from `packaging/lucide/LICENSE`. `tools/icons.py` lists the
pictures, and writes them into the program's source.""")
    lines.append("""
## How this page is made

`tools/third_party.py` writes it from what Cargo builds with the versions in `Cargo.lock`, and `check.sh` holds it
against that. `tools/licenses.py` puts the texts into the package while it is built.
""")
    return "".join(lines)


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["--check"]):
        raise SystemExit(__doc__)
    for path, wanted in ((LIST, page()), (LIST_WINDOWS, windows())):
        name = os.path.relpath(path, ROOT)
        if sys.argv[1:] == ["--check"]:
            have = open(path).read() if os.path.exists(path) else ""
            if have != wanted:
                raise SystemExit(f"{name} isn't the list of what Cargo builds. Run tools/third_party.py and commit the result.")
            print(f"{name} is the list of what Cargo.lock has for it.")
        else:
            with open(path, "w") as out:
                out.write(wanted)
            print(f"Wrote {name}.")
