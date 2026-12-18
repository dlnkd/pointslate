# Test record · T01 to T04

A copy of the first gate from the kit's [release tests](../kit/delivery/Release-Tests.md), for the build below.

| Field | Record |
|---|---|
| Build, commit and digest | `12ca8b6`, Flatpak bundle, SHA-256 `1473ed2a9b105dd10e53551a6328906b3f52a01088382457c576631e631b4680` (kept in `target/`) |
| Package and installer source | Per-user Flatpak on the GNOME 51 runtime, built from `packaging/com.dlnkd.PointSlate.yml`, installed with no data from earlier runs |
| Distro, Plasma, KWin, portal frontend and backend | Fedora 45, Plasma 6.8.4, KWin 6.8.4, xdg-desktop-portal 1.22.1, xdg-desktop-portal-kde 6.8.4 |
| Monitor, scaling, physical input, layout | One display of 1280 × 800 at scale 1, US layout. A virtual machine: mouse, touchscreen and keyboard are QEMU devices |
| Target app, version, native Wayland or XWayland | Firefox 162 and `tools/receiver`, both native Wayland |
| Tester alias and date | Claude, for dlnkd, 2026-12-18. Script: `tools/vm/p04.py` |

### T01 · Panel focus

- [x] The browser retains keyboard focus. Each Ctrl+L selects the address bar once. Each Reopen tab restores exactly the expected tab once.
- **Observed result**  **Pass with a simulated mouse**: 25 of 25 Ctrl+L, 5 of 5 Reopen tab. **Pass with a simulated touchscreen**: 25 of 25 and 5 of 5. **Blocked for a physical touchscreen**: there is none here. The same steps with keyboard keys gave the same results, 5 of 5 each.
- **How it was counted**  The page reported each Ctrl+L keydown and each loss of its caret. After every tap, Ctrl+C had to copy the page's full address, which shows that the address bar was selected. Each sample tab reported when it opened.

### T02 · Exact event count

- [x] Exactly 50 matching sequences. One complete chord per release, no repeats and no stray text.
- **Observed result**  **Pass**: 50 of 50 exact sequences for Ctrl+L, 25 by mouse and 25 by touch, each with 17 short taps, five of 620 ms and three of 2 s. Also 10 of 10 for Ctrl+Shift+T. Keyboard presses gave the app the same sequence. No key was stuck afterwards, and the receiver never lost the focus.
- **Cancels**  20 slides from one tile to the other, and a finger on each tile: nothing was sent.

### T03 · Permission paths

- [x] Preview works without access. No key events until granted. One request per explicit enable attempt. No restored grant assumed.
- **Observed result**  **Pass**: deny, "Not now", approve, quit and a fresh start all behaved. Plasma was asked twice, for two presses of Enable.

### T04 · Permission loss

- [x] Controls indicate loss. Only a new gesture after rearming produces an event.
- **Observed result**  **Pass**: after "End" in Plasma's tray, the panel said that access had ended and went back to Preview. After allowing it again, nothing was sent until it was armed and tapped. When access ended while a finger was on a tile, lifting it sent nothing.
