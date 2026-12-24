#!/usr/bin/env python3
"""Puts the license texts of everything that is in the program into a folder, for the package: each crate's texts as
they come with the crate, wherever in the crate they are, and Rust's for its standard library. Runs while the Flatpak
is built, without the network.

A crate can carry more than its own license: the files that its code is made from may have other ones, in a folder of
their own. So the whole crate is searched, not only its top folder.

Which crates are in the program is in docs/third-party.md, which check.sh holds against what Cargo builds. A crate
that comes without any text needs one in packaging/licenses/<crate>/: without it this stops, so that no crate gets into
the package with nothing said about it.

Usage: tools/licenses.py <folder with the crates' sources> <folder for the texts> [<folder with Rust's own texts>]
       tools/licenses.py --check <folder with crates' sources>...     only say whether every crate has a text
"""
import os
import re
import shutil
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
LIST = os.path.join(ROOT, "docs", "third-party.md")
OWN = os.path.join(ROOT, "packaging", "licenses")
# What a license text, or a notice that a license asks to be passed on, is called. Not a program's file of such a name.
TEXT = re.compile(r"(licen[cs]e|copying|copyright|notice|unlicense|authors)([-_.][A-Za-z0-9+_.-]*)?$", re.IGNORECASE)
NOT_TEXT = (".rs", ".c", ".h", ".py", ".sh", ".toml", ".json", ".xml", ".cmake", ".in", ".yaml", ".yml")
# A folder of this name has license texts and nothing else, by the convention that many projects follow (REUSE).
ALL_TEXTS = "LICENSES"


def crates():
    """The crates in the program, as (name, version)."""
    rows = [line.split("|") for line in open(LIST) if line.startswith("| ") and line.rstrip().endswith("| in the program |")]
    return [(row[1].strip(), row[2].strip()) for row in rows]


def texts_in(folder):
    """The license texts in a folder and below it, as (path from that folder, where the file is), in a fixed order."""
    found = []
    for top, folders, files in os.walk(folder):
        folders[:] = sorted(name for name in folders if name not in (".git", "target"))
        every = os.path.basename(top) == ALL_TEXTS
        for name in sorted(files):
            if every or (TEXT.match(name) and not name.lower().endswith(NOT_TEXT)):
                found.append((os.path.relpath(os.path.join(top, name), folder), os.path.join(top, name)))
    return found


def texts(sources, name, version):
    """A crate's texts: its own, from the first of these folders that has the crate, or else the ones kept here for it."""
    for folder in [os.path.join(source, f"{name}-{version}") for source in sources] + [os.path.join(OWN, name)]:
        found = texts_in(folder) if os.path.isdir(folder) else []
        if found:
            return found
    return []


def missing(sources, listed):
    """Why this can't go on, or nothing: a crate that isn't among the sources at all, or one without any text."""
    absent = [f"{name} {version}" for name, version in listed if not any(os.path.isdir(os.path.join(source, f"{name}-{version}")) for source in sources)]
    if absent:
        return "Not among the crates' sources: " + ", ".join(absent) + ". If docs/third-party.md is out of date, run tools/third_party.py."
    without = [f"{name} {version}" for name, version in listed if not texts(sources, name, version)]
    if without:
        return "No license text for: " + ", ".join(without) + ". Put each crate's text into packaging/licenses/<crate>/."
    return None


if __name__ == "__main__":
    check = sys.argv[1:2] == ["--check"]
    if (check and len(sys.argv) < 3) or (not check and len(sys.argv) not in (3, 4)):
        raise SystemExit(__doc__)
    sources = sys.argv[2:] if check else [sys.argv[1]]
    listed = crates()
    if not listed:
        raise SystemExit("docs/third-party.md names no crate in the program. Run tools/third_party.py.")
    wrong = missing(sources, listed)
    if wrong:
        raise SystemExit(wrong)
    if check:
        print(f"Every one of the {len(listed)} crates in the program has a license text.")
        raise SystemExit(0)
    out, count = sys.argv[2], 0
    for name, version in listed:
        for inside, path in texts(sources, name, version):
            target = os.path.join(out, f"{name}-{version}", inside)
            os.makedirs(os.path.dirname(target), exist_ok=True)
            shutil.copyfile(path, target)
            os.chmod(target, 0o644)
            count += 1
    parts = len(listed)
    # Rust's standard library is in the program too. What it says about itself comes with the Rust that builds it:
    # one page with every notice, and next to it the folder with the texts of the licenses that the page names.
    if len(sys.argv) == 4:
        rust = sys.argv[3]
        notices, named = os.path.join(rust, "COPYRIGHT-library.html"), os.path.join(rust, "licenses")
        if not os.path.isfile(notices) or not os.path.isdir(named) or not os.listdir(named):
            raise SystemExit(f"The notices of Rust's standard library aren't in {rust}: COPYRIGHT-library.html and the folder licenses.")
        for path in [notices] + sorted(os.path.join(named, entry) for entry in os.listdir(named) if os.path.isfile(os.path.join(named, entry))):
            target = os.path.join(out, "rust-standard-library", os.path.relpath(path, rust))
            os.makedirs(os.path.dirname(target), exist_ok=True)
            shutil.copyfile(path, target)
            os.chmod(target, 0o644)
            count += 1
        parts += 1
    print(f"{count} license texts of {parts} parts are in {out}.")
