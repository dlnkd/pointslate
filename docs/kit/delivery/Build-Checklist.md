# Pinrow build checklist

One person, eight two-week iterations at ten hours per week. Reserve two additional weeks for fixes, distribution delays or a repeated test. Estimates include testing and documentation. Mark tasks complete only after attaching the listed evidence. Tasks are sequenced for one contributor. Dependencies describe technical prerequisites. Each release gate still applies.

## 1. Prove the tap

Weeks 1 and 2 cover 20 hours. Run one button on a real Plasma desktop.

### P01 · Set up a separate project

- [x] Create the Cargo workspace, pin the toolchain and lockfile, and add a build check. Record the host versions and a baseline. Use a private working ID until naming review.
- **Estimate**  3 hours
- **Dependencies**  None
- **Acceptance**  Fresh checkout builds. PointKeys files and KWin keyboard selection are unchanged.
- **Evidence**  [docs/evidence/P01.md](../../evidence/P01.md), commit `7bf676f`

### P02 · Draw one live tile

- [x] Use one GTK layer surface with no keyboard focus. Add a collapse grip and a normal editor window that suspends output. Start with an event counter.
- **Estimate**  5 hours
- **Dependencies**  P01
- **Acceptance**  Mouse and touch increment once each. A text caret in the test app stays active.
- **Evidence**  [docs/evidence/P02.md](../../evidence/P02.md), commit `be1d84c`. Touch is verified only with a simulated touchscreen.

### P03 · Prove a consented shortcut

- [x] Use the keyboard-only RemoteDesktop portal and EIS. Deliver one Ctrl+L chord to a disposable target. Try a minimal per-user Flatpak build on the lead system.
- **Estimate**  8 hours
- **Dependencies**  P02
- **Acceptance**  Allow, deny, revoke and restart have recorded results. No screen sharing, device rule or root access. Save a clip.
- **Evidence**  [docs/evidence/P03.md](../../evidence/P03.md), commit `e0bd643`, [clip](../../evidence/P03-demo.webm)

### P04 · Run the first decision test

- [x] Add a fixed Reopen tab example with Ctrl+Shift+T. Run T01 to T04 on the lead setup. Compare with a physical keyboard. Show a captioned recording of the result.
- **Estimate**  4 hours
- **Dependencies**  P03
- **Acceptance**  Log the count, focus, cancels and permission friction. Stop if the native test fails.
- **Evidence**  [docs/evidence/P04.md](../../evidence/P04.md), commit `12ca8b6`. Decision: continue, with mouse support only until a real touchscreen is tested.

## 2. Harden input

Weeks 3 and 4 cover 20 hours. Keep every chord balanced, including during interruptions.

### P05 · Model activation states

- [x] Write a pure Rust reducer for press, release, cancel, pointer ownership, edit, lock and suspend. Reject stale events by generation.
- **Estimate**  5 hours
- **Dependencies**  P04
- **Acceptance**  T05 and T06 pass with synthetic traces. A second touch or an out-of-bounds release sends nothing.
- **Evidence**  [docs/evidence/P05.md](../../evidence/P05.md), commit `8daaaee`

### P06 · Map logical shortcuts

- [x] Map Ctrl, optional Shift and a letter or Tab using the EIS keymap. Track group changes. Disable ambiguous keys and conflicting modifier state.
- **Estimate**  5 hours
- **Dependencies**  P05
- **Acceptance**  T07 passes on US and German layouts or unsupported combinations are visibly disabled.
- **Evidence**  [docs/evidence/P06.md](../../evidence/P06.md), commit `f84a831`

### P07 · Handle failures and rearming

- [x] Add a single in-flight action. Drop late work. Release only keys the app owns and stop on session loss. Cover cancellation and lock.
- **Estimate**  6 hours
- **Dependencies**  P06
- **Acceptance**  T08 and T09 pass. No replay or silent retry on unlock, crash or reconnect.
- **Evidence**  [docs/evidence/P07.md](../../evidence/P07.md), commit `33228e1`

### P08 · Repeat on a second machine

