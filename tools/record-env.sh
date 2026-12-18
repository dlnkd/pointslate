#!/usr/bin/env bash
# Prints the desktop details each test record needs (see docs/kit/delivery/Release-Tests.md).
# Leaves out host names, user names, serial numbers and device names.
set -uo pipefail
row() { printf '| %s | %s |\n' "$1" "${2:-unknown}"; }
pkg() {
  if rpm -q "$1" >/dev/null 2>&1; then rpm -q --qf '%{VERSION}-%{RELEASE}' "$1"
  else dpkg-query -W -f '${Version}' "$1" 2>/dev/null || echo "not installed"; fi
}
# One "WIDTHxHEIGHT at scale N" for each display that is switched on.
displays() {
  kscreen-doctor -o 2>/dev/null | sed 's/\x1b\[[0-9;]*m//g' | awk '
    $1 == "Output:" { on = 0 } $1 == "enabled" { on = 1 }
    on && $1 == "Geometry:" { size = $3 } on && $1 == "Scale:" { printf "%s%s at scale %s", sep, size, $2; sep = "; " }'
}
portal() { busctl --user get-property org.freedesktop.portal.Desktop /org/freedesktop/portal/desktop "org.freedesktop.portal.$1" "$2" 2>/dev/null | awk '{print $2}'; }
has_input() { for d in /dev/input/event*; do udevadm info -q property "$d" 2>/dev/null | grep -qx "$1=1" && { echo yes; return; }; done; echo no; }
echo "| Item | Value |"; echo "|---|---|"
row "Date" "$(date +%F)"
row "Distribution" "$(. /etc/os-release; echo "$PRETTY_NAME (${ID}, ${VERSION_ID:-rolling})")"
row "Kernel" "$(uname -r)"
row "Session" "${XDG_CURRENT_DESKTOP:-} on ${XDG_SESSION_TYPE:-}"
row "Plasma" "$(plasmashell --version 2>/dev/null | awk '{print $2}')"
row "KWin" "$(kwin_wayland --version 2>/dev/null | awk '{print $2}')"
row "Portal frontend" "$(pkg xdg-desktop-portal)"
row "Portal KDE backend" "$(pkg xdg-desktop-portal-kde)"
row "RemoteDesktop portal" "version $(portal RemoteDesktop version), device types $(portal RemoteDesktop AvailableDeviceTypes) (1 keyboard, 2 pointer, 4 touch)"
row "GTK 4 runtime" "$(pkg gtk4)"
row "GTK 4 Layer Shell runtime" "$(pkg gtk4-layer-shell)"
row "Flatpak" "$(pkg flatpak)"
row "flatpak-builder" "$(pkg flatpak-builder)"
row "Rust" "$(rustc --version 2>/dev/null)"
row "Displays in use" "$(displays)"
row "Keyboard layouts" "$(kreadconfig6 --file kxkbrc --group Layout --key LayoutList --default us)"
row "Mouse present" "$(has_input ID_INPUT_MOUSE)"
row "Physical keyboard present" "$(has_input ID_INPUT_KEYBOARD)"
row "Touchscreen present" "$(has_input ID_INPUT_TOUCHSCREEN)"
