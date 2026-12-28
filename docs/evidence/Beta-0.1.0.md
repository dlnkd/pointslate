# The first public beta · Evidence

2026-12-28. `PointSlate-0.1.0-f9e7bef.flatpak`, of commit `f9e7bef`, SHA-256 `b22fff7b824306db30c795be9e0c35450aa8ec4bee1d81761560380a6e4d2b1d`. The program does the same as the build of `0e0943b`: between the two, only comments, documents and checks changed. `check.sh` passes for it.

Tried with this file on Kubuntu 26.04 with Plasma 6.6, in the test VM, with simulated input:

| Check | Passed |
|---|---|
| P24, fresh: somebody with nothing of Flatpak installs it with the commands of [install.md](../install.md). Flatpak asks what the page says. | 6 |
| P24, minute: the first minute of [guide.md](../guide.md) | 7 |
| P24, tasks: a closed tab comes back in Firefox, a changed button is kept, and removing PointSlate leaves nothing | 5 |
| P25, send and tray | 8, 15 |

"Fresh" gave Flatpak a new, empty folder for the user installation. That is not a new user of the computer, and the app menu wasn't tried after a new login.

The rest is from the builds just before it: [Redesign-2026-12.md](Redesign-2026-12.md) and, on a real PC, [P16a.md](P16a.md). Both say what wasn't tried.
