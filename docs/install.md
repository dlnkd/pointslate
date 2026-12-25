# Installing PointSlate

PointSlate comes as one file, a Flatpak bundle. It is the whole program: there is no other edition, nothing to unlock,
and nothing that it fetches later.

## What it needs

- **A 64-bit Intel or AMD processor** (x86-64). There is no file for ARM.
- **KDE Plasma 6 in a Wayland session.** Tried on Fedora KDE 45 with Plasma 6.8, and an earlier build on Kubuntu 26.04
  with Plasma 6.6. `echo $XDG_SESSION_TYPE` in a terminal says `wayland` there.
- **Flatpak.** Fedora KDE has it. On Kubuntu: `sudo apt install flatpak`. That is the only step that needs an
  administrator, and it is for Flatpak, not for PointSlate. The desktop's menu there only learns of Flatpak's programs
  at the next login, and whether it shows PointSlate after one hasn't been tried. `flatpak run com.dlnkd.PointSlate` in
  a terminal starts it either way.
- **The GNOME Platform runtime, version 51,** which has GTK. Flatpak installs it from Flathub with PointSlate, once for
  all programs that use it.
- **The internet, to install.** Flatpak asks Flathub about the runtime each time the file is installed, also when the
  runtime is there already. Without the internet it ends with "Can't load dependent file
  https://dl.flathub.org/repo/flathub.flatpakrepo", and nothing is installed. For that, see "Without the internet"
  below. PointSlate itself never uses a network.

| | Download | On disk |
|---|---|---|
| PointSlate | 1.4 MB | 6.8 MB, of which 2 MB are the license texts of what it is built from |
| The runtime, if no other program has brought it yet | about 600 MB | about 1.7 GB, with the graphics drivers and codecs that Flatpak adds to it |

Measured on Fedora KDE 45 on 2026-12-24, for a user who had nothing of Flatpak. Before it starts, Flatpak lists larger
numbers, such as "< 435.0 MB" for the runtime: those are upper limits, and they add up to more than it fetches.

## Install

The file's SHA-256 is next to it. Compare first:

    sha256sum PointSlate-<version>-<commit>.flatpak

Then:

    flatpak install --user PointSlate-<version>-<commit>.flatpak

That is for this user only, without a password. Flatpak asks three things: whether it may add Flathub as the place for
the runtime, whether to install that runtime, and whether to go on with what it lists. Enter says yes to each. Someone
who has Flathub and the runtime already is only asked the last of the three.

Start PointSlate from the desktop's menu, or with `flatpak run com.dlnkd.PointSlate`.

### Without the internet

When the runtime is there already, the file installs without the internet if Flatpak is told not to look for the
runtime:

    flatpak install --user --no-deps PointSlate-<version>-<commit>.flatpak

That also installs PointSlate where the runtime is missing. Flatpak can't start it then, and says "runtime/org.gnome.Platform/x86_64/51
not installed".

## What it may do

Flatpak keeps PointSlate in a sandbox. These are all of its permissions:

| Permission | What for |
|---|---|
| `--socket=wayland` | Its panel and its windows on the screen |
| `--talk-name=org.mpris.MediaPlayer2.*` | To ask a media player to play, pause or change the track, for the media buttons |

- **No network.** It has no way to reach one: in its sandbox there is no network device but the computer's own
  loopback.
- **No files of yours.** It keeps its own settings in its own folder. To import or export a panel, the desktop's
  window for choosing a file opens, and PointSlate gets that one file.
- **The keyboard, only after you say yes.** To press shortcuts for you, PointSlate asks the desktop, and the desktop
  asks you. Plasma calls its question "Remote Control Requested" and speaks of moving the pointer and typing
  keystrokes: it says that whatever a program asks for. PointSlate asks for the keyboard only. That permission ends
  when you quit PointSlate or end it in the desktop's tray. PointSlate doesn't change the keyboard's layouts or
  settings.
- **Nothing in the background.** It doesn't start with the session, and when you quit it, it is gone. While it runs,
  Plasma can show its icon in the system tray, where it lists programs that run without an ordinary window: the
  panel isn't one. A click there does what starting PointSlate again does, and the menu there ends it.

## Where it keeps things

| | |
|---|---|
| Your panels | `~/.var/app/com.dlnkd.PointSlate/config/pointslate/panels.json`, and the ones from before the last save in `panels.backup.json` next to it |
| Where the panel is, and how large | `~/.var/app/com.dlnkd.PointSlate/.local/state/pointslate/placement.json` |

## Where it can't run

- **A session without Wayland.** PointSlate can't show anything there. A notification from the desktop says so:
  "PointSlate can't start here. It needs a Wayland session with KDE Plasma 6."
- **Other desktops.** Only KDE Plasma 6 is supported, and no other desktop has been tried. Where a desktop gives a
  panel no way to float above other windows without taking the keyboard, PointSlate starts as an ordinary window that
  says "Preview only", and why: panels can be edited and tried there, and nothing is sent to other programs. Where a
  desktop does, PointSlate floats, and offers shortcuts if that desktop can be asked for the keyboard in the same way
  as Plasma. What happens then isn't known.

## A newer build, or an older one

PointSlate doesn't update itself: a newer build is a newer file, installed over this one. Your panels stay. See
[Updating PointSlate, and going back](update.md).

## Remove

    flatpak uninstall --user com.dlnkd.PointSlate

Your panels stay in `~/.var/app/com.dlnkd.PointSlate`. To remove them too, add `--delete-data`, or delete that folder.
With `--delete-data` Flatpak asks whether to delete the data, and wants a `y` there: after Enter alone it asks again.
The runtime stays for other programs. `flatpak uninstall --user --unused` removes it if nothing else needs it.
