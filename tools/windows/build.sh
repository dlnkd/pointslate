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
# The picture on the last page of the installer.
magick -size 164x314 xc:'#16243a' \( "$out/icon-256.png" -resize 96x96 \) -gravity center -geometry +0-40 -composite -type truecolor "BMP3:$out/side.bmp"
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

# What the licenses of all this ask to be passed on with it.
texts=$folder/licenses
python3 tools/licenses.py --windows "$(echo "$CARGO_HOME"/registry/src/*/)" "$texts" /usr/share/doc/rust
cp docs/third-party-windows.md "$texts/README.txt"
install -Dm644 packaging/lucide/LICENSE "$texts/lucide/LICENSE"
echo "The libraries next to the program, as Fedora builds them for Windows: file, package, version, license." >"$texts/LIBRARIES.txt"
for file in "$folder"/bin/*.dll; do
  name=${file##*/}
  read -r package release license < <(rpm -qf --qf '%{NAME} %{VERSION}-%{RELEASE} %{LICENSE}\n' "$root/bin/$name")
  echo "$name | $package | $release | $license" >>"$texts/LIBRARIES.txt"
  mkdir -p "$texts/$package"
  case $package in
    # These come without a file of their own for it.
    mingw64-bzip2) cp /usr/share/licenses/bzip2-libs/LICENSE "$texts/$package/" ;;
    mingw64-win-iconv) echo "win-iconv is in the public domain: https://github.com/win-iconv/win-iconv" >"$texts/$package/readme.txt" ;;
    mingw64-zlib) sed -n '1,/\*\//p' "$root/include/zlib.h" >"$texts/$package/zlib.h.txt" ;;
    *) cp -r "/usr/share/licenses/$package/." "$texts/$package/" ;;
  esac
  [[ -n $(ls "$texts/$package") ]] || { echo "No license text for $package" >&2; exit 1; }
done

makensis -V2 -DVERSION="$version" -DFROM="/src/$folder" -DICON="/src/$out/pointslate.ico" -DSIDE="/src/$out/side.bmp" -DOUT="/src/$dist/PointSlate-$version-setup.exe" packaging/windows/installer.nsi
if [[ " $* " == *" --cd "* ]]; then
  # A new name each time: a virtual machine that has one loaded owns it.
  xorriso -as mkisofs -quiet -J -R -V SLATE -o "$out/slate-$(date +%H%M%S).iso" "$dist"
fi
du -sh "$folder"
ls -l "$dist"
