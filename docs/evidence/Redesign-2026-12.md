# Redesign of 2026-12-27 · Evidence

Result: **built, checked in the test VM, and in use by dlnkd on a real PC.** This is not a task of the plan. It started while dlnkd tried the build for P16a, and went on in rounds: each was built, checked, tried and changed again.

![A slate of six buttons in the corner of the screen, over a browser](../site/panel.png)

## What changed

- **A slate is only its buttons.** No header, name, status or line of text. What was a panel is a slate wherever the user reads it.
- **It is dragged by any place that isn't a button,** pulled at a corner to make it larger or smaller with everything on it, and as large as its buttons need. The space around the buttons is a setting. A button can be one that drags the slate.
- **No arming.** The first press asks for the keyboard. After that the buttons work, except while the screen is locked or a window of PointSlate's is open.
- **Messages** are next to the slate, only when a press didn't do what the button says, and go away by themselves.
- **The tray icon** hides and shows the slate. Its menu has the slates, Edit slates and Quit.
- **One editing window** for every slate. A right click on a button opens it with that button selected. It can be resized, and keeps its size.
- **Shortcuts** can be any of Ctrl, Alt, Shift and Meta with a key, and can be recorded.
- **Looks:** the user's own colors, which can be saved; images behind buttons and slates, with an opacity; dark or light text; hidden shortcut text; buttons of any width; 232 more icons, from Lucide; or no icon. A button that can't act keeps its look, with a dashed outline.
- **The pointer** is an open hand where the slate can be dragged, a closed one while it is, and arrows at the corners that can be pulled.
- **The program's icon** is a slate of three buttons.
- **The file format** has versions 3, 4 and 5 for this. A slate is written in the oldest version that can hold it. [update.md](../update.md) has what each one is for.
- **One more permission for the package:** talking to `org.kde.StatusNotifierWatcher`, for the tray icon.

## Checks

The build of commit `0e0943b`, `PointSlate-test-0.1.0-0e0943b.flatpak`, SHA-256 `0e1e5df541065a318a1efcf172dae89a43e4a213eb6b847bfee82a6d3c886c39`. It differs from `d8ead2a` only in how the keyboard goes through the list of icons. `check.sh` passes for it. `tools/vm/p25.py` ran on Kubuntu 26.04 with Plasma 6.6, with simulated input. Not every part was repeated for the last commit, so the table says which build each one was last run with:

| Build | Parts, and how many checks passed in each: all of them |
|---|---|
| `0e0943b`, as the Flatpak | icons 5 |
| `d8ead2a`, as the Flatpak | hand 6, drag 13, resize 16, tray 15, send 8, says 12, player 4, over 8, many 3, through 6, lock 4, edit 13 |
| `9c469e3` | handle 8 |
| `466d0b6` | narrow 3, pictures 6, ink 5, steady 2, steady12 1, colors 8, columns 4, record 11, right 8, wide 6; as the Flatpak: blank 10, noicon 4 |

## What this did not show

- **A real touchscreen.** T10 with a real monitor and two screens passed on 2026-12-28: [P16a](P16a.md).
- **Fedora KDE.** The rounds ran on Kubuntu's Plasma 6.6, and dlnkd's PC has Plasma 6.8.4.
- **A first install by somebody who never used Flatpak,** and an install without the internet: both need an administrator's password in this VM. [P24's record](P24.md) has the first for the build before the redesign.
- **Waking from sleep.**

## The older checks

The checks of the tasks before (`tools/vm/p02.py` to `p24.py`) were written for the old design. All of them are changed now. They ran on Kubuntu with Plasma 6.6, and all input is simulated, the touch too. Most ran on plain builds between `9c469e3` and `d8ead2a`; P22 to P24 on the Flatpak of `d8ead2a`.