- [x] Reproduce the first-use flow on the second target. Record portal, GTK, Plasma and Wayland versions. Publish an internal support matrix.
- **Estimate**  4 hours
- **Dependencies**  P07
- **Acceptance**  One complete install-to-tap record per proposed platform. Document pass, fail or untested.
- **Evidence**  [docs/evidence/P08.md](../../evidence/P08.md) and the [support matrix](../../support-matrix.md), commit `972a14f`

## 3. Build the panel

Weeks 5 and 6 cover 20 hours. A new user can run the preset, move it and recover it.

### P09 · Define the panel model

- [x] Implement typed v1 data, structural and semantic checks. Load the two supplied valid fixtures and reject the ten invalid ones.
- **Estimate**  4 hours
- **Dependencies**  P04
- **Acceptance**  Results match expected.json. Unknown fields and actions cannot reach an adapter.
- **Evidence**  [docs/evidence/P09.md](../../evidence/P09.md), commit `440d58c`

### P10 · Render the browser preset

- [x] Draw the 3 by 2 layout. Add active, pressed, blocked and unavailable states. Use text and icon cues.
- **Estimate**  6 hours
- **Dependencies**  P07, P09
- **Acceptance**  Six default tiles match the contract. A missing permission explains how to recover.
- **Evidence**  [docs/evidence/P10.md](../../evidence/P10.md), commit `e15c759`

### P11 · Remember placement

- [x] Add four anchored corners, three sizes and a persistent collapse handle. Provide reposition and reset from the normal window.
- **Estimate**  5 hours
- **Dependencies**  P10
- **Acceptance**  T10 passes after unplug, rotate, scaling change and restart. Controls remain reachable.
- **Evidence**  [docs/evidence/P11.md](../../evidence/P11.md), commit `1a6732b`. In a test VM; T10 on a real desktop: [P16a](../../evidence/P16a.md).

### P12 · Guide first use

- [x] Implement device support check, plain-language permission rationale and a safe preview. Reopening the app reveals a lost panel. Prepare a tester build.
- **Estimate**  5 hours
- **Dependencies**  P08, P11
- **Acceptance**  A tester can try preview without permission and can enable shortcuts later without rebuilding the panel.
- **Evidence**  [docs/evidence/P12.md](../../evidence/P12.md), commit `f168e9d`. Checked in a test VM; no person has tried it yet.

## 4. Make it editable

Weeks 7 and 8 cover 20 hours. A tester can change the panel without triggering a command.

### P13 · Edit one tile

- [x] Open a normal GTK window on a working copy. Support named presets, constrained chord choices, labels, 12 icons and six colors. Show the canonical action.
- **Estimate**  6 hours
- **Dependencies**  P12
- **Acceptance**  Preview never dispatches. Cancel restores the original layout. T11 passes.
- **Evidence**  [docs/evidence/P13.md](../../evidence/P13.md), commit `bfa5ca4`. In a test VM. Save lasts until quitting, until P15.

### P14 · Arrange and resize

- [x] Implement drag to swap or move. Add a keyboard and touch alternative. Support wide tiles when the adjacent cell is clear.
- **Estimate**  5 hours
- **Dependencies**  P13
- **Acceptance**  T12 passes. An invalid drop leaves the layout unchanged and explains the conflict.
- **Evidence**  [docs/evidence/P14.md](../../evidence/P14.md), commits `6882d75` to `4955714`. In a test VM, with a mouse.

### P15 · Save and recover

- [x] Commit a validated new revision atomically. Keep a known-good backup, manage conflicts, support undo and test disk errors.
- **Estimate**  5 hours
- **Dependencies**  P14
- **Acceptance**  T13 passes on truncated data, a failed write and a restart after commit.
- **Evidence**  [docs/evidence/P15.md](../../evidence/P15.md), commit `c0a2566`. In a test VM.

### P16a · Try real hardware

Added on 2026-12-22. Everything up to P15 was checked in virtual machines, with a simulated mouse and touchscreen. The full matrix stays with P25. This is one early run, so that a problem with real touch or a real monitor shows before testers meet it.

