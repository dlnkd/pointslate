# Version 0.1.3 · Evidence

2026-12-28. `PointSlate-0.1.3-daf7628.flatpak`, of commit `daf7628`, SHA-256 `037c891b1141fb623bb7ab6b254a0d6a0cc747b1a18a3f6b4f3c5fe1c1a16be9`. `check.sh` passes for it, on a PC and in the container.

What is new since 0.1.2: the permission for the keyboard can be kept for the next start.

- The window that explains the permission has a box for it, "Don't ask again at the next start". It is off unless the user ticks it.
- What the desktop gives for it is in the state folder, in `permission`, which only the user can read. It isn't in the log.
- The next start uses it: no window and no question.
- "Forget permission" in the editing window deletes it. The permission in use lasts until PointSlate ends.
- If the desktop doesn't know it any more, the desktop asks at the start. A no there deletes it.

Tried with this file on Kubuntu 26.04 with Plasma 6.6, in the test VM, with simulated input:

| Check | Passed |
|---|---|
| P25, remember and forget: the new option | 24 of 24 |
| P25, all other parts | 204 of 204 |
| P10, all parts: access given, denied, ended and missing | 42 of 42 |
| P12, all parts | 26 of 26 |
| P20a: text, small, order | 27 of 27 |
| P23, from the published 0.1.2 to this file and back: first, update, newer, twice | 46 of 46 |
| P11: scales, restart, rotate, held, files, smaller | 72 of 72 |
| P02, all parts | 39 of 39 |
| P18, all parts but failing | 67 of 67 |
| P24: fresh, minute, tasks, pictures | 20 of 20 |

P10's "denied" and P20a's "order" failed at first, because the window has one more stop for the Tab key now. They passed once the checks knew it. P11's unplug and plugged, P18's failing, P23's offline and P24's follow need an administrator's password in this VM, so they say nothing about this file.

- After Plasma's part of the portal, the portal itself and the permission store were all restarted, the next start still had the permission.
- Plasma 6.6 remembers the permission even if the box in its own question is off. So PointSlate only asks for that if its own box is ticked.

On a real PC with Plasma 6.8, its user found that the permission was still there after the computer was restarted.

Not tried with this file: a start with more than one keyboard layout and a remembered permission, Fedora KDE, touch, and waking from sleep.
