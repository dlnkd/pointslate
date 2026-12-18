# Engineering notes for the first 20 hours

Use this alongside P01 through P04. The goal is to learn whether a packaged desktop panel can leave keyboard focus on the target and deliver exactly one requested action. Spend no money on the first test. If a physical touchscreen is unavailable, label touch unverified and record the missing evidence.

## Project structure

Start with one workspace, one executable and a testable core. The other modules can begin inside the executable. Split them into crates when the interfaces settle.

| Proposed path | Responsibility | Test boundary |
|---|---|---|
| `crates/pinrow-core` | Data model, reducer, layout, validation, capability checks | Pure unit and fixture tests without GTK |
| `crates/pinrow-ui` | Live layer surface, regular setup and editor windows | Local fake effects and accessibility checks |
| `crates/pinrow-platform` | Portal, keyboard mapping, selected player, session events | Fake desktop adapter and actual Plasma integration |
| `crates/pinrow-store` | Read, write, migrate, recover, import and export | Temporary directories and injected failures |
| `crates/pinrow-app` | Single instance, lifecycle, worker and main loop | Launch and second-launch tests |
| `tools/receiver` | Local test target that counts expected events while it has focus | Disposable test app, excluded from release bundles |
| `tests/contracts` | Copy of the v1 schema, fixtures and expected results | Verify matching outcomes in Rust and the reference checker |
| `packaging` | Per-user Flatpak manifests, notices, build steps and release checks | Clean install and upgrade on real desktops |

Start with a test counter and one fixed shortcut. Add the second fixed shortcut just before T01. Avoid spending the first two weeks on a general command editor, a licensing system or the final artwork.

## State and event contract

Represent state changes with a pure function of the form `update(state, event) → (state, effects)`. Only the desktop worker can execute a validated effect. A tile never calls that worker directly.

- **Model**  Keep a validated immutable panel revision, one active profile, the capability snapshot and one current gesture at most.
- **Mode**  Use Preview, Requesting, Paused, Ready, Editing, ReviewingImport or Suspended. Only Ready accepts a new live gesture. Treat a collapsed panel as paused.
- **Gesture**  Record contact identity, tile ID, start revision, layout generation and session generation. Cancel irreversibly on exit. Keep tracking a cancelled contact until its release so a late mouse event cannot fire.
- **Worker**  Give each request an ID. Accept at most one outstanding action. Never queue a later tap behind a stalled action. If busy, display feedback and require a fresh gesture. Confirm generations again before output. Keep distinct normal taps distinct.
- **Session**  Increment the generation on loss, lock, suspend or any replacement session. Invalidate the gesture, release owned keys where possible and disarm. Return to Preview or Paused only after another capability check.
- **Results**  Report Sent, Unavailable, Cancelled or Uncertain. A completed send does not prove the application acted on it. Never retry an uncertain action automatically.

### First reducer tests

| Starting state | Ordered events | Expected result |
|---|---|---|
| Ready | Press, release inside | Exactly one requested effect |
| Ready | Press, hold two seconds, release | One effect at release |
| Ready | Press, exit, enter, release | Zero effects |
| Ready | First finger down, second finger down, both up | Zero effects |
| Ready | Press, editor opens, release | Zero effects and editing active |
| Ready | Press, layout changes, release | Zero effects |
| Ready | Press, permission lost, release, reconnect | Zero effects until a new armed gesture |
| Paused | Press, release | Zero effects and an Arm hint |
| Preview | Press, release | One local explanation and zero live effects |
| Editing | Select a tile, move, preview, cancel | Original revision unchanged, panel paused |

## Desktop proof

1. Record distribution, kernel, compositor, desktop session, display scale, display count, keyboard layout and physical devices. Record versions of GTK, the layer shell library and both the portal frontend and KDE backend. Save the package digest.
2. Compare normal physical Ctrl+L and Ctrl+Shift+T behavior in a disposable Firefox profile. Confirm a sample tab really reopens. Use a basic test receiver that accepts only its own focused window events and stores counts, durations and pass or fail.
3. Build a layer surface with one tile in counter mode. Confirm a pointer or touch can activate it without selecting it as a keyboard target. Check a maximized browser. Verify the unoccupied part of the screen still receives clicks.
4. Add an ordinary setup window for permission. Follow pages 8 and 9 of the plan. Confirm the keyboard-only request is accepted and usable inside the Flatpak. Record any permission wording that might confuse a new user. Explicit denial must return to Preview.
5. Run T01 through T04 on the package. Record the sample sizes and actual failures. A successful development build on the host alone cannot qualify distribution.
6. If consent is unavailable, delivery is duplicated, or focus changes, isolate the layer window, portal and package in separate tests. Fix the smallest failing component. Do not bypass desktop permission. If the lead setup still fails at 20 hours, pause the app build and decide whether to try a separately estimated port or a media-only experiment.

## Data contract and acceptance

The schema describes one exported panel. Slot numbers start at zero in the upper left and advance across each row. A span of two always occupies the cell to the right as well. Button IDs are internal to that panel. The active profile, device access, player choice and desktop position stay on the local machine.

The Python checker exercises the supplied examples. Production import also needs bounded reading and nesting, robust Unicode handling, a review step and an atomic commit. Apply the size cap before decoding, reject duplicate fields while parsing and enforce the maximum depth during parsing. Show a reason for each failure. Preserve the current panel even after an interrupted import.

## Build checks

- [ ] Run formatting checks, lint, core tests and the reference fixture tests on every change. Lock Rust and native dependency versions after the first working package.
- [ ] Exercise a clean dependency build on a fresh runner. Pin a supported runtime and SDK validated together. Verify GTK layer shell loads correctly with the chosen linker.
- [ ] Compare the requested permissions against the actual features. Keep file access user-selected. Test MPRIS discovery in the sandbox without opening the entire session bus.
- [ ] Package one free build from a tested revision with a stable application ID. Exclude the test receiver and development controls. Keep a third-party license inventory.
- [ ] Perform the release tests on the exact binaries to ship. Record the tested package, signature or digest, setup, failures and recovery path.

## Decision record

| Question | Observation |
|---|---|
| Build, host, route and devices | |
| Does the browser keep keyboard focus? | |
| Correct mouse and touch activations out of expected trials | |
| Unexpected activations or stuck keys | |
| Did consent, denial and revocation behave clearly? | |
| Missing devices or blocked tests | |
| Hours and cash spent | |
| Continue, narrow the claim or stop | |
| Reason and owner of the next task | |
