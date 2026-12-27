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

The build of commit `9c469e3`, `PointSlate-test-0.1.0-9c469e3.flatpak`, SHA-256 `fd68af9d3d7e021c31df16f8964b4a68cf6f4c54db86ff7185b6546a965c8ef8`. `check.sh` passes for it. `tools/vm/p25.py` ran on Kubuntu 26.04 with Plasma 6.6, with simulated input. Not every part was repeated for the last commit, so the table says which build each one was last run with:

| Build | Parts, and how many checks passed in each: all of them |
|---|---|
| `9c469e3` | hand 6, drag 13, resize 16, handle 8 |
| `466d0b6` | narrow 3, pictures 6, ink 5, icons 5, steady 2, steady12 1, colors 8, edit 13, columns 4, record 11, right 8, wide 6; as the Flatpak: blank 10, noicon 4 |
| `e7a2f3d` | says 12, player 4 |
| `31c044e` | tray 15, send 8 |
| `7e67266` | over 8, many 3, through 6 |
| `ad98218` | lock 4 |

## What this did not show

- **T10 with a real monitor,** two screens at all, and a real touchscreen.
- **Fedora KDE.** The rounds ran on Kubuntu's Plasma 6.6, and dlnkd's PC has Plasma 6.8.4.
- **What a screen reader says** in the new editing window was only checked by names, not with Orca.
- **Waking from sleep.**

## The older checks

The checks of the tasks before (`tools/vm/p02.py` to `p24.py`) were written for the old design, and all of them needed changes. These are changed, and pass with the build `9c469e3`, as a plain build:

| Check | Passed |
|---|---|
| P02: mouse, editor, hidden, touch | 17, 8, 2, 12 |
| P03: covered, permission, exact, held, revoke, quit | 6, 13, 6, 5, 9, 5 |
| T01, with Firefox: 25 of 25 Ctrl+L and 5 of 5 Reopen tab, by mouse and by touch, each once | 7 |
| T02, T03, T04 | 12, 11, 8 |
| P05: T05, T06 | 8, 8 |
| P07: lock | 5 |
| P08: held, one, two, sticky, quick | 12, 12, 11, 5, 3 |

All input here is simulated, the touch too.

**Changed but not run:** P07's faults, killed, silent, sleep, suspend and switch, which need an administrator's password in this VM; P08's first; and P03's firefox.

**Not changed yet, so they fail at their first steps:** P06, P10 to P15, P17 to P19, P20a, P21 to P24. `tools/vm/p25.py` covers the new editing window, but not what these had about screens (P11), faults while saving (P15), players (P17), importing and exporting (P18, P19), keyboard-only use and large text (P20a), and installing and updating (P22 to P24).
