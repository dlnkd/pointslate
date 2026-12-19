#!/usr/bin/env bash
# Runs a command in a container that has everything the build needs, for computers without Rust or a new enough GTK.
# The first time, it makes the container image. Usage: tools/in-container.sh ./check.sh
set -euo pipefail
cd "$(dirname "$0")/.."
engine=$(command -v podman || command -v docker)
want=$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)
image=pointslate-build:$want
if ! "$engine" image inspect "$image" >/dev/null 2>&1; then
  "$engine" build -t "$image" - <<EOF
FROM docker.io/library/rust:$want-slim
RUN apt-get -qq update && apt-get -qq install -y --no-install-recommends libgtk-4-dev libgtk4-layer-shell-dev python3-jsonschema && rustup component add clippy rustfmt
EOF
fi
# In rootless Podman, root is the user outside. In Docker it isn't, and the files would belong to root.
user=(); [[ $engine == *podman ]] || user=(--user "$(id -u):$(id -g)")
# The downloaded crates stay in target, and so does what is built, apart from that of a build without a container.
exec "$engine" run --rm "${user[@]}" --security-opt label=disable -e HOME=/tmp -e CARGO_HOME=/src/target/container/cargo \
  -e CARGO_TARGET_DIR=/src/target/container -v "$PWD:/src" -w /src "$image" "$@"
