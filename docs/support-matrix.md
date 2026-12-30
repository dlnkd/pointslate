# Support matrix

A working record. The first two tables were last updated 2026-12-18 with P08, package of commit `972a14f`. Evidence: [P08](evidence/P08.md), and [P07](evidence/P07.md) for sleep.

On 2026-12-24 the Fedora column was repeated with the package of P22, commit `1504c1b`, with the computer off the internet for everything but the install ([P22](evidence/P22.md)): every row but the one for faults and crashes, which is for the build without a package. Kubuntu was not.

On 2026-12-27 the program got another design ([record](evidence/Redesign-2026-12.md)). The two columns below are for builds before it. The build of commit `0e0943b` and those just before it were checked in the Kubuntu VM (Plasma 6.6) by `tools/vm/p25.py` and the changed checks of P02 to P24, and dlnkd uses `0e0943b` on the physical PC with Nobara 44 and Plasma 6.8.4, with a mouse. Fedora KDE wasn't repeated with it.

On 2026-12-29 the Flatpak of 0.1.4 was checked on Fedora KDE with Plasma 6.8.4, in part: dragging, resizing, buttons, stopping at windows, and the update from 0.1.3 and back ([record](evidence/Release-0.1.4.md)). The same was done for 0.1.5, with hiding by the middle mouse button and the update from 0.1.4 ([record](evidence/Release-0.1.5.md)).

**What may be promised now:** KDE Plasma on Wayland, with a **mouse**. The two systems of the first table have a complete record from installation to the first tap, for builds before the new design.

| | Fedora KDE 45, Plasma 6.8.4 | Kubuntu 26.04 LTS, Plasma 6.6.6 |
|---|---|---|
| Install the Flatpak | Pass | Pass, after installing Flatpak itself |
| Start from the app menu | Pass | Untested after a new login. Fails before it. |
| Panel floats and never takes the focus | Pass | Pass |
| Permission: allow, deny, end | Pass | Pass |
| Exact shortcuts, one layout | Pass | Pass |
| Exact shortcuts, several layouts | Pass | **Limited:** only those on the same keys in all layouts. The others are refused, with the reason. |
| Nothing is sent while a modifier is held | Pass | Pass |
| Sticky keys on | Pass | Pass |
| Nothing is sent while locked | Pass | Pass |
| Faults and crashes release all keys | Pass (plain build) | Untested |
| Sleep, text console | Untested: the VM's graphics don't survive sleep | Untested |
| Mouse, simulated | Pass | Pass |
| Touch, simulated | Pass | Pass |
| **Touch, real** | **Untested** | **Untested** |

## Other systems, partly tried

| System | Tried | Not tried |
|---|---|---|
| Nobara 44, Plasma 6.8.4, physical PC | The Flatpak of `e679289`, with a real mouse: T01 and T02 pass. Builds of the new design up to `466d0b6`, in daily use by dlnkd. `0e0943b`: T10 with a real monitor that is unplugged ([P16a](evidence/P16a.md)) | A real touchscreen, and the rest of the first table |
| openSUSE Tumbleweed, Plasma 6.8.4 | Plain build of P07: sleep, with and without a lock, and the console switch pass | Everything else |
| Arch Linux, Plasma 6.8.4 | Plain build of P02, the panel without shortcuts: pass | Everything else |

## Windows, a first beta

Tried on 2026-12-28 in one virtual machine with Windows 11, from the branch `windows`. See [PointSlate on Windows](windows.md).

| | Windows 11, virtual machine |
|---|---|
| Install, update while it runs, remove | Pass |
| Panel floats and never takes the focus, no taskbar button | Pass |
| Exact shortcuts, one layout | Pass |
| Nothing is sent while a modifier is held, or to an administrator's program | Pass |
| Drag, resize, edit, save, export, import, images | Pass |
| Stop at the edges of windows, and light up under the mouse, at 100% (2026-12-29) | Pass |
| Hide with the middle mouse button (2026-12-29) | Pass |
| Record a shortcut, with Win+E and Alt+Tab | Pass |
| Tray icon and its menu | Pass |
| Media Player, two files after another | Pass |
| Scaling changed while it runs, 100% and 125% | Pass |
| Touch, simulated | Pass |
| Unit tests | Pass |
| Nothing is sent while locked | Pass |
| Several layouts, several screens, sleep, a real touchscreen, a real PC | Untested |

## Not supported

- X11 sessions, and desktops other than KDE Plasma: untested. The panel needs the layer shell protocol, and KWin's key state protocol or reported modifiers. Started in a session without Wayland, the package says so in a notification and ends ([P22](evidence/P22.md)).
- Plasma older than 6.6: untested.
- Layouts without Latin letters, unless the shortcut needs no letter: those tiles are off.

## Rule for adding a system

A system moves to the first table after `tools/vm/p08.py first` and the checks of P02 to P07 pass on it with the package that is to be released. Before a release, repeat the first table with that package.
