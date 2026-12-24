#!/usr/bin/env python3
"""What a tester is given: the test build, its SHA-256, and the pages that go with it. The pages name the build, by its
file and its sum, so they belong to one build and no other.

Usage: tools/kit.py stamp <test build>            write this build's name, sum and date into docs/tester/
       tools/kit.py make <test build> <folder>    put the build, its sum and the pages for testers into a new folder
"make" stops if a page for testers names another build, or if the quick start doesn't name this one. While the consent
note still has places for dlnkd to fill in, the folder gets a file NOT-READY.txt that lists them: it is for trying, not
for handing out. The build is a file from "tools/build-flatpak.sh --test".
"stamp" leaves P16-Results.md alone: that page names the build that its results are for.
Nothing here sends anything anywhere: handing the folder to somebody is for a person to do.
"""
import datetime
import hashlib
import os
import re
import shutil
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
PAGES = os.path.join(ROOT, "docs", "tester")
# What a tester gets, and what it is called there.
FOR_TESTERS = {"Consent.md": "Consent.md", "Quick-Start.md": "Quick-Start.md", "Tasks.md": "Tasks.md", "Report.md": "Report.md", "../third-party.md": "Third-Party.md"}
# This one is for the person who runs the test, and names the build too.
ALSO_STAMPED = ["README.md"]
# Wherever a page names a test build: the name runs as far as its characters go, and what isn't part of it comes off.
# A build's name has a digit in it, from its commit: a word such as "PointSlate-test-builds" isn't one.
MENTION = re.compile(r"PointSlate-test-(?=[A-Za-z._-]*[0-9])[0-9A-Za-z._-]+")
SUM = re.compile(r"\b[0-9a-f]{64}\b")
DATED = re.compile(r"(\.flatpak`, of )\d{4}-\d{2}-\d{2}")
# What is still for dlnkd to decide, in a page for testers: words in square brackets that aren't a link. Also over
# more than one line, and also when only the brackets are left of it.
OPEN = re.compile(r"\[[^\]]{12,}\](?!\()")


def stem_of(mention):
    """The build's name in a mention of it: without the file's ending and what follows it, and without what ends a sentence or joins it to the next word."""
    return mention[: mention.index(".flatpak")] if ".flatpak" in mention else mention.rstrip("._-")


def for_folder(text):
    """A page as the folder has it. There the list of what PointSlate is built from lies next to the pages, under another name."""
    return text.replace("](../third-party.md)", "](Third-Party.md)")


def build(path):
    """A test build's name without its ending, its SHA-256, and the day it was made."""
    name = os.path.basename(path)
    if not re.fullmatch(r"PointSlate-test-[0-9A-Za-z._-]+\.flatpak", name):
        raise SystemExit(f"{name} isn't called like a test build: PointSlate-test-<name>.flatpak, from tools/build-flatpak.sh --test.")
    with open(path, "rb") as file:
        return name[: -len(".flatpak")], hashlib.sha256(file.read()).hexdigest(), datetime.date.fromtimestamp(os.path.getmtime(path)).isoformat()


def named(text):
    """Which builds and which sums a page names."""
    return {stem_of(mention) for mention in MENTION.findall(text)}, set(SUM.findall(text))


if __name__ == "__main__":
    if len(sys.argv) not in (3, 4) or sys.argv[1] not in ("stamp", "make") or (sys.argv[1] == "make") != (len(sys.argv) == 4):
        raise SystemExit(__doc__)
    stem, digest, made = build(sys.argv[2])
    if sys.argv[1] == "stamp":
        for page in [name for name in FOR_TESTERS if not name.startswith("..")] + ALSO_STAMPED:
            path = os.path.join(PAGES, page)
            text = open(path).read()
            new = MENTION.sub(lambda found: stem + found[0][len(stem_of(found[0])):], text)
            new = DATED.sub(lambda found: found[1] + made, SUM.sub(digest, new))
            if new != text:
                with open(path, "w") as out:
                    out.write(new)
            print(f"{page}: {'names ' + stem if stem in new else 'names no build'}")
        results = open(os.path.join(PAGES, "P16-Results.md")).read()
        print("P16-Results.md: left as it is. It names " + (", ".join(sorted(named(results)[0])) or "no build") + ": set that by hand when a round starts.")
        raise SystemExit(0)
    folder = sys.argv[3]
    wrong = []
    for page in FOR_TESTERS:
        builds, sums = named(open(os.path.join(PAGES, page)).read())
        if builds - {stem} or sums - {digest}:
            wrong.append(f"{page} names {', '.join(sorted(builds - {stem}) + sorted(sums - {digest}))}")
    quick = open(os.path.join(PAGES, "Quick-Start.md")).read()
    if stem + ".flatpak" not in quick or digest not in quick:
        wrong.append("Quick-Start.md doesn't name this build's file and sum")
    if wrong:
        raise SystemExit("The pages aren't for this build: " + "; ".join(wrong) + ". Run tools/kit.py stamp with it, read the pages, and commit them.")
    if os.path.exists(folder) and (not os.path.isdir(folder) or os.listdir(folder)):
        raise SystemExit(f"{folder} is there already and has something in it. Give a folder that is new or empty: a folder for testers has one build.")
    os.makedirs(folder, exist_ok=True)
    shutil.copyfile(sys.argv[2], os.path.join(folder, stem + ".flatpak"))
    with open(os.path.join(folder, stem + ".flatpak.sha256"), "w") as out:
        out.write(f"{digest}  {stem}.flatpak\n")
    still = []
    for page, called in FOR_TESTERS.items():
        text = open(os.path.join(PAGES, page)).read()
        with open(os.path.join(folder, called), "w") as out:
            out.write(for_folder(text))
        still += [f"{called}: {' '.join(place.split())}" for place in OPEN.findall(text)] if not page.startswith("..") else []
    print(f"{folder}: {stem}.flatpak, its sum, and {len(FOR_TESTERS)} pages.")
    if still:
        with open(os.path.join(folder, "NOT-READY.txt"), "w") as out:
            out.write("This folder is not ready to be given to a tester. These places in its pages are still to be filled in:\n\n" + "\n".join(still)
                      + "\n\nFill them in in docs/tester/ of the repository, not here. Then make the folder anew with tools/kit.py make: in a new folder, or after this one is removed.\n")
        print(f"NOT READY TO HAND OUT: {len(still)} places are still to fill in. They are listed in NOT-READY.txt in the folder.")
