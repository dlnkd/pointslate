#!/usr/bin/env bash
# Builds PointSlate's Flatpak on a clean runner: a new Fedora container that gets Flatpak, its builder and Git, and
# nothing else. What is built is the last commit, or this folder as it is where it isn't a Git checkout of its own.
# Everything the build uses is named in packaging/: the runtime and its SDK from Flathub, gtk4-layer-shell by its
# commit, and the crates by their checksums. The program itself is built without the network.
#
# Usage: tools/build-flatpak.sh [--test] [folder for the result]     (default: target/flatpak-release)
# The result is PointSlate-<version>-<commit>.flatpak, a file to install with "flatpak install --user", and its
# SHA-256. The version is the one in Cargo.toml, and the commit is the first seven characters of its id. The program
# itself is told the commit's id, twelve characters of it, and says both when asked with --version: so every file can
# be held against what the installed program says. Outside a Git checkout, PS_COMMIT has to give that id.
# With --test it is a test build, and says so where a person meets it: the file is PointSlate-test-<version>-<commit>.flatpak, and
# the desktop's menu has "PointSlate (test build)". The program in it is the same as without.
#
# The container has to be privileged, because the builder makes sandboxes of its own inside it. With Podman and an
# ordinary user that gives it nothing that this user doesn't have, and this only runs so. With Docker it would be root
# on the computer: there, run this in a virtual machine that has Podman.
# PS_KEEP_SDK=<volume> keeps the downloaded runtime and SDK (about 2 GB) for the next time. That saves the download,
# and the SDK is then the one from the first time: for a file to pass on, build without it.
set -euo pipefail
unset CDPATH
# As root the container would be root on this computer too, whatever runs it.
[[ $(id -u) != 0 ]] || { echo "Run this as an ordinary user, not as root." >&2; exit 1; }
label=; folder=
for word in "$@"; do
  case $word in
    --test) label=test ;;
    -*) echo "Usage: tools/build-flatpak.sh [--test] [folder for the result]" >&2; exit 2 ;;
    *) [[ -z $folder ]] || { echo "Usage: tools/build-flatpak.sh [--test] [folder for the result]" >&2; exit 2; }; folder=$word ;;
  esac
done
# Where the result goes, from where this was started: made further down, once nothing stands in the way.
out=$(realpath -m -- "${folder:-$(dirname "$0")/../target/flatpak-release}")
cd "$(dirname "$0")/.."
engine=$(command -v podman) || { echo "This needs Podman, which runs the container without making it root on this computer." >&2; exit 1; }
src=$(mktemp -d -p "${TMPDIR:-/var/tmp}")
trap 'rm -rf "$src"' EXIT
# Only a checkout whose top is this folder: not one that this folder merely lies in. Git names it without the
# links that may be on the way to it.
if [[ $(git rev-parse --show-toplevel 2>/dev/null) == "$(pwd -P)" ]]; then
  id=$(git rev-parse --short=12 HEAD)
  git archive HEAD | tar -x -C "$src"
else
  id=${PS_COMMIT:?not a Git checkout: say which commit this is with PS_COMMIT}
  tar --exclude=./target -c . | tar -x -C "$src"
fi
# The version of what is built: of the copy, not of this folder as it may have been changed since.
version=$(sed -n '/^\[workspace\.package\]/,/^\[workspace\.dependencies\]/s/^version = "\(.*\)"$/\1/p' "$src/Cargo.toml")
[[ -n $version ]] || { echo "Cargo.toml has no version under [workspace.package]." >&2; exit 1; }
name=$version-${id:0:7}
if [[ -n $label ]]; then
  name=$label-$name
  entry=$src/packaging/com.dlnkd.PointSlate.desktop
  sed -i 's/^Name=PointSlate$/Name=PointSlate (test build)/' "$entry"
  grep -qx 'Name=PointSlate (test build)' "$entry" || { echo "The desktop entry has no line \"Name=PointSlate\" to put the label on." >&2; exit 1; }
fi
# The container is given folders as "here:there".
[[ $out != *:* ]] || { echo "The folder for the result can't have a colon in its path: $out" >&2; exit 1; }
# They become part of a file's name and of the program, and go into the container as they are.
for word in "$id" "$name"; do
  [[ $word =~ ^[A-Za-z0-9._-]+$ ]] || { echo "\"$word\" can't name a build: letters, digits, dots, dashes and underscores only." >&2; exit 1; }
done
# The program says which commit it is: the manifest reads that from here.
printf '%s\n' "$id" > "$src/packaging/build-id"
keep=(); [[ -z ${PS_KEEP_SDK:-} ]] || keep=(-v "$PS_KEEP_SDK:/var/lib/flatpak")
mkdir -p "$out"
"$engine" run --rm --init --privileged --security-opt label=disable "${keep[@]}" -e "name=$name" -e "id=$id" -e "version=$version" -v "$src:/src:ro" -v "$out:/out" registry.fedoraproject.org/fedora:45 sh -euc '
  dnf -y -q install flatpak flatpak-builder git-core >/out/setup.log 2>&1 || { tail -20 /out/setup.log; exit 1; }
  flatpak remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
  cp -r /src /build && cd /build
  echo "Building $name, version $version of commit $id, with $(flatpak-builder --version) on $(. /etc/os-release && echo "$PRETTY_NAME")"
  flatpak-builder --install-deps-from=flathub --disable-rofiles-fuse --force-clean --repo=/out/repo /build/app packaging/com.dlnkd.PointSlate.yml >/out/build.log 2>&1 || { tail -30 /out/build.log; exit 1; }
  # With where its runtime comes from, so that it can be installed by someone who has never set up Flathub.
  flatpak build-bundle --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo /out/repo "/out/PointSlate-$name.flatpak" com.dlnkd.PointSlate stable
  grep -m1 "^rustc " /out/build.log
'
cd "$out" && sha256sum "PointSlate-$name.flatpak" | tee "PointSlate-$name.flatpak.sha256" && ls -l "PointSlate-$name.flatpak"
