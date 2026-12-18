#!/usr/bin/env bash
# Prints checksums of PointKeys' installed files and KWin's keyboard selection.
# PointSlate must never change them: run this before and after, and compare.
# The learned-word files are left out because they change whenever PointKeys is used.
set -euo pipefail
config=${XDG_CONFIG_HOME:-$HOME/.config}
data=${XDG_DATA_HOME:-$HOME/.local/share}
for f in "$HOME/.local/bin/pointkeys" "$data/applications/pointkeys.desktop" "$config/pointkeys/config" \
         "$data/pointkeys/words.txt" "$data/pointkeys/next.txt" /etc/udev/rules.d/70-pointkeys-uinput.rules; do
  if [[ -r $f ]]; then sum=$(sha256sum < "$f"); else sum=missing; fi
  printf '%-66s %s\n' "${sum%% *}" "${f/#$HOME/\~}"
done
method=$(kreadconfig6 --file kwinrc --group Wayland --key InputMethod)
printf 'KWin InputMethod: %s\n' "${method/#$HOME/\~}"
