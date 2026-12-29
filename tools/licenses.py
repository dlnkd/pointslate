#!/usr/bin/env python3
"""Puts the license texts of everything that is in the program into a folder, for the package: each crate's texts as
they come with the crate, and Rust's for its standard library. Runs while the Flatpak is built, without the network.

A crate can carry more than its own license. What its code is made from may have other ones: in a folder of its own
further down in the crate, or inside the files themselves, as the files that describe Wayland protocols have it. So the
whole crate is searched, and the notices inside such files are gathered into one text per crate.

Which crates are in the program is in docs/third-party.md, which check.sh holds against what Cargo builds. Every crate
needs a text of its own: in its top folder, or kept for it in packaging/licenses/<crate>-<version>/. Without one this
stops, so that no crate gets into the package with nothing said about it. What is further down in a crate comes on top
of that and doesn't stand in for it.

Usage: tools/licenses.py <folder with the crates' sources> <folder for the texts> [<folder with Rust's own texts>]
       tools/licenses.py --check <folder with crates' sources>...     only say whether every crate has a text
With --windows before all that, it is about the program for Windows, and the list in docs/third-party-windows.md.
"""
import os
import re
import shutil
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
LIST = os.path.join(ROOT, "docs", "third-party.md")
KEPT = os.path.join(ROOT, "packaging", "licenses")
# What a license text, or a notice that a license asks to be passed on, is called. Not a program's or a picture's file
# of such a name.
TEXT = re.compile(r"licen[cs]e|copying|copyright|notice|unlicense|^authors", re.IGNORECASE)
NOT_TEXT = (".rs", ".c", ".cc", ".cpp", ".h", ".hpp", ".py", ".sh", ".js", ".ts", ".go", ".java", ".css", ".toml", ".json", ".xml", ".yaml", ".yml",
            ".cmake", ".in", ".lock", ".svg", ".png", ".jpg", ".gif")
# A folder of such a name has license texts and nothing else, by the convention that many projects follow (REUSE).
ALL_TEXTS = ("licenses", "license")
# The one text that is made here: what the files that describe protocols say about themselves.
NOTICES = "PROTOCOL-NOTICES.txt"


def crates():
    """The crates in the program, as (name, version)."""
    rows = [line.split("|") for line in open(LIST) if line.startswith("| ") and line.rstrip().endswith("| in the program |")]
    return [(row[1].strip(), row[2].strip()) for row in rows]


def is_text(name):
    return bool(TEXT.search(name)) and not name.lower().endswith(NOT_TEXT)


def texts_in(folder, deep=True):
    """The license texts in a folder, and below it if asked, as (path from that folder, where the file is), in a fixed order."""
    found = []
    for top, folders, files in os.walk(folder):
        folders[:] = sorted(name for name in folders if name not in (".git", "target")) if deep else []
        every = top != folder and os.path.basename(top).lower() in ALL_TEXTS
        found += [(os.path.relpath(os.path.join(top, name), folder), os.path.join(top, name)) for name in sorted(files) if every or is_text(name)]
    return found


def notices_in(folder):
    """What the protocol files in a crate say about their own copyright and license, each under the file's path. Nothing, if there are none."""
    said = []
    for top, folders, files in os.walk(folder):
        folders[:] = sorted(name for name in folders if name not in (".git", "target"))
        for name in sorted(files):
            if name.endswith(".xml"):
                inside = re.search(r"<copyright>(?:\s*<!\[CDATA\[)?(.*?)(?:\]\]>\s*)?</copyright>", open(os.path.join(top, name), encoding="utf-8", errors="replace").read(), re.S)
                if inside:
                    lines = [line.strip() for line in inside[1].strip().splitlines()]
                    said.append(os.path.relpath(os.path.join(top, name), folder) + "\n\n" + "\n".join("    " + line if line else "" for line in lines) + "\n")
    return "\n".join(said)


def place(sources, name, version):
    """Where a crate's source is, or nothing."""
    return next((os.path.join(source, f"{name}-{version}") for source in sources if os.path.isdir(os.path.join(source, f"{name}-{version}"))), None)


def texts(sources, name, version):
    """A crate's texts: (its own or the kept ones, what else is in it, what its protocol files say). The first is empty if it has no text of its own."""
    folder, kept = place(sources, name, version), os.path.join(KEPT, f"{name}-{version}")
    own = texts_in(folder, deep=False) or (texts_in(kept) if os.path.isdir(kept) else [])
    return own, [found for found in texts_in(folder) if os.sep in found[0]], notices_in(folder)


