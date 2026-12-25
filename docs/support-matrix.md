# Support matrix

A working record. Last updated 2026-12-18 with P08, package of commit `972a14f`. Evidence: [P08](evidence/P08.md), and [P07](evidence/P07.md) for sleep.

On 2026-12-24 the Fedora column was repeated with the package of P22, commit `1504c1b`, with the computer off the internet for everything but the install ([P22](evidence/P22.md)): every row but the one for faults and crashes, which is for the build without a package. Kubuntu was not.

**What may be promised now:** KDE Plasma on Wayland, with a **mouse**, on the two systems of the first table. Nothing else has a complete record from installation to the first tap.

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
| Nobara 44, Plasma 6.8.4, physical PC | Plain build of P02 and P03 with a real mouse: works, as the user reported | The Flatpak, and everything after P03 |
| openSUSE Tumbleweed, Plasma 6.8.4 | Plain build of P07: sleep, with and without a lock, and the console switch pass | Everything else |
| Arch Linux, Plasma 6.8.4 | Plain build of P02, the panel without shortcuts: pass | Everything else |

## Not supported

- X11 sessions, and desktops other than KDE Plasma: untested. The panel needs the layer shell protocol, and KWin's key state protocol or reported modifiers. Started in a session without Wayland, the package says so in a notification and ends ([P22](evidence/P22.md)).
- Plasma older than 6.6: untested.
- Layouts without Latin letters, unless the shortcut needs no letter: those tiles are off.

## Rule for adding a system

A system moves to the first table after `tools/vm/p08.py first` and the checks of P02 to P07 pass on it with the package that is to be released. Before a release, repeat the first table with that package.