- [x] Run T01 and T02 with a real touchscreen, T10 with a real monitor that is unplugged, and the checks of `tools/vm` on Plasma 6.6.
- **Estimate**  3 hours, from the reserve
- **Dependencies**  P15
- **Acceptance**  Record the result of each, or that the hardware wasn't there. Touch is only promised to testers if T01 and T02 passed with it.
- **Added 2026-12-25**  On Plasma 6.6, look at the tray too. Plasma 6.8 shows PointSlate's icon there while it runs, with a Quit of its own, and doesn't ask the user about a program without a window ([P24](../../evidence/P24.md)). Note what 6.6 does.
- **Under way 2026-12-27**  On a physical PC with Nobara 44 and Plasma 6.8.4, T01 and T02 passed with a real mouse, on the build `e679289`. A real touchscreen isn't there. dlnkd then changed the design ([record](../../evidence/Redesign-2026-12.md)), and T10 waits for a time that suits. On Plasma 6.6, PointSlate's icon is in the tray, now an icon of its own with its own menu.
- **Done 2026-12-28**  T10 passed on the same PC with a real monitor that was unplugged, on the build `0e0943b`. Touch was not run: the hardware wasn't there.
- **Evidence**  [docs/evidence/P16a.md](../../evidence/P16a.md)

### P16 · Observe the first five users

- [ ] Give five volunteers the written tasks. Collect timings and private feedback. Count successful installs separately from editor success.
- **Estimate**  4 hours
- **Dependencies**  P15, P16a
- **Acceptance**  Record a denominator for each task, permission refusals and the highest-frequency issue. Decide whether to revise.
- **Added 2026-12-22**  Before the first tester, from P24: a labeled test build with its quick start, a consent note, and a way to report a problem. Finding five people takes days, so P17, P21, P18 and P19 go on meanwhile. Only P20 waits for the results.
- **Prepared 2026-12-23**  The test build `PointSlate-test-7f1891d.flatpak` and the pages for testers are in [docs/tester/](../../tester/README.md): a quick start, the tasks, a consent note with four things left for dlnkd to decide, and a report form. Nothing has been handed out.
- **Changed 2026-12-23**  Testers aren't to be had soon. P16, and P16a before it, no longer come before the release work (P20a, P22 to P24). They have to be done before a candidate is frozen (P28), and P20 and P27 take up what they find.
- **Evidence**  _Link the test result, build, image or decision here._

## 5. Add media and sharing

Weeks 9 and 10 cover 20 hours. A second person can inspect and use an exported panel.

Changed on 2026-12-22: the order is P17, P21, P18, P19. P20 moves to weeks 11 and 12, where P21 was, because it waits for the testers of P16.

Changed on 2026-12-23: P20 is two tasks. P20a, the checks that need no testers, comes now. P20 itself waits for P16, which moved to before the candidate.

### P17 · Control a selected player

- [x] List MPRIS players and support Play/Pause, Next and Previous. Respect capabilities. Ask when multiple players are available.
- **Estimate**  5 hours
- **Dependencies**  P10
- **Acceptance**  T14 passes. Disappearing or unavailable players never redirect to a different device or shortcut.
- **Evidence**  [docs/evidence/P17.md](../../evidence/P17.md), commit `a254904`. In a test VM, with test players and Elisa.

### P18 · Import with a review screen

- [x] Use the file chooser. Read once within the cap, validate in memory and show resolved actions. Require confirmation and preserve the old profile.
- **Estimate**  5 hours
- **Dependencies**  P21
- **Changed 2026-12-22**  After P21, not before it: an imported panel becomes a new profile, as P21 says. With only one panel, an import could do nothing but replace it, and that would have been built and then taken out again.
- **Acceptance**  T15 and T16 pass. No live input occurs while importing or previewing a panel.
- **Evidence**  [docs/evidence/P18.md](../../evidence/P18.md), commit `0c2721e`. In a test VM. T15 passes, and T16 as far as it is about import; its last step, an export, passed with P19.

### P19 · Export a portable copy

- [x] Export one validated panel with stable order, no session state and no machine paths. Include a clear user-initiated replace step.
- **Estimate**  4 hours
- **Dependencies**  P18
- **Acceptance**  Both examples round-trip without changed button intent, even on another machine.
- **Evidence**  [docs/evidence/P19.md](../../evidence/P19.md), commit `7f1891d`. In a test VM. The other machine was the server that the VM runs on, for the kit's checker and PointSlate's reader. The replace step is the desktop's own question.

