# Version 0.1.1 · Evidence

2026-12-28. `PointSlate-0.1.1-8a8793c.flatpak`, of commit `8a8793c`, SHA-256 `548e3fe92d77c15f894b7abdb785e00b90fbcaaec111f078722dc53d74620855`. `check.sh` passes for it, on a PC and in the container. An earlier build of this version, `b895609`, was never published. It didn't have the first two changes below.

What is new since 0.1.0:

- Resizing is smooth, and leaves no memory behind. The Flatpak has no access to the graphics card, so GTK had one imitated by the processor. It now draws with cairo (`GSK_RENDERER=cairo` in the manifest). And the slate follows a pulled corner in tenths of a percent, not whole ones. The saved file still has whole percents, so that 0.1.0 can read it.
- About PointSlate, in the tray icon's menu.
- Images that were tried and not kept leave the memory, moving the pointer over the slate does less, and with KDE's Breeze theme for GTK 4 the slate has no dark spots in its corners. The Flatpak doesn't use that theme and never had them.

Tried with this file on Kubuntu 26.04 with Plasma 6.6, in the test VM, with simulated input:

| Check | Passed |
|---|---|
| P23, from the published 0.1.0 to this file and back: update, twice, first, newer | 46 of 46 |
| P24, fresh | 6 of 6 |
| P24, minute and tasks | 12 of 12 |
| P25: corners, drag, resize, handle, right, send, tray, pictures, player, lock | 83 of 83 |
| P25: smooth, about | 9 of 9 |
| P02, mouse | 17 of 17 |
| P18, valid and honest | 21 of 21 |

P23 was run three times. In the first two the wrong file was in place or installed at the start, which was a mistake in setting it up. The "scales" part of P11 passed 37 of 37 with a build of the same source outside Flatpak, drawing with cairo. A link in the About window opened the browser.

## Resizing

Memory of the program's own (RssAnon), in MiB, after each of twelve new sizes ("smooth" in P25). The imitated card had 32 threads here, as on a PC with that many: with the VM's own 4 and only two sizes in turn, it stayed at about 100.

| Drawn with | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| The imitated card, as before | 93 | 104 | 121 | 132 | 151 | 160 | 170 | 180 | 185 | 191 | 194 | 202 |
| cairo | 20 | 24 | 24 | 25 | 25 | 26 | 26 | 27 | 27 | 27 | 27 | 27 |

A corner pulled for a second, with large images behind the slate and a button:

| Build | New sizes shown | Time between two of them (median) | Processor time | Memory |
|---|---|---|---|---|
| `b895609` | 22 and 35 | 127 and 85 ms | 2.5 s | 180 and 202 MiB |
| `8a8793c` | 85 and 90 | 26 ms | 1.4 s | 47 and 48 MiB |

On a real PC with KDE Plasma this file was installed over the earlier build and used, and resizing is smooth there. The rest of the checks were not run on that PC.

Not tried with this file: Fedora KDE in the VM, touch, and waking from sleep. The app menu wasn't tried either, because the session in the VM began before Flatpak was installed there.
