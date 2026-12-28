# PointSlate · Where it stands and what comes next

PointSlate is a floating slate of shortcut buttons for KDE Plasma 6 on Wayland. This page says what is done, what isn't, and what was decided on the way. The records of the tasks are in [docs/evidence/](docs/evidence/README.md). The project's first plan isn't part of the current files: it was written before the design changed.

## Done

- **The program:** slates, the editing window, the tray icon, shortcuts through the desktop's portal, media buttons, import and export, and updates that keep what is saved.
- **The design of 2026-12-27.** A slate is only its buttons ([record](docs/evidence/Redesign-2026-12.md)). It took the place of a panel with a header, which had to be armed before it sent anything. The code, its log and its files still say panel.
- **A real PC:** a real mouse, and a real monitor that was unplugged ([record](docs/evidence/P16a.md)).
- **One Flatpak,** built in a clean container ([how to install it](docs/install.md)).

## Not done, or not known

- **Nobody but its author has used PointSlate.** What the records say about first use rests on checks. That is why the first public version is a beta.
- **Touch** has only been tried with a simulated touchscreen. It is promised once a real one has passed the tests T01 and T02: 25 taps each, by which every shortcut arrives exactly once.
- **Waking from sleep, a full disk and a session without internet** were checked with builds before the design of 2026-12-27, and not since. [The record](docs/evidence/Redesign-2026-12.md) lists every check that wasn't repeated.
- **Fedora KDE** wasn't repeated with this design either. The [support matrix](docs/support-matrix.md) says what was tried where.

## Version 1.0.0

It comes when other people have used PointSlate on their own computers, what they found is fixed, and the checks above have run on the build that is released.

## Scope

- **In:** up to 12 slates of up to 100 buttons; any of Ctrl, Alt, Shift and Meta with a key; play or pause, next and previous for media players; a button that drags the slate; import and export of slates.
- **Out:** scripts, macros, plugins, access to the clipboard, X11, and desktops other than KDE Plasma.
- **Free,** with every feature, no account and no network.

## For whoever works on it

- Run `./check.sh` before every commit. [README.md](README.md) says how to build.
- `tools/vm/` drives a test VM. Each file says at its top what it needs. Never point it at a desktop that somebody is using: it presses keys and moves the pointer.
- `tools/record-env.sh` prints the details of a desktop that a test record needs, without names.
- PointSlate is not [PointKeys](https://github.com/dlnkd/pointkeys), the on-screen keyboard. It has its own app ID, `com.dlnkd.PointSlate`, and leaves the desktop's virtual keyboard alone.