### P20a · Check accessible editing

Added on 2026-12-23, from P20: the part of it that needs no testers.

- [x] Check large text, contrast, motion, labels and pointer-free editing.
- **Estimate**  4 hours, of P20's 6
- **Dependencies**  P17, P19
- **Acceptance**  T17 passes: all editing works without drag, status is readable without color, and the live surface remains non-focusing. Document confirmed accessibility limits, and what could not be tried without a touch device.
- **Evidence**  [docs/evidence/P20a.md](../../evidence/P20a.md), commit `7a465e6`. In a test VM, with Orca read from its log and QEMU's touchscreen. T17 passes as far as a VM can run it: no real device, no real finger, and no setting for high contrast on that desktop to switch on. For the floating panel itself Orca says nothing.

### P20 · Fix the first-use failures

- [ ] Resolve the top observed issue. Seek one week of repeat-use feedback.
- **Estimate**  2 hours
- **Dependencies**  P16, P20a
- **Changed 2026-12-23**  The checks of T17 are P20a now. This is what needs testers, and it comes when P16 has been done: before P27.
- **Acceptance**  Repeat the failed task with fresh testers and record results.
- **Evidence**  _Link the test result, build, image or decision here._

## 6. Prepare one free release

Weeks 11 and 12 cover 20 hours. A user can switch layouts, update and recover their work.

### P21 · Support multiple profiles

- [x] Enable create, rename, duplicate, switch and delete for everyone. Include Browser and Listening. Keep at least one profile. Validate imports as new profiles.
- **Estimate**  5 hours
- **Dependencies**  P15
- **Changed 2026-12-22**  Moved up, to after P17 and before P18. It needs nothing from P16 to P20. "Validate imports as new profiles" is done with P18.
- **Acceptance**  At 12 profiles, explain the capacity limit and preserve all layouts. Switching while holding a tile cancels it. No account or supporter state exists.
- **Evidence**  [docs/evidence/P21.md](../../evidence/P21.md), commits `db19a98` to `5936a83`. In a test VM. Imports as new profiles are left for P18, as planned.

### P22 · Package a single free release

- [x] Build a per-user Flatpak on a clean runner. Use a stable app ID. Document runtime needs, install size and permissions.
- **Estimate**  5 hours
- **Dependencies**  P20a, P21
- **Changed 2026-12-23**  After P20a, and no longer after P20, which waits for the testers.
- **Acceptance**  T18 passes. The same artifact contains all features and works offline after setup.
- **Evidence**  [docs/evidence/P22.md](../../evidence/P22.md), commit `1504c1b`, with [docs/install.md](../../install.md) for runtime needs, sizes and permissions. In a test VM: the clean runner is a new container there, and the unsupported session is a start without Wayland. T18 passes as far as a VM can run it. The file has no icon, license or version number yet: those are the owner's to decide.

### P23 · Prove updates and rollback

- [x] Back up a customized profile, update the package in place, compare settings and restore on a fresh profile. Document rollback.
- **Estimate**  5 hours
- **Dependencies**  P22
- **Acceptance**  T19 passes. Preserve customized panels, reject unsupported files and offer safe recovery.
- **Evidence**  [docs/evidence/P23.md](../../evidence/P23.md), commit `69d6103`, with [docs/update.md](../../update.md) for updating and going back. In a test VM, between the file of P22 and the new one. T19 passes as far as a VM can run it. No build writes a newer form yet, so the file in one was made by raising its number.

### P24 · Prepare a test build

- [x] Write a short setup guide with supported versions, known issues, a consent note, issue form and third-party notices. Draft the project page.
- **Estimate**  5 hours
- **Dependencies**  P23
- **Acceptance**  A new tester can find the build and complete every step without live help. Keep the test build clearly labeled.
- **Evidence**  [docs/evidence/P24.md](../../evidence/P24.md), commits `b34981b`, `9ac2274`, `9e50277`, `e679289` and `095744b`, with the pages in [docs/tester/](../../tester/README.md) and the draft in [docs/site/pointslate.md](../../site/pointslate.md). In a test VM: a new user there follows the quick start's own commands, and the checks do the first minute and two of the tasks. Nobody has followed the pages yet: that is P16. The folder for testers is not ready to hand out while four places in the consent note are open.

