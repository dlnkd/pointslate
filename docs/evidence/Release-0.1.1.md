# Version 0.1.1 · Evidence

2026-12-28. `PointSlate-0.1.1-b895609.flatpak`, of commit `b895609`, SHA-256 `4c1bfdfecc07ab5f7ccac53860864e8ec0c039a11eaba379776ce7037fee1e12`. `check.sh` passes for it.

What is new since 0.1.0: images that were tried and not kept leave the memory, moving the pointer over the slate does less, and with KDE's Breeze theme for GTK 4 the slate has no dark spots in its corners. The Flatpak doesn't use that theme and never had them.

Tried with this file on Kubuntu 26.04 with Plasma 6.6, in the test VM, with simulated input:

| Check | Passed |
|---|---|
| P23, from the published 0.1.0 to this file and back: update, twice, first, newer | 46 of 46 |
| P24, fresh | 6 of 6 |
| P24, minute and tasks | 12 of 12 |
| P25: corners, drag, resize, handle, right, send, tray, pictures, player, lock | 82 of 83 |
| P02, mouse | 17 of 17 |
| P18, valid and honest | 21 of 21 |

The one that failed is in "handle": GTK wrote "Duplicate call to gdk_frame_timings_presented()" to the log. The published 0.1.0 writes that too, and everything that "handle" does worked.

Memory of the program's own (RssAnon), in MiB, with the editing window open and then after each of four images that were tried behind the slate, one after the other:

| Version | Open | 1 | 2 | 3 | 4 |
|---|---|---|---|---|---|
| 0.1.0 | 170 | 192 | 205 | 210 | 216 |
| 0.1.1 | 170 | 191 | 195 | 195 | 195 |

Not tried with this file: a real PC, Fedora KDE, touch, and waking from sleep. The app menu wasn't tried either, because the session in the VM began before Flatpak was installed there.
