#!/usr/bin/env bash
# Runs a command in a container that can build PointSlate for Windows. The first time, it makes the container image.
# Usage: tools/windows/in-container.sh cargo build --release
set -euo pipefail
cd "$(dirname "$0")/../.."
engine=$(command -v podman || command -v docker)
image=pointslate-windows-build
"$engine" image inspect "$image" >/dev/null 2>&1 || "$engine" build -t "$image" -f tools/windows/Containerfile tools/windows
user=(); [[ $engine == *podman ]] || user=(--user "$(id -u):$(id -g)")
exec "$engine" run --rm "${user[@]}" --security-opt label=disable -e HOME=/tmp -e CARGO_HOME=/src/target/windows/cargo -e CARGO_TARGET_DIR=/src/target/windows \
  -e CARGO_BUILD_TARGET=x86_64-pc-windows-gnu -e CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
  -e PKG_CONFIG=x86_64-w64-mingw32-pkg-config -e PKG_CONFIG_ALLOW_CROSS=1 -e POINTSLATE_BUILD="${POINTSLATE_BUILD:-}" \
  -v "$PWD:/src" -w /src "$image" "$@"