def files(sources, listed):
    """Every file that the package gets for these crates, as its path there."""
    out = []
    for name, version in listed:
        own, more, notices = texts(sources, name, version)
        out += [f"{name}-{version}/{inside}" for inside, _ in own + more] + ([f"{name}-{version}/{NOTICES}"] if notices else [])
    return out


def wrong(sources, listed):
    """Why this can't go on, or nothing: no sources, a crate that isn't among them, one without a text of its own, or a kept text for a crate that isn't in the program."""
    there = [source for source in sources if os.path.isdir(source)]
    if not there:
        return "No folder with the crates' sources: " + ", ".join(sources) + ". Build once, so that Cargo fetches them."
    absent = [f"{name} {version}" for name, version in listed if not place(there, name, version)]
    if absent:
        return "Not among the crates' sources: " + ", ".join(absent) + ". If docs/third-party.md is out of date, run tools/third_party.py."
    without = [f"{name} {version}" for name, version in listed if not texts(there, name, version)[0]]
    if without:
        return "No license text of its own for: " + ", ".join(without) + ". Put each crate's text into packaging/licenses/<crate>-<version>/."
    # What is kept so far is for Linux.
    stale = [] if LIST.endswith("-windows.md") else sorted(set(os.listdir(KEPT)) - {f"{name}-{version}" for name, version in listed}) if os.path.isdir(KEPT) else []
    if stale:
        return "packaging/licenses has texts for what isn't in the program: " + ", ".join(stale) + ". A new version of a crate needs its text looked at again."
    return None


if __name__ == "__main__":
    on_windows = sys.argv[1:2] == ["--windows"]
    if on_windows:
        del sys.argv[1]
        LIST = os.path.join(ROOT, "docs", "third-party-windows.md")
    check = sys.argv[1:2] == ["--check"]
    if (check and len(sys.argv) < 3) or (not check and len(sys.argv) not in (3, 4)):
        raise SystemExit(__doc__)
    sources = sys.argv[2:] if check else [sys.argv[1]]
    listed = crates()
    if not listed:
        raise SystemExit("docs/third-party.md names no crate in the program. Run tools/third_party.py.")
    problem = wrong(sources, listed)
    if problem:
        raise SystemExit(problem)
    sources = [source for source in sources if os.path.isdir(source)]
    kept = sorted(f"{name} {version}" for name, version in listed if not texts_in(place(sources, name, version), deep=False))
    if check:
        print(f"Every one of the {len(listed)} crates in the program has a license text of its own" + (f", {len(kept)} of them from packaging/licenses: {', '.join(kept)}." if kept else "."))
        raise SystemExit(0)
    out, count = sys.argv[2], 0
    for name, version in listed:
        own, more, notices = texts(sources, name, version)
        for inside, path in own + more:
            target = os.path.join(out, f"{name}-{version}", inside)
            os.makedirs(os.path.dirname(target), exist_ok=True)
            shutil.copyfile(path, target)
            os.chmod(target, 0o644)
            count += 1
        if notices:
            with open(os.path.join(out, f"{name}-{version}", NOTICES), "w", encoding="utf-8") as file:
                file.write(f"What the files that describe protocols in {name} {version} say about their copyright and license.\nEach is under the path of its file in that crate.\n\n" + notices)
            count += 1
    parts = len(listed)
    # Rust's standard library is in the program too. What it says about itself comes with the Rust that builds it:
    # one page with every notice, and next to it the folder with the texts of the licenses that the page names.
    if len(sys.argv) == 4:
        rust = sys.argv[3]
        page, named = os.path.join(rust, "COPYRIGHT-library.html"), os.path.join(rust, "licenses")
        if not os.path.isfile(page) or not os.path.isdir(named) or not os.listdir(named):
            raise SystemExit(f"The notices of Rust's standard library aren't in {rust}: COPYRIGHT-library.html and the folder licenses.")
        for path in [page] + sorted(os.path.join(named, entry) for entry in os.listdir(named) if os.path.isfile(os.path.join(named, entry))):
            target = os.path.join(out, "rust-standard-library", os.path.relpath(path, rust))
            os.makedirs(os.path.dirname(target), exist_ok=True)
            shutil.copyfile(path, target)
            os.chmod(target, 0o644)
            count += 1
        parts += 1
    print(f"{count} license texts of {parts} parts are in {out}.")
