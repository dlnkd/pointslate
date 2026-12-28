# PointSlate · Plan

PointSlate (called Pinrow, its working name, in the kit) is a standalone floating slate of shortcut buttons for KDE Plasma 6 on Wayland. Press a button and the focused app gets a shortcut such as Reopen tab, with no loss of keyboard focus. It's free, with one Flatpak and no accounts. Imported 2026-12-18 from Pinrow-Planning-Kit-v2. The full kit is in [docs/kit/](docs/kit/README.md).

Status: P01 ([evidence](docs/evidence/P01.md)), P02 ([evidence](docs/evidence/P02.md)) and P03 ([evidence](docs/evidence/P03.md)) are done, and so is P04: the first decision ([record](docs/evidence/P04.md)) is to continue, with **mouse support only** until a real touchscreen has passed T01 and T02. P05 ([evidence](docs/evidence/P05.md)), P06 ([evidence](docs/evidence/P06.md)), P07 ([evidence](docs/evidence/P07.md)), P08 ([evidence](docs/evidence/P08.md), [support matrix](docs/support-matrix.md)) and P09 ([evidence](docs/evidence/P09.md)) are done too, and so are P10 ([evidence](docs/evidence/P10.md)), P11 ([evidence](docs/evidence/P11.md)), with T10 repeated on a real desktop in P16a, P12 ([evidence](docs/evidence/P12.md), [quick start for testers](docs/tester/Quick-Start.md)) P13 ([evidence](docs/evidence/P13.md)), P14 ([evidence](docs/evidence/P14.md)) and P15 ([evidence](docs/evidence/P15.md)). Before testers see them, the windows of P11 to P15 were fitted together anew ([evidence](docs/evidence/Rework-before-P16.md)). **P17** ([evidence](docs/evidence/P17.md)) is done as well: media buttons ask one media player, which the user has seen named or chosen. So are **P21** ([evidence](docs/evidence/P21.md)): up to 12 panels, with one in use, **P18** ([evidence](docs/evidence/P18.md)): a panel from a file is shown before it is added, and **P19** ([evidence](docs/evidence/P19.md)): a panel is written to a file to pass on. That is all of weeks 9 and 10. On 2026-12-23 the plan changed: five testers aren't to be had soon, so the work on the release goes on without them. **P20a** ([evidence](docs/evidence/P20a.md)) is done: a panel can be edited with the keyboard alone and with single taps, a screen reader says what the windows only showed, and the windows fit at twice the text size and on a small screen. **P22** ([evidence](docs/evidence/P22.md), [how to install](docs/install.md)) is done too: PointSlate is one file of 1.3 MB, built on a clean runner with the program itself built without the network, and every feature works with the computer off the internet. **P23** ([evidence](docs/evidence/P23.md), [how to update](docs/update.md)) is done as well: a newer file installs over the older one and the older one over the newer, panels and the panel's place stay through both, and a file in a newer form is left as it is. **P24** ([evidence](docs/evidence/P24.md)) is done too, as far as it goes without people: a labeled test build with the license texts of everything in it, the pages for testers brought up to it ([docs/tester/](docs/tester/README.md)), and a draft of the project page ([docs/site/pointslate.md](docs/site/pointslate.md)). Nothing has been handed out or published. That is all of weeks 11 and 12. **What comes next needs dlnkd:** the four places in the consent note and the five testers (P16), and real hardware (P25). Decided on 2026-12-24: the license is MIT ([LICENSE](LICENSE)), the first version number is 0.1.0, and PointSlate has an icon. Decided on 2026-12-25: the source will be public on dlnkd's GitHub, the whole repository; it isn't there yet. **P16a** and **P16**, which need real hardware and five people, now come before a candidate is frozen (P28) and no longer before the release work. For P16, a test build and the pages for testers are ready ([docs/tester/](docs/tester/README.md)), and nothing has been handed out.

Run `./check.sh` before every commit, and `./check.sh --fresh` to build a clean checkout in a container. On a computer without Rust or GTK, use `tools/in-container.sh ./check.sh`. `tools/vm/p02.py` to `p21.py` run those tasks' checks in a test VM (there is one for each task from P02 to P15 and for P17, P18, P19 and P21), `clip.py` records the walkthrough, and `packaging/` has the Flatpak; make sure that no other session is using that VM. `tools/record-env.sh` prints the details each test record needs, and `tools/pointkeys-baseline.sh` shows whether PointKeys or KWin's keyboard setting changed.

## Key documents