## 7. Run a release candidate

Weeks 13 and 14 cover 20 hours. Test distribution, input integrity and recovery on the exact build.

### P25 · Verify the native input matrix

- [ ] Run T20 and T21 on every advertised setup, including one physical touchscreen. Capture action counts and timings from a harmless test app.
- **Estimate**  6 hours
- **Dependencies**  P24
- **Acceptance**  Record per-machine results, exact builds and logs of failures. Remove untested claims.
- **Evidence**  _Link the test result, build, image or decision here._

### P26 · Check the free download path

- [ ] Test the project page in a private preview on desktop and mobile. Try with the optional support destination disabled and verify a direct release link.
- **Estimate**  4 hours
- **Dependencies**  P24
- **Acceptance**  T22 passes. Users can get the complete build without a sign-in, contribution or payment prompt. No money is transferred during testing.
- **Evidence**  _Link the test result, build, image or decision here._

### P27 · Triage and retest

- [ ] Repair blockers first. Add regression cases for each. Rerun affected flows and reproduce failures on the packaged build.
- **Estimate**  6 hours
- **Dependencies**  P16, P20, P25, P26
- **Changed 2026-12-23**  Also after P16 and P20: what the five testers find is triaged here, and no candidate is frozen without them.
- **Acceptance**  No unresolved launch blockers. Escalate misses to the reserved weeks.
- **Evidence**  _Link the test result, build, image or decision here._

### P28 · Freeze a candidate

- [ ] Tag the tested revision. Verify signatures or checksums and publishable install, recovery and compatibility notes. Check name and licenses.
- **Estimate**  4 hours
- **Dependencies**  P27
- **Added 2026-12-24**  The license is MIT, by dlnkd's decision. The source of the tagged revision has to be offered at the same place as the file: one part of the program is made from a protocol file under the LGPL, which asks for that ([P24](../../evidence/P24.md)).
- **Added 2026-12-25**  The source will be public on dlnkd's GitHub, by dlnkd's decision: the whole repository with its history. So that place is the repository, at the tagged commit, and the file belongs with it. Once it is there, the pages for testers, the project page and the README name its address.
- **Acceptance**  Reinstall the exact artifact and compare its digest with release notes. Keep the previous build ready.
- **Evidence**  _Link the test result, build, image or decision here._

## 8. Launch and measure

Weeks 15 and 16 cover 20 hours. Ship only a passing candidate and collect useful feedback.

### P29 · Produce a silent walkthrough

- [ ] Record the browser use case, show the editor and display the tested platform and free download location. Provide captions, stills and alt text.
- **Estimate**  5 hours
- **Dependencies**  P28
- **Acceptance**  A muted viewer sees the original problem and result within 15 seconds.
- **Evidence**  _Link the test result, build, image or decision here._

### P30 · Prepare the project page

- [ ] Use the website brief for the release page. Include compatibility, permissions, changes, recovery, downloads and issue reporting. Keep optional support separate.
- **Estimate**  4 hours
- **Dependencies**  P26, P29
- **Acceptance**  A visitor can distinguish available and planned software. The download and issue links work without a funding link.
- **Evidence**  _Link the test result, build, image or decision here._

### P31 · Make the release decision

- [ ] Recheck the release criteria. If they pass, publish, verify the live download and share only in permitted communities.
- **Estimate**  5 hours
- **Dependencies**  P30
- **Acceptance**  Record the release URL, exact package digest and first-run result, or record the reason for holding.
- **Evidence**  _Link the test result, build, image or decision here._

### P32 · Support and decide

- [ ] Check issues after 48 hours and seven days. Schedule the day-30 review. Record repeat use, recurring issues and support minutes.
- **Estimate**  6 hours
- **Dependencies**  P31
- **Acceptance**  Keep a written decision log. Pause affected downloads for critical failures. Tie the next feature to repeated evidence.
- **Evidence**  _Link the test result, build, image or decision here._
