# Installing PointSlate

This is about Linux. For Windows 11, see [PointSlate on Windows](windows.md).

PointSlate comes as one file, a Flatpak bundle. It is the whole program: there is no other edition, nothing to unlock,
and nothing that it fetches later.

## What it needs

- **A 64-bit Intel or AMD processor** (x86-64). There is no file for ARM.
- **KDE Plasma 6 in a Wayland session.** The current design was checked on Kubuntu 26.04 with
  Plasma 6.6, and is used with Plasma 6.8. `echo $XDG_SESSION_TYPE` in a terminal says `wayland` there.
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
| PointSlate | 1.5 MB | 7.6 MB, of which 2 MB are the license texts of what it is built from |
| The runtime, if no other program has brought it yet | about 600 MB | about 1.7 GB, with the graphics drivers and codecs that Flatpak adds to it |

The runtime was measured on Fedora KDE 45 on 2026-12-24, for a user who had nothing of Flatpak. Before it starts, Flatpak lists larger
numbers, such as "< 435.0 MB" for the runtime: those are upper limits, and they add up to more than it fetches.

## Install

The file's SHA-256 is next to it. Compare first:

    sha256sum PointSlate-<version>-<commit>.flatpak

Then:

    flatpak install --user PointSlate-<version>-<commit>.flatpak

That is for this user only, without a password. Flatpak asks up to three things. Enter says yes to each:

1. `Configure this as new remote 'flathub' [Y/n]:` only comes if you don't have Flathub yet. The runtime comes from
   there.
2. `Do you want to install it? [Y/n]:` is about that runtime, if you don't have it.
3. `Proceed with these changes to the user installation? [Y/n]:` comes after a list of what will be fetched.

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
| `--socket=wayland` | The slate and its windows on the screen |
| `--talk-name=org.mpris.MediaPlayer2.*` | To ask a media player to play, pause or change the track, for the media buttons |
| `--talk-name=org.kde.StatusNotifierWatcher` | Its icon in the desktop's tray |

- **One more, only if you add it:** `--talk-name=org.kde.KWin` lets the slate stop at the edges of other programs'
  windows. [The guide](guide.md#if-you-want-it-to-stop-at-the-edges-of-windows) says how, and what else it allows.
- **No network.** It has no way to reach one: in its sandbox there is no network device but the computer's own
  loopback.
- **No files of yours.** It keeps its own settings in its own folder. To import or export a slate, or to choose an
  image for one, the desktop's window for choosing a file opens, and PointSlate gets that one file.
- **The keyboard, only after you say yes.** To press shortcuts for you, PointSlate asks the desktop, and the desktop
  asks you. Plasma calls its question "Remote Control Requested" and speaks of moving the pointer and typing
  keystrokes: it says that whatever a program asks for. PointSlate asks for the keyboard only. That permission ends
  when you quit PointSlate or end it in the desktop's tray. If you tick "Don't ask again at the next start", the next
  start gets it without a question, until you press Forget permission in the editing window. PointSlate doesn't change the keyboard's layouts or
  settings.
- **Nothing in the background.** It doesn't start with the session, and when you quit it, it is gone. While it runs,
  its icon is in the system tray, perhaps behind the tray's arrow. A click there hides the slate or shows it again. The
  menu there has your slates, the editing window, About and Quit.

## Where it keeps things

| | |
|---|---|
| Your slates | `~/.var/app/com.dlnkd.PointSlate/config/pointslate/panels.json`, and the ones from before the last save in `panels.backup.json` next to it |
| The images that you chose for slates and buttons | Copies in `config/pointslate/images/` in the same folder. The ones that no slate uses any more are removed. |
| The colors that you saved | `config/pointslate/colors.json` in the same folder |
| Where the slate is, how large, and the space around its buttons | `~/.var/app/com.dlnkd.PointSlate/.local/state/pointslate/placement.json` |
| The size that you gave the editing window | `window-size` next to that |

## Where it can't run

- **A session without Wayland.** PointSlate can't show anything there. A notification from the desktop says so:
  "PointSlate can't start here. It needs a Wayland session with KDE Plasma 6."
- **Other desktops.** Only KDE Plasma 6 is supported, and no other desktop has been tried. Where a desktop gives a
  slate no way to float above other windows without taking the keyboard, PointSlate starts as an ordinary window that
  is called "Preview only": slates can be edited there, and nothing is sent to other programs. Where a
  desktop does, PointSlate floats, and offers shortcuts if that desktop can be asked for the keyboard in the same way
  as Plasma. What happens then isn't known.

## A newer build, or an older one

PointSlate doesn't update itself: a newer build is a newer file, installed over this one. Your slates stay. See
[Updating PointSlate, and going back](update.md).

## Remove

    flatpak uninstall --user com.dlnkd.PointSlate

Your slates stay in `~/.var/app/com.dlnkd.PointSlate`. To remove them too, add `--delete-data`, or delete that folder.
With `--delete-data` Flatpak asks whether to delete the data, and wants a `y` there: after Enter alone it asks again.
The runtime stays for other programs. `flatpak uninstall --user --unused` removes it if nothing else needs it.