- [Development plan (Markdown)](docs/kit/Pinrow-Development-Plan-v2.md) and the [illustrated PDF](docs/kit/Pinrow-Development-Plan-v2.pdf)
- [Engineering notes for the first 20 hours](docs/kit/spec/Engineering-Notes.md)
- [Interaction spec](docs/kit/design/Interaction-Spec.md), [Panel.png](docs/kit/design/Panel.png) and [Editor.png](docs/kit/design/Editor.png)
- [Build checklist](docs/kit/delivery/Build-Checklist.md), with one file per task in [docs/kit/delivery/issues/](docs/kit/delivery/issues/)
- [Release tests T01–T22](docs/kit/delivery/Release-Tests.md). Copy this file for each release candidate.
- [Pilot worksheet](docs/kit/delivery/Research-Worksheet.md)
- Data contract: [panel.schema.json](docs/kit/spec/panel.schema.json), 12 [examples](docs/kit/spec/examples/), [expected.json](docs/kit/spec/expected.json) and [check_examples.py](docs/kit/spec/check_examples.py). It gives `17/17 checks passed` (run 2026-12-18; needs Python's `jsonschema`).

## Shape

- A Rust workspace with five crates:
  - `pointslate-core`: pure reducer `update(state, event) → (state, effects)`
  - `pointslate-ui`: GTK4 with gtk4-layer-shell, keyboard mode None
  - `pointslate-platform`: ashpd RemoteDesktop portal (keyboard only), EIS via reis, xkbcommon, MPRIS via zbus
  - `pointslate-store`: strict serde reader, atomic revisions
  - `pointslate-app`: single instance
- Only `pointslate-core` and `pointslate-app` exist so far. The other parts start inside the app and become crates when their interfaces settle, as the engineering notes suggest.
- Supporting folders: `tools/receiver` (a test target, never shipped), `tests/contracts` and `packaging`.
- Version 1 scope:
  - Slate: only buttons, up to 100 of them in up to 16 columns and 16 rows. Dragged anywhere, resized by its corners, hidden and shown by the tray icon.
  - Editing window: 244 icons or none, six colors and the user's own, images, opacity, any width, dark or light text.
  - Actions: any of Ctrl, Alt, Shift and Meta with a key, MPRIS Play/Pause, Next and Previous, and a button that drags the slate.
  - Up to 12 slates, with JSON import and export.
- Out of scope: scripts, macros, plugins, clipboard access, X11, GNOME, Windows and game mode.

## Schedule

Budget is 160 h plus 20 h in reserve, at about 10 h a week. The first experiment costs $0. Each block ends in a decision.

- [x] **Weeks 1–2 · Prove the tap (P01–P04).** One tile sends Ctrl+Shift+T exactly once while the browser keeps focus, in a per-user Flatpak, then T01–T04 run. **Gate:** if it still fails after 20 h, pause and decide whether to narrow the scope or stop.
- [x] **Weeks 3–4 · Harden input (P05–P08).** Gesture reducer, keymaps, failure and rearm handling, second machine. Keep only the configurations that pass.
- [ ] **Weeks 5–6 · Build the panel (P09–P12).** Panel model against the fixtures, Browser preset, placement, first-run flow.
- [ ] **Weeks 7–8 · Make it editable (P13–P15).** Editor, arranging tiles, atomic save.
- [ ] **Weeks 9–10 · Media and sharing (P17, P21, P18, P19).** MPRIS, profiles, import review screen, export. These don't wait for the five testers.
- [ ] **Weeks 11–12 · One free release (P20a, P22–P24).** Accessible editing, Flatpak, update and rollback, test build.
- [ ] **Weeks 13–14 · Release candidate (P16a, P16, P20, P25–P28).** One run on real hardware, the five-user test and what it asks to be fixed, native test matrix, download path, triage, freeze. Fix onboarding if fewer than 4 of the 5 finish. **Gate:** no candidate is frozen before five people have tried it.
- [ ] **Weeks 15–16 · Launch and measure (P29–P32).** Walkthrough, project page on dlnkd.com, release, 48-hour, 7-day and 30-day reviews.
- [ ] **Weeks 17–18 · Reserve.** Cut optional features before adding time.

A task is ticked off only once its Evidence field in the Build Checklist is filled in.

### Changed on 2026-12-22

The kit's own plan and its PDF still have the first order. These four things differ here, in the Build Checklist and in the task files:

- **Real hardware comes earlier.** P16a is new: one run with a real touchscreen and a real monitor, and the checks on Plasma 6.6, before testers get a build. Until then all results are from virtual machines. Its 3 hours come from the reserve, so there are 33 tasks and 163 hours now.
- **P16 doesn't hold up the rest.** Finding five people takes days. P17, P21, P18 and P19 need nothing from them. Only P20 does.
- **Profiles before import.** P21 moved up, to before P18: an imported panel becomes a new profile. With one panel, an import could only replace it, and that would have been built twice.
- **Testers get what they need now.** A consent note and a way to report a problem come with the test build for P16, and not only with P24.

### Changed on 2026-12-23

Five testers aren't to be had soon. So that the work doesn't stop for them:

- **The five testers come later.** P16, and P16a before it, are no longer in the way of the release work. They have to be done before a candidate is frozen (P28). Nothing is released that five people haven't tried.
- **P20 is two tasks.** P20a is new: the checks of T17 for editing without a pointer, large text, contrast, motion and labels. They need no testers, and P22 follows them. P20 keeps what needs people: the fix for what the testers trip over most, the same task again with fresh testers, and a week of repeat use. Its 6 hours are 4 and 2 now, so there are 34 tasks and still 163 hours.
- **What that costs.** What only people find is found late, with the release work already done. Until then, what the records say about first use rests on checks and on readers that hadn't seen the work, not on anybody who used it.
- **What stays as it was:** the test build and the pages for testers are ready, the order of everything else, and that touch is only promised after a real touchscreen has passed T01 and T02.

### Changed on 2026-12-27

dlnkd tried the build on a real PC for P16a and changed the design, in rounds. The record is [Redesign-2026-12.md](docs/evidence/Redesign-2026-12.md), and [Interaction-Spec.md](docs/kit/design/Interaction-Spec.md) says at its top what no longer holds.

- **A slate is only its buttons.** The header with the grip, the name, the status and Edit is gone, and so are arming, pausing and collapsing. What was called a panel is a slate for the user. The code, its log and its files still say panel.
- **The rest is in the tray icon's menu and in one editing window,** which has every slate.
- **What version 1 has grew** with it: see "Shape" above. The file format has versions 3, 4 and 5 for that.
- **The older checks in `tools/vm`** had to change with it. All of them are changed, and what could run in the Kubuntu VM passes with the build of `d8ead2a` or `0e0943b`. The [record](docs/evidence/Redesign-2026-12.md) lists what couldn't: mostly parts that need an administrator's password in the VM. Those come before anybody else gets a build.
- **P16a is done** ([evidence](docs/evidence/P16a.md)), on 2026-12-28. T01 and T02 passed with a real mouse on the build before the redesign, and T10 with a real monitor on the build of `0e0943b`. A real touchscreen wasn't there, so touch stays unpromised.

## Notes for this setup

- **Not PointKeys.** PointKeys uses uinput and the KWin input method. PointSlate uses the consent portal, so it needs no udev rule. It has its own app ID, data and releases, and must leave PointKeys and the KWin virtual keyboard setting alone (part of P01's acceptance).
- **Hardware limits.** The host has two screens, at 100% and 200%, with a mouse and a US layout. Touch and German-layout tests need other equipment; mark touch unverified until then. The fedora-vboard and kubuntu-vboard VMs can serve as the second setup (Kubuntu target).
- **Publishing.** Publish as dlnkd (`git@dlnkd.com`) and build releases with `--remap-path-prefix`. The name was screened on 2026-12-18 (below).
- **Name: PointSlate (chosen 2026-12-18).** It was screened, not legally cleared; redo the check at P28.
  - **USPTO:** no "POINTSLATE" or "POINT SLATE" mark. The nearest live marks are POINTSCALE, POINTSPACE and POINTSTATE CAPITAL.
  - **Registries and GitHub:** nothing on crates.io, AUR or Flathub, and no GitHub repo with the name. A web search found no product or company.
  - **Domain:** pointslate.com is registered (since 2010) and shows only a "The Point Slate · Stay tuned!" placeholder. It isn't needed; the page is dlnkd.com/pointslate/.
  - **Not checked:** EUIPO and WIPO.
  - **App ID:** `com.dlnkd.PointSlate`, under the owned domain.
  - **Why not Pinrow:** it also screened clean, but "pin row" is a common term (electronics pin headers, data-grid row pinning), so searches are noisy. PointSlate also pairs with PointKeys.
  - **Other candidates:** PointPad and TapRow were also clear. TapKeys, CouchPad, SideKeys, ChordPad, TapTiles, HotTiles, Armrest and ReachKeys were taken or too close to existing tools.
- **Website.** The website plan is in `~/claude/dlnkd-site/PLAN.md`. A website or payment delay never holds up a tested release.

## First session (2 hours)

1. **0–20 min:** Record the desktop, scale, layout, input devices and packaging tools.
2. **20–45 min:** Review the drawings and the Browser preset. Capture a physical Ctrl+L and Ctrl+Shift+T in a disposable Firefox profile.
3. **45–85 min:** Set up the Rust workspace, with reducer tests for a valid release, a long hold and a cancelled touch.
4. **85–120 min:** Build the smallest layer surface with a counter. Does clicking it move the browser caret? Then continue with P02.

First implementation brief: "Build the Rust workspace and a non-focusing GTK4 panel with one large test button on Plasma Wayland. Count complete clicks and touch releases. Do not send real shortcuts yet. Show that cancel, drag-out and long hold behave correctly. State which checks require a physical device."
