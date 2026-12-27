# Pinrow test record

> **Since the redesign of 2026-12-27** there is no Arm, Pause, Preview or Collapse: see the top of the [interaction spec](../design/Interaction-Spec.md). Where a test says to arm, allow the keyboard once and click the target window. Where it says to pause or collapse, hide the slate with the tray icon.

Copy this file for each release candidate. Do not reuse pass marks from a previous package. Use Pass, Fail, Blocked, or Not applicable with an explanation. A blocked required test cannot qualify a build. The example checker tests the design contract only.

| Field | Record |
|---|---|
| Build, commit and digest | |
| Package and installer source | |
| Distro, Plasma, KWin, portal frontend and backend | |
| Monitor, scaling, physical input, layout | |
| Target app, version, native Wayland or XWayland | |
| Tester alias and date | |

T01-T04 form the first native gate. Run all applicable checks before public release. Use the test receiver only while its own window has focus. Never record general keystrokes, user documents or private window titles.

### T01 · Panel focus

**Test environment**  Real desktop

In a disposable Firefox profile, tap Ctrl+L 25 times by mouse and 25 times by touch, refocusing the page each time. Next close one sample tab and tap Reopen tab. Reset and repeat for five trials per input mode.

- [ ] The browser retains keyboard focus. Each Ctrl+L selects the address bar once. Each Reopen tab restores exactly the expected tab once.
- **Observed result**  _Untested_
- **Evidence**  _Add file, build identifier and issue number if applicable._

### T02 · Exact event count

**Test environment**  Instrumented

Run 25 mouse and 25 touch activations on the counter target. Mix short presses with 620 ms and 2 s holds.

- [ ] Exactly 50 matching sequences. One complete chord per release, no repeats and no stray text.
- **Observed result**  _Untested_
- **Evidence**  _Add file, build identifier and issue number if applicable._

### T03 · Permission paths

**Test environment**  Real desktop

On a fresh install, deny access, cancel setup, reopen, approve once and quit. Check a fresh start.

- [ ] Preview works without access. No key events until granted. One request per explicit enable attempt. No restored grant assumed.
- **Observed result**  _Untested_
- **Evidence**  _Add file, build identifier and issue number if applicable._

### T04 · Permission loss

**Test environment**  Real desktop

End the active portal session, then tap, reauthorize and tap again.

- [ ] Controls indicate loss. Only a new gesture after rearming produces an event.
- **Observed result**  _Untested_
- **Evidence**  _Add file, build identifier and issue number if applicable._

### T05 · Abort a gesture

**Test environment**  Reducer + device

Press inside, slide out, slide back and release. Repeat with pointer cancel, profile change, panel collapse, and editor opening.

- [ ] Cancellation latches on exit. None of the interrupted gestures dispatches.
- **Observed result**  _Untested_
- **Evidence**  _Add file, build identifier and issue number if applicable._

### T06 · Promoted clicks

**Test environment**  Reducer + touch

Use two fingers at once. Replay a touch followed by mouse emulation for the same contact. Then tap twice deliberately.

- [ ] Overlapping contacts cancel. The promoted click never duplicates a tap. Two distinct taps remain distinct.
- **Observed result**  _Untested_
- **Evidence**  _Add file, build identifier and issue number if applicable._

### T07 · Layouts and modifiers

**Test environment**  Real desktop

Compare Ctrl+Z and Ctrl+Shift+T with physical US and German bindings. Change layouts mid-press. Hold a physical modifier during a tap.

- [ ] No unintended character or incorrect chord. Cancel when the layout changes or required state is ambiguous. No release of a physical key.
- **Observed result**  _Untested_
- **Evidence**  _Add file, build identifier and issue number if applicable._

### T08 · Interrupted delivery

**Test environment**  Adapter + device

Fault the sender at every key transition using a fake. Repeat with session loss and terminate a running test process against a disposable target.

- [ ] No retries or new presses on the dead session. Release owned keys when possible. Verify subsequent physical typing has no stuck modifiers.
- **Observed result**  _Untested_
- **Evidence**  _Add file, build identifier and issue number if applicable._

### T09 · Lock and resume

**Test environment**  Real desktop

Start a gesture, lock, unlock, suspend, resume and change desktop sessions. Test only with a harmless receiver and no secrets.

- [ ] No shortcut reaches a lock screen or fires after return. Reported loss disarms the panel. A new tap is required after recovery.
- **Observed result**  _Untested_
- **Evidence**  _Add file, build identifier and issue number if applicable._

### T10 · Placement

**Test environment**  Real desktop

Move to all corners at 100%, 150% and 200% scale. Unplug the selected monitor and relaunch with only a smaller screen.

