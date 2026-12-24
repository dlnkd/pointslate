#!/usr/bin/env bash
# The build check: run it before every commit. Add --fresh to build a clean checkout of the last commit in a container
# with the pinned Rust instead, which shows that nothing depends on this machine.
set -euo pipefail
cd "$(dirname "$0")"
# Where rustup is installed, use it for every step: it follows the pin, and fetches that version if it is missing.
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
want=$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)

if [[ ${1:-} == --fresh ]]; then
  # Not in /tmp, which is often kept in memory: the build takes several gigabytes.
  dir=$(mktemp -d -p "${TMPDIR:-/var/tmp}")
  trap 'rm -rf "$dir"' EXIT
  git clone --quiet --no-local . "$dir/src"
  echo "Fresh checkout of $(git -C "$dir/src" log -1 --format='%h %s')"
  engine=$(command -v podman || command -v docker)
  "$engine" run --rm --security-opt label=disable -v "$dir/src:/src" -w /src "docker.io/library/rust:$want-slim" sh -euc '
    # With Docker, what is built here would belong to root, and could not be deleted afterwards.
    trap "chown -R $(stat -c %u:%g /src) /src" EXIT
    apt-get -qq update && apt-get -qq install -y --no-install-recommends libgtk-4-dev libgtk4-layer-shell-dev python3-jsonschema >/dev/null 2>&1
    echo "GTK $(pkg-config --modversion gtk4), GTK 4 Layer Shell $(pkg-config --modversion gtk4-layer-shell-0)"
    rustup component add clippy rustfmt >/dev/null 2>&1
    ./check.sh'
  exit
fi

have=$(rustc --version | awk '{print $2}')
if [[ $have != "$want" ]]; then
  echo "Rust $have is installed, but this project is pinned to $want (rust-toolchain.toml)." >&2
  echo "Run ./check.sh --fresh to use the pinned version, or update the pin and check again." >&2
  exit 1
fi
cargo fmt --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked --quiet --tests
cargo build --workspace --release --locked
# The list of crates that the Flatpak is built from is the one in Cargo.lock.
python3 tools/cargo_sources.py --check
# And so is the list of those crates with their licenses.
python3 tools/third_party.py --check
# Each crate in the program comes with a license text, or has one in packaging/licenses: the package passes them on.
python3 tools/licenses.py --check "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/
# The kit's checker for panel files, by itself and against PointSlate's.
if python3 -c 'import jsonschema' 2>/dev/null; then
  python3 -B docs/kit/spec/check_examples.py | tail -1
  python3 tools/compare_checkers.py
else
  echo "SKIPPED: the comparison with the kit's checker needs Python's jsonschema. --fresh includes it."
fi
echo "All checks passed with Rust $have."