| Check | Passed |
|---|---|
| P02: mouse, editor, hidden, touch | 17, 8, 2, 12 |
| P03: covered, permission, exact, held, revoke, quit | 6, 13, 6, 5, 9, 5 |
| T01, with Firefox: 25 of 25 Ctrl+L and 5 of 5 Reopen tab, by mouse and by touch, each once | 7 |
| T02, T03, T04 | 12, 11, 8 |
| P05: T05, T06 | 8, 8 |
| P06: compare, early, start, held, last, firefox, idle | 13, 3, 9, 12, 3, 4, 9 |
| P07: lock | 5 |
| P08: held, one, two, sticky, quick | 12, 12, 11, 5, 3 |
| P10: contract, states, layouts, media, denied, portal, crash | 3, 13, 6, 3, 8, 6, 3 |
| P11: scales, restart, rotate, held, files, smaller | 37, 10, 6, 6, 9, 4 |
| P12: first, again, support, window | 8, 6, 12, 6 |
| P13: isolation, cancel, save, controls | 8, 8, 10, 9 |
| P14: steps, pointer, keyboard, add, panel | 12, 7, 8, 4, 10 |
| P15: restart, conflict, unreadable, unopened, quitting | 10, 8, 17, 5, 5 |
| P17: none, one, two, leaves, handover, cannot, slow, real | 7, 20, 21, 20, 12, 13, 8, 7 |
| P18: valid, honest, reject, reject2, cancel, limit | 15, 6, 25, 19, 3, 1 |
| P19: examples, edited, state, replace, cancel, locked | 14, 7, 9, 6, 2, 2 |
| P20a: keys, lists, order, order2, icons, reader, reader2, text, small, contrast, motion, touch, still, sizes, dark, light | 16, 12, 9, 1, 11, 17, 12, 13, 5, 3, 4, 9, 6, 5, 3, 3 |
| P21: first, switch, hold, change, delete, limit, editor, conflict | 3, 7, 4, 12, 5, 7, 5, 4 |
| P22: session, keyboard | 8, 5 |
| P23: first, update, newer, twice | 4, 23, 12, 7 |
| P24: kit, minute, tasks, pictures | 9, 7, 6, 2 |

P23's update is between two builds of the new design, `466d0b6` and `d8ead2a`. Its new part, first, starts with files in the form from before the design.

**Changed but not run:**

- These need an administrator's password in this VM: P07's faults, killed, silent, sleep, suspend and switch; P11's unplug and plugged; P15's disk; P18's, P21's failing; P19's full and draft; P22's clean and offline; P23's offline; P24's follow.
- P06's switch and list need Plasma 6.7 or later, which tells programs about layouts.
- P08's first, P03's firefox, and P22's artifact, which is about a build from a clean runner.

**Gone:** P22's tray and P20a's plain. The tray icon is PointSlate's own now, and `p25.py` has its checks. In the ordinary window of an X11 session the slate has no buttons of its own left to reach with the keyboard.

## What the older checks found

Four mistakes in PointSlate, all corrected in `d8ead2a`:

- **A key held while access was granted stopped every button** on Plasma 6.6, which doesn't tell programs when it comes up again.
- **With one keyboard layout that isn't Latin,** such as Russian, PointSlate asked which layout was in use, though there was only one.
- **The Shift box was read as "S_hift"** by a screen reader.
- **When a slate from a file was shown,** the keyboard was on nothing useful, not in the name.

And one in `0e0943b`:

- **Tab stopped at every icon,** all 245 of them, before it got to Close and Save slate. The list is one stop now, on the chosen icon. The arrow keys, Home and End go through it, and Space chooses. P20a's order2 and icons ran on this build's Flatpak, and its keys, small, still, touch and reader, and P14's keyboard, on the same program as a plain build.

Not corrected:

- **Orca 50.2, which Kubuntu 26.04 has, cuts some messages short** to read where the keyboard went: "Moved to…", "… was removed" and "The last change was taken back.". Orca 51.2 let them finish in P20a's test of the old design.
