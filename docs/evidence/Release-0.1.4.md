# Version 0.1.4 · Evidence

2026-12-29, both of commit `579addd`. `check.sh` passes for it, on a PC and in the container.

| File | SHA-256 |
|---|---|
| `PointSlate-0.1.4-579addd.flatpak` | `a4782ccb697412c09f96b7f4721781d398f20448c43c176ac6747263183dee73` |
| `PointSlate-0.1.4-setup.exe` | `4dc9328c9c93740af0df3058b5a5ce7fb2f00d37e3f99e341df19f49299f38fd` |

What is new since 0.1.3:

- The button under the mouse has a ring and a lighter color.
- A slate that is dragged within 10 pixels of an edge of another program's window goes to it, if that edge can be seen.

KWin doesn't show its list of windows to a program in a sandbox. So when a drag begins, PointSlate gives KWin a small script that answers with places and sizes, in 3 to 5 milliseconds, and takes it out again. The Flatpak may only do that with `--talk-name=org.kde.KWin`. That isn't in the package, because it also allows to move and close windows and to read their titles.

## The Flatpak

Tried on Fedora KDE 45 with Plasma 6.8.4, in the test VM, with simulated input, on one screen of 1280x800 at 100%:

| Check | Passed |
|---|---|
| P26, all parts: the new things, with and without the permission | 34 of 34 |
| P25: drag, resize, over, hand, handle, right, send | 68 of 68 |
| P10: states and contract | 16 of 16 |
| P23, from the published 0.1.3 to this file and back: update, newer, twice | 42 of 42 |

Six of P26 failed in the first run, because its first parts ran before the one that gives the permission. They passed once each part gives it itself.

A build before this one lit buttons with GTK's own `:hover`. P25 and P10 found that a button stayed lit when a held mouse had left it, and when it was dragged away from under the mouse. PointSlate now keeps track of that itself.

## The installer for Windows

The build of `1c2da2c`, which has the same program under the number 0.1.3, was tried in the Windows 11 VM, run from a CD image and not installed: the side of a window, its corner and its line, a real Explorer window, windows that are covered, minimized or hidden, the light under the mouse, and a click that sends its shortcut. All passed. The installer itself was not run. What is in it was compared with the folder that was built, and is the same.

## Not tried

Several screens, scales other than 100%, Kubuntu with Plasma 6.6, touch, waking from sleep, and the other parts of the older checks.
