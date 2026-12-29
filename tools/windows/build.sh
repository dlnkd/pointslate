#!/usr/bin/env bash
# Builds PointSlate for Windows on Linux, in a container: a folder with the program and everything it needs, the
# installer, and with "--cd" a CD image of both for a virtual machine. The results are in target/windows/dist.
set -euo pipefail
cd "$(dirname "$0")/../.."
if [[ ${1:-} != --inside ]]; then
  # Which commit it is, and whether there is more in it.
  POINTSLATE_BUILD=$(git rev-parse --short HEAD)$([[ -z $(git status --porcelain) ]] || echo +)
  export POINTSLATE_BUILD
  exec tools/windows/in-container.sh tools/windows/build.sh --inside "$@"
fi
version=$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"/\1/p' Cargo.toml)
root=/usr/x86_64-w64-mingw32/sys-root/mingw
out=target/windows
dist=$out/dist
folder=$dist/PointSlate
rm -rf "$dist"
mkdir -p "$folder/bin" "$folder/share/glib-2.0"

# The icon and what Windows shows about the program.
for size in 16 20 24 32 40 48 64 256; do rsvg-convert -w $size -h $size packaging/com.dlnkd.PointSlate.svg -o "$out/icon-$size.png"; done
magick "$out"/icon-{16,20,24,32,40,48,64,256}.png "$out/pointslate.ico"
sed "s/@VERSION@/$version/g; s/@NUMBERS@/${version//./,},0/g" packaging/windows/pointslate.rc >"$out/pointslate.rc"
x86_64-w64-mingw32-windres -I packaging/windows -I "$out" "$out/pointslate.rc" "$out/pointslate-about.o"
cargo rustc --release --locked -p pointslate-app --bin pointslate -- -C "link-arg=/src/$out/pointslate-about.o"
cp "$out/x86_64-pc-windows-gnu/release/pointslate.exe" "$folder/bin/"
x86_64-w64-mingw32-strip "$folder/bin/pointslate.exe"

# Every library that it needs, and that those need. What isn't in the container comes with Windows.
todo=("$folder/bin/pointslate.exe")
while ((${#todo[@]})); do
  next=()
  for file in "${todo[@]}"; do
    while read -r name; do
      if [[ -e $root/bin/$name && ! -e $folder/bin/$name ]]; then
        cp "$root/bin/$name" "$folder/bin/"
        x86_64-w64-mingw32-strip --strip-unneeded "$folder/bin/$name"
        next+=("$folder/bin/$name")
      fi
    done < <(x86_64-w64-mingw32-objdump -p "$file" | sed -n 's/.*DLL Name: //p')
  done
  todo=("${next[@]}")
done
cp "$root/share/glib-2.0/schemas/gschemas.compiled" "$folder/share/glib-2.0/" 2>/dev/null || true
mkdir -p "$folder/share/glib-2.0/schemas"
cp "$root"/share/glib-2.0/schemas/org.gtk.gtk4.*.xml "$folder/share/glib-2.0/schemas/"
glib-compile-schemas "$folder/share/glib-2.0/schemas"
rm -f "$folder/share/glib-2.0/gschemas.compiled"
cp LICENSE "$folder/LICENSE.txt"
cp docs/third-party.md "$folder/THIRD-PARTY.txt"

if [[ -e packaging/windows/installer.nsi ]]; then
  makensis -V2 -DVERSION="$version" -DFROM="/src/$folder" -DICON="/src/$out/pointslate.ico" -DOUT="/src/$dist/PointSlate-$version-setup.exe" packaging/windows/installer.nsi
fi
if [[ " $* " == *" --cd "* ]]; then
  # A new name each time: a virtual machine that has one loaded owns it.
  xorriso -as mkisofs -quiet -J -R -V SLATE -o "$out/slate-$(date +%H%M%S).iso" "$dist"
fi
du -sh "$folder"
ls -l "$dist"
