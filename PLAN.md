# Pinrow · Plan

Pinrow (working name) is a standalone floating shortcut panel for KDE Plasma 6 on Wayland. Tap a tile and the focused app gets a shortcut such as Reopen tab, with no loss of keyboard focus. It's free, with one Flatpak and no accounts. Imported 2026-12-18 from Pinrow-Planning-Kit-v2. The full kit is in [docs/kit/](docs/kit/README.md).

Status: unbuilt. Next task is **P01**.

## Key documents

- [Development plan (Markdown)](docs/kit/Pinrow-Development-Plan-v2.md) and the [illustrated PDF](docs/kit/Pinrow-Development-Plan-v2.pdf)
- [Engineering notes for the first 20 hours](docs/kit/spec/Engineering-Notes.md)
- [Interaction spec](docs/kit/design/Interaction-Spec.md), [Panel.png](docs/kit/design/Panel.png) and [Editor.png](docs/kit/design/Editor.png)
- [Build checklist](docs/kit/delivery/Build-Checklist.md), with one file per task in [docs/kit/delivery/issues/](docs/kit/delivery/issues/)
- [Release tests T01–T22](docs/kit/delivery/Release-Tests.md). Copy this file for each release candidate.
- [Pilot worksheet](docs/kit/delivery/Research-Worksheet.md)
- Data contract: [panel.schema.json](docs/kit/spec/panel.schema.json), 12 [examples](docs/kit/spec/examples/), [expected.json](docs/kit/spec/expected.json) and [check_examples.py](docs/kit/spec/check_examples.py). The expected output is `17/17 checks passed`; this hasn't been run yet.

## Shape

- A Rust workspace with five crates:
  - `pinrow-core`: pure reducer `update(state, event) → (state, effects)`
  - `pinrow-ui`: GTK4 with gtk4-layer-shell, keyboard mode None
  - `pinrow-platform`: ashpd RemoteDesktop portal (keyboard only), EIS via reis, xkbcommon, MPRIS via zbus
  - `pinrow-store`: strict serde reader, atomic revisions
  - `pinrow-app`: single instance
- Supporting folders: `tools/receiver` (a test target, never shipped), `tests/contracts` and `packaging`.
- Version 1 scope:
  - Panel: one 3×2 grid with 1–6 tiles, four corners, three sizes and a collapse handle.
  - Editor: 12 icons, six colors, two tile widths.
  - Actions: Ctrl with optional Shift plus a letter or Tab, and MPRIS Play/Pause, Next and Previous.
  - Profiles: up to 12, with JSON import and export.
- Out of scope: scripts, macros, plugins, clipboard access, X11, GNOME, Windows and game mode.

## Schedule

Budget is 160 h plus 20 h in reserve, at about 10 h a week. The first experiment costs $0. Each block ends in a decision.

- [ ] **Weeks 1–2 · Prove the tap (P01–P04).** One tile sends Ctrl+Shift+T exactly once while the browser keeps focus, in a per-user Flatpak, then T01–T04 run. **Gate:** if it still fails after 20 h, pause and decide whether to narrow the scope or stop.
- [ ] **Weeks 3–4 · Harden input (P05–P08).** Gesture reducer, keymaps, failure and rearm handling, second machine. Keep only the configurations that pass.
- [ ] **Weeks 5–6 · Build the panel (P09–P12).** Panel model against the fixtures, Browser preset, placement, first-run flow.
- [ ] **Weeks 7–8 · Make it editable (P13–P16).** Editor, arranging tiles, atomic save, five-user test. Fix onboarding if fewer than 4 of the 5 finish.
- [ ] **Weeks 9–10 · Media and sharing (P17–P20).** MPRIS, import review screen, export, first-use fixes.
- [ ] **Weeks 11–12 · One free release (P21–P24).** Profiles, Flatpak, update and rollback, test build.
- [ ] **Weeks 13–14 · Release candidate (P25–P28).** Native test matrix, download path, triage, freeze.
- [ ] **Weeks 15–16 · Launch and measure (P29–P32).** Walkthrough, project page on dlnkd.com, release, 48-hour, 7-day and 30-day reviews.
- [ ] **Weeks 17–18 · Reserve.** Cut optional features before adding time.

A task is ticked off only once its Evidence field in the Build Checklist is filled in.

## Notes for this setup

- **Not PointKeys.** PointKeys uses uinput and the KWin input method. Pinrow uses the consent portal, so it needs no udev rule. It has its own app ID, data and releases, and must leave PointKeys and the KWin virtual keyboard setting alone (part of P01's acceptance).
- **Hardware limits.** The host has a TV with a mouse, a US layout and scale 1. Touch, German-layout and 150–200% scale tests need other equipment; mark touch unverified until then. The fedora-vboard and kubuntu-vboard VMs can serve as the second setup (Kubuntu target).
- **Publishing.** Publish as dlnkd (`git@dlnkd.com`) and build releases with `--remap-path-prefix`. The name was screened on 2026-12-18 (below). Check it again at P28.
- **Name screening (2026-12-18): no conflict found.** This was a screening, not a legal clearance. Redo it at P28.
  - **USPTO:** no "PINROW" or "PIN ROW" marks, live or dead. Live marks one letter away are PINLOW (drinks), INROW (APC air conditioners) and PINDOW (food). In classes 9 and 42, the nearest are PINDROP (call-fraud software), PINDOT, PENROE and PINORO (a Chinese brand of keyboards and mice).
  - **Registries:** nothing called pinrow on crates.io, AUR, PyPI, npm, Flathub, Debian or the KDE Store.
  - **Web:** no product or company named Pinrow. The nearest are Pinro, a London software agency, and PINROSE, a beauty brand.
  - **GitHub:** a user account named `pinrow` exists (one RHCSA study repo). Two repos use "pin row" in an unrelated sense.
  - **Domains:** pinrow.com is registered (since 2012) and parked for sale at Squadhelp. The .app, .dev, .io, .org and .net domains are unregistered. None is needed; the page is dlnkd.com/pinrow/.
  - **Downside:** "pin row" is a common term, both for electronics pin headers and for pinning rows in data-grid libraries, so web searches will be noisy.
  - **Not checked:** EUIPO and WIPO (their search pages only render with JavaScript) and the app stores beyond a web search.
  - **App ID:** something like `com.dlnkd.Pinrow`, under the owned domain.
- **Website.** The website plan is in `~/claude/dlnkd-site/PLAN.md`. A website or payment delay never holds up a tested release.

## First session (2 hours)

1. **0–20 min:** Record the desktop, scale, layout, input devices and packaging tools.
2. **20–45 min:** Review the drawings and the Browser preset. Capture a physical Ctrl+L and Ctrl+Shift+T in a disposable Firefox profile.
3. **45–85 min:** Set up the Rust workspace, with reducer tests for a valid release, a long hold and a cancelled touch.
4. **85–120 min:** Build the smallest layer surface with a counter. Does clicking it move the browser caret? Then continue with P02.

First implementation brief: "Build the Rust workspace and a non-focusing GTK4 panel with one large test button on Plasma Wayland. Count complete clicks and touch releases. Do not send real shortcuts yet. Show that cancel, drag-out and long hold behave correctly. State which checks require a physical device."
