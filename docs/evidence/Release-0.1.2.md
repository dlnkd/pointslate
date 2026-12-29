# Version 0.1.2 · Evidence

2026-12-28. `PointSlate-0.1.2-da7ac6f.flatpak`, of commit `da7ac6f`, SHA-256 `3e1674d88bad1a2f624f3a1d9609a1d798e532059c6a259e230b5222a550655a`. `check.sh` passes for it, on a PC and in the container.

What is new since 0.1.1:

- The slate comes back at exactly the size it was left at. The file with its place and size is of version 5, with the scale in tenths of a percent. Older files are still read. Older builds can't read the new one, and put the slate in its usual corner.
- A closed window leaves the memory. Each window's Close button owned the window that owns the button.
- What it took to read a photo goes back to the system: `MALLOC_MMAP_THRESHOLD_` in the manifest.

Tried with this file on Kubuntu 26.04 with Plasma 6.6, in the test VM, with simulated input:

| Check | Passed |
|---|---|
| P23, from the published 0.1.1 to this file and back: update, twice, first, newer | 46 of 46 |
| P24, fresh | 6 of 6 |
| P24, minute and tasks | 12 of 12 |
| P25: about, corners, drag, resize, handle, right, send, tray, pictures, player, lock | 91 of 91 |
| P25: photos, windows, smooth | 6 of 6 |
| P11: scales, smaller, files | 50 of 50 |
| P02, mouse | 17 of 17 |
| P18, valid and honest | 21 of 21 |

Memory of the program's own (RssAnon), in MiB:

| | 0.1.1 | 0.1.2 |
|---|---|---|
| Started | 11 | 11 |
| The editing window closed, for the first time | 18 | 18 |
| For the sixth time | 44 | 18 |

And after two photos of 24 megapixels each were chosen for the slate and a button, saved, and then changed for each other: 65 before the last of the three changes, 34 with it. That is with the two pictures on the slate.

Not tried with this file: a real PC, Fedora KDE, touch, and waking from sleep. The app menu wasn't tried either, because the session in the VM began before Flatpak was installed there.
