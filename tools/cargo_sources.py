#!/usr/bin/env python3
"""Writes packaging/cargo-sources.json from Cargo.lock: every crate that the build uses, with where it comes from and what
it has to be, byte for byte. The Flatpak is then built without the network, and from nothing that isn't on this list.

Usage: tools/cargo_sources.py            write the list anew
       tools/cargo_sources.py --check    only say whether the list is that of Cargo.lock, for check.sh
"""
import json
import os
import sys
import tomllib

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
LIST = os.path.join(ROOT, "packaging", "cargo-sources.json")
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
# What tells Cargo to take every crate from the folder that the list fills, and none from anywhere else.
CONFIG = '[source.crates-io]\nreplace-with = "vendored-sources"\n\n[source.vendored-sources]\ndirectory = "cargo/vendor"\n'


def sources():
    with open(os.path.join(ROOT, "Cargo.lock"), "rb") as lock:
        packages = tomllib.load(lock)["package"]
    out = []
    for package in sorted(packages, key=lambda p: (p["name"], p["version"])):
        # The workspace's own crates have no source: they are in the checkout.
        if "source" not in package:
            continue
        name, version = package["name"], package["version"]
        if package["source"] != REGISTRY:
            raise SystemExit(f"{name} {version} isn't from crates.io, and this list only knows crates from there: {package['source']}")
        checksum = package["checksum"]
        folder = f"cargo/vendor/{name}-{version}"
        out.append({"type": "archive", "archive-type": "tar-gzip", "url": f"https://static.crates.io/crates/{name}/{name}-{version}.crate", "sha256": checksum, "dest": folder})
        # Cargo wants the checksum of the archive next to what was in it.
        out.append({"type": "inline", "contents": json.dumps({"package": checksum, "files": {}}), "dest": folder, "dest-filename": ".cargo-checksum.json"})
    out.append({"type": "inline", "contents": CONFIG, "dest": "cargo", "dest-filename": "config.toml"})
    return json.dumps(out, indent=1) + "\n"


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["--check"]):
        raise SystemExit(__doc__)
    wanted = sources()
    if sys.argv[1:] == ["--check"]:
        have = open(LIST).read() if os.path.exists(LIST) else ""
        if have != wanted:
            raise SystemExit("packaging/cargo-sources.json isn't the list of Cargo.lock. Run tools/cargo_sources.py and commit the result.")
        print(f"The Flatpak's list of crates is that of Cargo.lock: {wanted.count('tar-gzip')} crates.")
    else:
        with open(LIST, "w") as out:
            out.write(wanted)
        print(f"Wrote {wanted.count('tar-gzip')} crates to packaging/cargo-sources.json.")
