# Version 0.1.5 · Evidence

2026-12-29, both of commit `4ecc59d`. `check.sh` passes for it, on a PC and in the container.

| File | SHA-256 |
|---|---|
| `PointSlate-0.1.5-4ecc59d.flatpak` | `c6e954c614b9ba006165dfb80be4833489dcf1517aff9d9ff7f3c5f25f1719d5` |
| `PointSlate-0.1.5-setup.exe` | `102acc790cd2b2b437cbfc5d9dafdfa3960bbd5b39dd10e28abbce7a225a73f7` |

What is new since 0.1.4: a click with the middle mouse button hides the slate, anywhere on it. A button that is clicked so sends nothing. It does nothing while the slate is dragged or a button is held, and nothing if the mouse is let go somewhere else.

## The Flatpak

Tried on Fedora KDE 45 with Plasma 6.8.4, in the test VM, with simulated input, on one screen of 1280x800 at 100%:

| Check | Passed |
|---|---|
| P26, all parts: the middle button, windows' edges with and without the permission, and buttons under the mouse | 47 of 47 |
| P25: right, tray, drag, resize, over, hand, handle, send | 83 of 83 |
| P10: states and contract | 16 of 16 |
| P23, from the published 0.1.4 to this file and back: update, newer, twice | 42 of 42 |

## The installer for Windows

The program of this commit was tried in the Windows 11 VM, run from a CD image and not installed: 16 of 16. A middle click on a button, between two and on the edge hides the slate, and the window in front keeps the keyboard. Started again, the slate is back where it was, and a click sends its shortcut. In the first run one check failed, because the point of the picture that it looked at was under the mouse pointer.

The installer itself was not run. What is in it is the same as the folder that was built.

## Not tried

Several screens, scales other than 100%, Kubuntu with Plasma 6.6, touch, waking from sleep, windows' edges on Windows with this build, and the other parts of the older checks.