- [ ] Controls fit or step down to a safe size. Relaunch and reset recover the panel without editing files.
- **Observed result**  _Untested_
- **Evidence**  _Add file, build identifier and issue number if applicable._

### T11 · Edit isolation

**Test environment**  App and editor

Edit Reopen tab in a draft, preview it, cancel, then repeat and save. Try tapping the running surface during editing.

- [ ] No live output while editing. Cancel preserves the original. Save persists the change. The target must be refocused before use.
- **Observed result**  _Untested_
- **Evidence**  _Add file, build identifier and issue number if applicable._

### T12 · Layout constraints

**Test environment**  App and editor

Swap two tiles, try a wide tile at the right edge and over a neighbor, then remove the neighbor and expand. Repeat via Move.

- [ ] No silent overwrites or cross-row spans. Keyboard and pointer operations produce identical data. Undo restores the previous draft.
- **Observed result**  _Untested_
- **Evidence**  _Add file, build identifier and issue number if applicable._

### T13 · Durability

**Test environment**  Integration

Simulate a full disk, a failed rename, a newer edit and a truncated main file. Restart after each case.

- [ ] Keep the last good data. Explain conflicts and offer explicit recovery. Never overwrite unreadable input automatically.
- **Observed result**  _Untested_
- **Evidence**  _Add file, build identifier and issue number if applicable._

### T14 · Media targeting

**Test environment**  Real desktop

Test zero players, one player, two players and a selected player that closes mid-command. Try unsupported Next.

- [ ] No target gives an explanation. Multiple targets require selection. No automatic retarget or fallback keystroke.
- **Observed result**  _Untested_
- **Evidence**  _Add file, build identifier and issue number if applicable._

### T15 · Imported content

**Test environment**  Contract + UI

Run all reference cases. Add deeply nested input and a placeholder unknown icon. Open a file named like an existing panel.

- [ ] Invalid data is rejected with a usable reason. The live panel remains untouched. Naming collisions require an explicit choice.
- **Observed result**  _Untested_
- **Evidence**  _Add file, build identifier and issue number if applicable._

### T16 · Honest preview

**Test environment**  Integration

Import a valid panel whose label says Play but whose action is Ctrl+Q. Inspect, cancel, then export a known-good panel.

- [ ] Review shows the actual chord next to the label. No tap fires on import. Export contains only documented fields.
- **Observed result**  _Untested_
- **Evidence**  _Add file, build identifier and issue number if applicable._

### T17 · Accessible editing

**Test environment**  Device + review

Use keyboard-only editing, a screen reader, high contrast, reduced motion, touch and increased type size. Review target sizes and focus order.

- [ ] All editing works without drag. Status is readable without color. The live surface remains non-focusing. Document confirmed accessibility limits.
- **Observed result**  _Untested_
- **Evidence**  _Add file, build identifier and issue number if applicable._

### T18 · Clean install

**Test environment**  Distribution

Install as an ordinary user in a clean profile. Try a missing runtime and an unsupported session. After setup, disconnect the network and switch profiles.

- [ ] Clear prerequisites and errors. No privilege workaround or change to the default keyboard. All installed features work locally.
- **Observed result**  _Untested_
- **Evidence**  _Add file, build identifier and issue number if applicable._

### T19 · Update and rollback

**Test environment**  Distribution

Export a custom panel, update in place and check existing layouts. Restore the previous build and import a compatible backup into a clean profile.

- [ ] Existing layouts survive. The previous export opens correctly. Unsupported files remain intact.
- **Observed result**  _Untested_
- **Evidence**  _Add file, build identifier and issue number if applicable._

### T20 · Reliability run

**Test environment**  Device + harness

For each advertised input mode on the lead machine, execute 100 complete activations, including 20 long holds. Repeat on each claimed configuration.

- [ ] Each 100 produces 100 matching results and no extras, stray characters, lost focus or stuck keys. Record each run separately.
- **Observed result**  _Untested_
- **Evidence**  _Add file, build identifier and issue number if applicable._

### T21 · Latency and idle

**Test environment**  Performance

Measure 200 local actions after warm-up, from release to a test receiver callback on the same monotonic clock. Sample 60 seconds idle.

- [ ] Target p95 under 100 ms and less than 1% of a single CPU core idle. Record host details, median, p95, sample count and any explanation.
- **Observed result**  _Untested_
- **Evidence**  _Add file, build identifier and issue number if applicable._

### T22 · Free access

**Test environment**  Site and package

Use a logged-out browser on desktop and mobile. Block the optional support site. Find the release, checksum and help page. Install and test a second layout offline. Test the previous PointKeys project route.

- [ ] No contribution, account or checkout interrupts the free download. All layouts and help remain available. Old project links still work. A failed support link can simply be removed.
- **Observed result**  _Untested_
- **Evidence**  _Add file, build identifier and issue number if applicable._
