#!/usr/bin/env bash
# Builds the unit tests for Windows, and puts them on a CD image for a virtual machine: target/windows/tests.iso. There,
# start run.cmd from it. The results come out of the machine's first serial port, and end with "TESTED".
set -euo pipefail
cd "$(dirname "$0")/../.."
[[ ${1:-} == --inside ]] || exec tools/windows/in-container.sh tools/windows/tests.sh --inside
[[ -d target/windows/dist/PointSlate/bin ]] || { echo "Run tools/windows/build.sh first: the tests need the libraries." >&2; exit 1; }
out=target/windows/tests
# The tests look for the format's files where their source was built, which is /src on the drive that they run on.
rm -rf "$out"
mkdir -p "$out/t" "$out/src/docs" "$out/src/crates/pointslate-core"
cp target/windows/dist/PointSlate/bin/*.dll "$out/t/"
cp -r docs/format "$out/src/docs/"
touch "$out/src/crates/pointslate-core/here"
cargo test --workspace --locked --no-run --message-format=json 2>/dev/null |
  python3 -c 'import json, sys
for line in sys.stdin:
    told = json.loads(line)
    if told.get("executable") and told["profile"]["test"]: print(told["executable"])' | sort -u |
  while read -r file; do name=${file##*/}; cp "$file" "$out/t/${name%-*}.exe"; done
printf '%s\r\n' '@echo off' 'xcopy /e /q /y /i "%~dp0t" "%temp%\pointslate-tests" >nul' 'xcopy /e /q /y /i "%~dp0src" "%systemdrive%\src" >nul' \
  'cd /d "%temp%\pointslate-tests"' 'for %%f in (*.exe) do %%f <nul >%%f.txt 2>&1' 'findstr "result: FAILED panicked" *.txt >com1' 'echo TESTED >com1' >"$out/run.cmd"
xorriso -as mkisofs -quiet -J -R -V TESTS -o "$out-$(date +%H%M%S).iso" "$out"
ls "$out/t" | grep exe
