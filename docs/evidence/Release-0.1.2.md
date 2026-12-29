# Version 0.1.2 · Evidence

2026-12-28. `PointSlate-0.1.2-cc50d5a.flatpak`, of commit `cc50d5a`, SHA-256 `2d4534c90e883ad5a8c79908df9800be5164130b6ea9fb0f6b3d0fe760aa094f`. `check.sh` passes for it, on a PC and in the container.

What is new since 0.1.1:

- The slate comes back at exactly the size it was left at. The file with its place and size is of version 5, with the scale in tenths of a percent. Older files are still read. Older builds can't read the new one, and put the slate in its usual corner.
- A closed window leaves the memory. Each window's Close button owned the window that owns the button.
- What it took to read a photo goes back to the system: `MALLOC_MMAP_THRESHOLD_` in the manifest.
- A button's image is kept no larger than the button can show it: at 300%, on a screen at 200%.

Tried with this file on Kubuntu 26.04 with Plasma 6.6, in the test VM, with simulated input:

| Check | Passed |
|---|---|
| P23, from the published 0.1.1 to this file and back: update, twice, first, newer | 46 of 46 |
| P24, fresh | 6 of 6 |
| P24, minute and tasks | 12 of 12 |
| P25: windows, smooth, about, drag, corners, resize, handle, colors | 58 of 58 |
| P25: right, send, tray, pictures, through, wide, player, lock | 57 of 57 |
| P25: photos | 2 of 2 |
| P11: scales, smaller, files | 50 of 50 |
| P02, mouse | 17 of 17 |
| P18, valid and honest | 21 of 21 |

## Memory

These are the program's own data (RssAnon), in MiB. A system monitor shows more: it also counts the program's code, mostly GTK's, which was 36 MB on a real PC. That PC had 98 MB in all, of which 59 were data, with build `da7ac6f` of this version, three pictures on the slate, and after many changes of its size and five saves.

| | 0.1.1 | 0.1.2 |
|---|---|---|
| Started | 11 | 11 |
| The editing window closed, for the first time | 18 | 18 |
| For the sixth time | 44 | 18 |

With two photos of 24 megapixels each, chosen for the slate and a button, saved, and then changed for each other: 65 before the third change above, 34 with it, and 32 with the fourth.

Resizing a slate with text takes about 14 more, once. Cairo keeps the shapes of the letters for each size that they were drawn at, up to a limit, and has no way to let go of them. After seven more sizes it was the same, and it doesn't get less with time, or when the slate is hidden. A slate with next to no text took nothing more.

Not tried with this file: a real PC, Fedora KDE, touch, and waking from sleep. The app menu wasn't tried either, because the session in the VM began before Flatpak was installed there.
