# Pinrow | Product and development plan

Working name · 18 December 2026 · Revision 2.0

This is a proposed product. The screens illustrate a design. Native behavior and repeat use remain unverified. The dlnkd.com layout is a proposal.

One free download for KDE Plasma on Wayland. All layouts, presets and updates are included. Visitors can support PointKeys and Pinrow through dlnkd.com if they choose. Plan for 160 hours plus 20 hours of contingency. Spend $0 on the first experiment.

## The decision in one page

Build a standalone shortcut panel for people who use a Linux PC from the couch. First prove that a tap acts on the intended window without pulling keyboard focus away.

### The first use case

Someone closes a browser tab by mistake. The keyboard is across the room. One tap on Reopen tab should restore it and leave the browser ready for the next click. Use this sequence in the first walkthrough and repeat it for every release candidate.

**Start with the environment you can test**  
Use the experience from PointKeys with mouse input, touch, focus and packaging. Give Pinrow its own app ID, data and release cycle. It must coexist with PointKeys and leave the configured virtual keyboard alone. [1]

### What has to be true

**01 · People can use it without a call.**  
A new user can load the example, restore a test tab and customize a button using only the interface and a short guide.

**02 · The desktop allows it.**  
Test keyboard-only permission, non-focusing clicks and clean cancellation in a packaged build. A design review cannot establish these properties.

**03 · Every feature works without payment.**  
Ship one free app with profiles, imports and updates. Keep financial support on the website. Anyone can download, report an issue and get the same help.

### Find the details

The sections below cover the intended user, both screens, release scope, architecture, input and file contracts, build order, testing, packaging, dlnkd.com, costs, launch, risks, and the first work session. The kit adds a full backlog and a release test form.

## Who would choose this?

The first audience is a KDE user with a TV, a handheld in desktop mode or a touch display. They can point at the screen but reaching a keyboard interrupts what they are doing.

### Three jobs to test

| Situation | What the person needs | How to observe success |
| --- | --- | --- |
| Couch browsing | Find a word, select the address bar or reopen a tab with the mouse. | Complete the task in a maximized browser without leaving the seat. |
| Touch display | Use a small set of large buttons without a full on-screen keyboard. | Hit the intended tile 10 times on a real display without a neighboring action. |
| Music while working | Control the chosen player while a different window stays active. | Pause, resume and skip without switching apps or controlling the wrong player. |

### The alternatives change the pitch

Elgato already offers virtual keys with mouse and touch support. Its documentation describes unlock options involving qualifying hardware or Mobile Pro. A native panel that works on the same screen without an accessory or phone is the proposition to test. [2]

The open-source deckd project renders a control surface in a browser and can change layouts automatically. Tablet Pro offers touch shortcuts and profiles for Windows. Pointing to a grid of buttons alone gives people little reason to switch. [3, 4]

**Test the habit**  
A KDE user asked for configurable touch shortcuts, and PointKeys illustrates the couch use case. Try a week with five people. Which shortcut do they reach for again once the novelty has worn off? [1, 5]

### Copy for the Pinrow project page

“Reopen a tab, find a word or pause music with one tap. Build a shortcut panel for your KDE desktop and keep it beside the app you are using.”

Use original artwork and a distinct name. Check naming availability before public release. Avoid claims of affiliation, compatible plugins or equivalent hardware features.

## The panel in use

The panel is a small surface over the working app. The grip controls placement, the status word explains whether taps can run, and Edit opens a separate window.

The proposed panel shows a grip, Browser, Ready/Paused status and Edit. The first row is New tab, Next tab, Reopen tab. The second row is Find, Address, Play / pause. Each button has an icon, label and a smaller action hint.

### First minute

**01 · Open in Preview.**  
Show the example before requesting permission. A tap previews the expected effect locally. Explain that keyboard shortcuts go to whichever app has focus.

**02 · Enable shortcuts.**  
Request keyboard access only when asked. If denied, keep Edit and Preview usable. Give the user a visible Retry button. Never loop a permission request.

**03 · Return to the browser.**  
Refocus the browser and tap Arm on the paused panel. When it reads Ready, tap Reopen tab. The panel indicates that it sent the shortcut. The browser controls the result.

**Always provide an exit**  
The grip opens placement, collapse, pause and quit controls. A collapsed panel leaves a reachable handle. Launching the app again restores a missing panel. The initial desktop target is a regular or maximized window.

## Make editing reversible

The editor takes normal keyboard focus. It suspends live output and works on a draft, so dragging a tile can never send the shortcut it represents.

The example selects button 03, Reopen tab. Its inspector shows Ctrl + Shift + T, color choices, Move, Icon and Width. Cancel and Save panel return to a disarmed panel. The editor is a proposed design only.

### The editing contract

| Control | Expected behavior |
| --- | --- |
| Choose an action | Pick a preset or build a chord with labeled controls. Show the resulting keys even when the label is custom. Preview describes the action without sending it. |
| Arrange | Drag to move or swap equal-width tiles. Move also works by selecting a destination or using arrow keys. Reject overlaps with a clear explanation. |
| Customize | Choose a built-in icon, palette color, short label and one or two cells. Offer small, standard and large panel scales. Preserve visible focus and accessible names. |
| Commit | Undo the last edit. Cancel discards the draft after confirmation. Save validates and writes a new revision. Return paused until the user explicitly rearms. |

**Paper prototype**  
Edit on the panel and Save or Cancel here link between the two drawings. The PDF has no live keyboard behavior. Use these views to test comprehension before implementing drag and drop.

## What ships in version 1

Everyone gets the complete app. Use one build, one download and one update path. Supporters receive the same features, release dates and help as everyone else.

| Feature | Included for everyone | Behavior to verify |
| --- | --- | --- |
| Panel | One 3 by 2 panel with one to six tiles, four corner positions, three sizes and a collapse handle. | Keep the handle reachable after a screen change. |
| Editor | Add, move, remove, undo, preview, save and cancel. Choose from 12 icons, six colors and two tile widths. | No live input while editing. Save returns to Paused. |
| Actions | Ctrl with optional Shift and a letter or Tab. Selected-player Play/Pause, Previous and Next. | Disable unavailable actions. Never retry a missed tap. |
| Profiles | Keep up to 12 named layouts. Create, duplicate, switch, rename and delete. Include Browser and Listening. | Switch from the header. Keep at least one layout. Explain the limit without losing edits. |
| Files | Review, import and export individual panels. Recover a saved copy, reset placement and work offline after setup. | An invalid import never changes the active layout. Restore a backup after a failed update. |

### Support boundaries

Lead target for the first build is Fedora KDE on x86-64 with Plasma 6 and Wayland. Try Kubuntu 26.04 as a second setup. Record actual versions, including the portal backend. Only list configurations that pass. SteamOS Desktop Mode is a separate test target.

Defer Windows, macOS, GNOME, X11 sessions, game mode, exclusive fullscreen, login screens and elevated targets. Avoid claims of universal compatibility. Mouse and real touch each require evidence.

**Keep a clear boundary around automation**  
No arbitrary scripts, command lines, plugins, text expansion, clipboard reads, remote control, unattended loops, hidden services or timed macros. Launchers, custom artwork and radial layouts can wait until there is repeated demand.

## One app with two windows

Use a Rust workspace. Keep the data model, validation and state transitions independent of GTK and the desktop. That leaves a practical route to a Windows version later.

The live surface and editor exchange events with a pure Rust core. The core reads validated data from the profile store and sends bounded, typed requests to the keyboard and media adapters. Preview uses a fake adapter.

| Module | Responsibilities and boundary |
| --- | --- |
| pinrow-core | Own Panel, Tile, Action, Capabilities, Gesture, Mode and Revision. A pure update function returns a new state and a list of effects. Unit tests run without a display. |
| pinrow-ui | GTK4 via gtk-rs. Layer shell anchors the panel. A regular GTK window edits a copy. Reuse a tile component. Keep all widget operations on the GTK main thread. [6, 7] |
| pinrow-platform | Use ashpd for portal sessions, reis for EI, libxkbcommon for keymaps and a D-Bus client such as zbus for MPRIS. Prove exact crate versions together. [8-11] |
| pinrow-store | Use serde with typed enums, explicit version checks and a strict reader. Write local profile revisions. Make imports an explicit transaction. |
| pinrow-app | Run one instance. Route a second launch to Show. Own the event loop and worker lifetime. No accounts, license checks or background network service. |

**Keep the UI responsive**  
Send a bounded, single-flight request to the desktop worker. It returns Sent, Unavailable, Cancelled or Uncertain. Receive results on the main loop, tagged with the profile and session generation. Ignore stale completions.

## Prove focus and shortcut delivery

The app can request a non-focusing surface and a keyboard session. These are separate capabilities. Prove both inside the intended package before spending time on polish.

### Two distinct jobs

For the live panel, initialize gtk4-layer-shell before mapping the GTK window. Set keyboard mode to None, use the top layer, anchor to the chosen output and keep the input region tight to the controls. Layer shell permits touch and pointer interaction without keyboard focus. [6, 7]

For the shortcut, use the XDG RemoteDesktop portal locally. Explain the system dialog before it appears. Ask only for keyboard control. Skip screen capture, pointer access, clipboard access and persistent authorization. The app has no network listener. [8]

### Connection sequence

**01 · Check capabilities before showing Enable.**  
Verify Wayland, layer shell, portal version and keyboard availability. If missing, expose a readable reason and keep the editor and safe preview working.

**02 · Ask from the ordinary setup window.**  
CreateSession, SelectDevices with keyboard only, then Start. Verify the granted devices. Cancel or deny returns to Preview. Never reprompt without an explicit user action.

**03 · Establish a single input route.**  
Prefer ConnectToEIS. Wait for an available keyboard, a usable map and a resumed device. If EIS is unavailable, test portal Notify calls in a new session. Never mix both routes in an EIS session. [8, 9]

**04 · Resolve the action against the active layout.**  
Use the supplied keymap, current group and modifier state. Test the actual keycode convention of each backend. Disable a chord when a mapping is ambiguous. Never assume a US layout. [10]

**A panel cannot promise which window will receive a key**  
The desktop sends the chord to the current focus. The profile name is a label. It cannot bind a shortcut to a specific app. Explain this in setup, require rearming after edits, and block obvious unsafe states. If a surface steals focus or delivery is unreliable, stop the release.

## Failure behavior and privacy

A clean response to an interrupted tap matters more than adding another action. No request survives a lock, permission change or new editing session.

### Rules for one tap

| Event | State change and observable outcome |
| --- | --- |
| Pointer or touch down | If armed and idle, store the tile ID, contact, profile revision and session generation. Highlight immediately. Send nothing until release. |
| Leave, cancel or drag | Latch cancellation until release. A second contact cancels the first. Deduplicate promoted mouse clicks by gesture ownership. Holding never repeats. |
| Valid release | If still on the original tile and current revision, emit exactly one command. Suppress overlapping work. Do not queue or replay missed taps. |
| Send interrupted | Send modifiers, then key down and up, then release modifiers in reverse order. Track only owned keys. On error release what is possible, disarm and report uncertainty. |
| Mode or session changes | Opening Edit, switching profiles, locking or losing a device cancels pending gestures. On portal closure discard the handle and return to Preview. Require rearming. [12] |

### Keep music controls independent

Use MPRIS for a selected player. With one capable player, show its name before use. If several are available, ask the user to choose. Check capability flags before each operation. A missing player disables its actions until the user confirms a target. [11]

### Keep personal data out of the product

Do not record physical typing, window titles, media titles or clipboard contents. Default diagnostics stay local. An optional report preview may include versions, capability flags, time bucket and error codes. The user reviews it before sharing.

**Verify lock behavior on each desktop**  
Use portal session closure, EI pause events and monitor signals as available. Screensaver state alone cannot establish that a session is unlocked. If the live test cannot rule out input to a locked desktop, block that build. [12]

## Portable panels and safe recovery

One JSON file describes one panel. Keep placement, permissions, local profile IDs, player selections and operating system details out of the exchange format.

```json
{
  "version": 1, "name": "Browser",
  "grid": {"columns": 3, "rows": 2},
  "buttons": [{
    "id": "restore", "slot": 2, "span": 1,
    "label": "Reopen tab", "icon": "restore", "color": "lilac",
    "action": {"type": "chord", "keys": ["Ctrl", "Shift", "T"]}
  }]
}
```

| Check | Import rule |
| --- | --- |
| Bytes and shape | Read up to 64 KiB plus one byte. Reject excess, invalid UTF-8, duplicate keys, non-integer numbers, nesting beyond 12 levels, newer versions and unknown fields. |
| Identity and layout | Require unique lowercase tile IDs, one to six buttons and row-major slots 0 to 5. A two-cell tile extends right with no overlaps or crossing a row boundary. |
| Labels and actions | Panel names use 1-32 characters and labels 1-18. Reject blank values and unsafe control characters. Allow only the specified icon, color, key and media values. |
| Review and commit | Display the resolved action for every label. Preview never sends input. Ask before replacing anything. An import error leaves the active panel unchanged. |

### Storage and migration

Save the versioned collection under the app’s XDG configuration directory. Keep placement in local state. Flush and validate a temporary file in the same directory, keep a known-good backup, then atomically replace and sync. [13]

On failure preserve the file. Offer recovery or a fresh draft. Migrate a copy one version at a time. Reject newer data and conflicting edit revisions without overwriting either.

**Included in the planning kit**  
The kit has a schema, two valid panels, ten rejection cases and five raw input checks. Enforce read limits before allocating data in the native importer.

## A part-time delivery schedule

Plan for ten hours a week. Each two-week block includes design, implementation, tests and notes. The sequence assumes one person and access to a Plasma desktop.

| Weeks | Issues | Work product | Decision at the end |
| --- | --- | --- | --- |
| 01-02 | P01-04 | Real shortcuts in a packaged build. | Continue only if consent, focus and one action per tap work reliably. |
| 03-04 | P05-08 | Gesture rules, keymaps, failure recovery and second setup. | Narrow supported configurations to those that pass. |
| 05-06 | P09-12 | Browser panel, placement, size and first-run guidance. | A new tester opens a preset and recovers a hidden panel. |
| 07-08 | P13-16 | Editor, undo, storage and five first-use tests. | Fix onboarding if fewer than four finish without help. |
| 09-10 | P17-20 | Media, import, export and usability fixes. | Check repeat use and ask what belongs in the next preset. |
| 11-12 | P21-24 | Profile switching, one package and a recovery rehearsal. | Verify update, offline use and recovery before the beta. |
| 13-14 | P25-28 | Native test matrix and a frozen release candidate. | Any serious input, recovery or delivery defect blocks launch. |
| 15-16 | P29-32 | Walkthrough, project page, release and first-week support. | Confirm the free download works. Track fixes and repeat use. |
| 17-18 | Reserve | Up to 20 extra hours for fixes or delays. | Use only as needed. Cut optional features before adding more time. |

### What determines the calendar

The base estimate is 160 hours. The schedule with contingency is 180 hours, about 23 weeks at eight hours a week or 15 weeks at twelve. Recruiting, testing and device access can add calendar time.

**The site can start with PointKeys**  
PointKeys can have a page now. Label Pinrow as a concept until a working build exists. A website or payment service delay should never hold up a tested release. Review actual use 30 days after release.

## Tests that can block a release

The kit includes 22 repeatable tests. Record every result against the build digest, desktop and portal versions, keyboard layout, display scale and physical input used.

### Test at three levels

**01 · Every change**  
Test layout, undo, import and failure recovery on fake adapters. Run lint, unit and integration checks and feed the reducer synthetic events.

**02 · Every test build**  
Use a disposable browser profile and a receiver counting only its own events. Check launch, permission, focus, editing, media and recovery.

**03 · Every release candidate**  
Test the exact release package on the supported host matrix. Keep real-device results distinct from simulated and automated checks.

| Area | Proposed acceptance criterion |
| --- | --- |
| Input integrity | 100 activations per advertised device mode and configuration, including 20 long holds. Exactly 100 correct results. Zero extra input, stuck keys or focus theft. |
| Cancellation | No action after leaving a tile, starting a second contact, locking, editing, changing profiles or losing permission. Two separate taps still produce two commands. |
| Desktop coverage | Test the lead Fedora KDE setup and candidate Kubuntu setup. Include Firefox, a text editor, a media player and an XWayland sample. Exercise US and German layouts. |
| Readability | Check 100%, 150% and 200% scales. Aim for 48 logical pixels minimum per live target and 4.5 to 1 label contrast. Verify keyboard-only editing and reduced motion. |
| Response | Measure 200 warm sends against a local receiver. Aim for p95 below 100 ms and idle use under 1% of one CPU core over 60 seconds. Record misses and hardware. |

**Release rule**  
Block on unintended output, lock-screen input, lost data, startup failures or a blocked free download. Document other issues and omit untested claims.

## Distribution without an account

Offer the same per-user Flatpak to everyone. Installation may need internet access to fetch the runtime. Once installed, the app works locally.

### Package early

Use one stable Pinrow app ID under a namespace you control. Pin the runtime and SDK, build layer shell, vendor reviewed Cargo inputs and lock the manifest. Test the package in week 2.

Request Wayland and narrow media-player bus access. Verify player discovery in the sandbox. Use the file chooser portal. Avoid broad bus, device, home and network permissions. [14]

| Step | What a tester should be able to do |
| --- | --- |
| Install | Install the free build as an ordinary user. Test a clean profile without the runtime. A single-file bundle omits dependencies. Provide the runtime source and size. [15] |
| Update | Back up a panel, verify release notes and artifact digest, install the new build, confirm the draft and live panel still work. Use manual updates in version 1. |
| Transfer | Export a panel, open it on another machine and inspect the actions before importing. Check that the local layout and desktop permissions remain independent. |
| Roll back | Close the app. Keep a copy of current data. Install the last known-good build and load a compatible backup. Explain newer, unsupported profiles without modifying them. |
| Remove | Revoke any active desktop permission and uninstall the application. Explain local data retention and optional cleanup. No change to the system keyboard or PointKeys. |

### Release checklist

Tag one commit and build the release from it. Archive the lockfile, manifest, dependency and asset notices, test results and SHA-256 digests. Sign the release manifest and document verification. Reinstall the exact candidate before publishing.

**Support stays asynchronous**  
Provide a troubleshooting page and one written issue form. Use disposable examples and version details. Never request passwords, raw key logs or a remote session.

## One home for both projects

Use dlnkd.com to help people find a tool, see it work and get it for free. Place one optional support link below the software. Keep payments out of both apps.

**Homepage concept**  
Free tools for KDE Plasma. Type from the couch or keep your favorite shortcuts within reach. Lead with Get PointKeys. Label Pinrow as planned and offer See the concept. Below the projects, show Support development with an optional one-time tip link. Bug reports and feedback help too.

### The path to a download

Start with PointKeys. Show each project’s status, a short demonstration, compatibility, installation steps, release notes and a way to report an issue. Add the Pinrow download only after a tested build is ready. Check old links before any domain change.

**One optional way to contribute**  
Consider Ko-fi Free with one-time tips. Turn off Standard to avoid its 5% platform fee on these tips. Processing fees still apply. Check which name and email the payment provider displays. If the link fails, remove it and keep the downloads available. [16, 17]

## A budget that works without tips

Assume contributions total $0. Set spending by what you can afford to put into a hobby. Keep the apps free even if the support page earns nothing.

| When | Maximum | Reason |
| --- | --- | --- |
| Technical proof | $0 | Use equipment you have. Borrow a touch display or mark touch unverified until you can test it. |
| Domain, if needed | $25 | A suggested first-year cap. Check ownership, availability and renewal cost. Keep the current address if the cost is too high. |
| Optional user study | $100 | Five thank-you payments of up to $20 after the prototype works. Pay regardless of feedback. Volunteer testing can cost $0. |
| Left uncommitted | $875 | This remains from the original $1,000 even if you spend both allowances. Keep it outside the project budget. |

### Measure usefulness independently of funding

| When | Question | Decision |
| --- | --- | --- |
| Week 2 | Can you restore a tab with a real tap? | Require one action per tap, correct focus and clear permission controls. |
| Week 8 | Can people get started on their own? | Four of five should restore a tab, edit a tile and restart within five minutes each. Fix the main obstacle if fewer succeed. |
| Week 10 | Which shortcut did they keep using? | Look for three of five using the app on three or more days. Choose the next preset from actual use. |
| After 30 days | Can one developer maintain both projects? | Review bugs, fixes, recurring questions and time spent. Keep costs and optional tips in a separate log. |

**Let the software do the talking**  
Make a 15-second silent clip. Close a sample tab, restore it with one tap, then move the button in the editor. Finish with the supported platform and the download address. Captions and a still image make the demonstration easier to follow.

## Risks and expansion decisions

Treat every platform, permission and new feature as an ongoing support commitment. Use the smallest change that addresses an observed problem.

| Risk | Early warning | Response |
| --- | --- | --- |
| Focus changes | A tap selects the panel or writes into an unintended window. | Stop release. Reproduce with an isolated receiver. Remove unsupported configurations. |
| Portal friction | Users refuse the system dialog or see it on every tap. | Explain the scope in Preview. Reuse one approved session during the run. Never bypass consent. |
| Linux variations | The same bundle behaves differently on two hosts. | Publish exact tested versions. Fix one supported combination before adding more. |
| Loss of data | An import silently changes existing buttons. | Pause distribution. Restore from the last good revision, add a fixture and retest upgrades. |
| Support link | Someone thinks payment unlocks a feature. | Keep the primary download visible. Move the optional tip below the project information. |
| Support overload | Support takes over two hours weekly for two weeks. | Document the repeated issue, narrow the matrix or suspend new features until manageable. |

### Only after the first evidence

**01 · First two updates**  
Fix reliability and installation problems. Try a requested preset or larger grid before a plugin system. Keep a rollback path and add a regression test for each defect.

**02 · Automatic profile changes**  
If five users independently request this, prototype an optional KWin integration. Use an app identifier with consent. Ignore titles, allow manual overrides, and keep manual switching when detection fails. [18]

**03 · Windows 11 feasibility**  
If there are ten specific Windows requests, or the Plasma route fails, budget a separate 20-hour experiment. Test a non-activating window, touch focus and standard-privilege input. Keep the core portable and re-estimate the UI. [19, 20]

## The first work session

Use the first two hours to set up the smallest useful experiment. Keep the project separate from PointKeys. Start with a single button and a focused browser.

### Two hours to establish a baseline

| Time | Action | Evidence to keep |
| --- | --- | --- |
| 0-20 min | Record the lead desktop, display scale, keyboard layout, available touch hardware and package tools. | One environment record. Flag missing equipment immediately. |
| 20-45 min | Review the two design drawings and the default Browser file. Pick a disposable test page and receiver. | A short capture of Ctrl+L and Ctrl+Shift+T on a physical keyboard. |
| 45-85 min | Create the private Rust workspace and write a test for one valid release, a long hold and a cancelled touch. | A build log and three reducer tests, or a precise setup blocker. |
| 85-120 min | Open the smallest layer surface with a visible counter. Check whether clicking it moves the browser caret. | A clip of the interaction or the exact unsupported capability. Resume with P02. |

### How to direct a coding assistant

Give it one ticket at a time, with the panel schema and its acceptance tests. Keep control of the interaction design and test it personally. Ask for the smallest reviewable change, test evidence and any assumptions it could not check.

**First implementation brief**  
“Build the Rust workspace and a non-focusing GTK4 panel with one large test button on Plasma Wayland. Count complete clicks and touch releases. Do not send real shortcuts yet. Show that cancel, drag-out and long hold behave correctly. State which checks require a physical device.”

### What is in the kit

Start with Build-Checklist.md and P01 through P04. Use one issue file per development task. Copy Release-Tests.md for each candidate. The schema and its fixtures define the data contract. The kit also includes a user study and draft dlnkd.com copy.

The plan contains design drawings and a reference data checker. Native execution, desktop compatibility, repeat use, naming clearance and download delivery still require verification.

## Sources and verification

Select any row to open its source. Documentation establishes what to test. Only tests of a packaged build can establish the supported configurations.

### Product evidence

1. [PointKeys public introduction](https://www.reddit.com/r/linuxapps/comments/1ymmo6i/pointkeys_an_onscreen_keyboard_for_kde_plasma_on/) · First use case and tested devices

2. [Elgato Virtual Stream Deck](https://help.elgato.com/hc/en-us/articles/35492041288337-Elgato-Stream-Deck-How-to-Add-and-Remove-a-Virtual-Device-Virtual-Stream-Deck) · Features and unlock options

3. [deckd project documentation](https://github.com/jonocodes/deckd) · Browser-based alternative

4. [Tablet Pro Studio](https://tabletpro.com/product/tablet-pro-studio/) · Windows touch controls

5. [KDE user request](https://www.reddit.com/r/linuxquestions/comments/xbt57b/) · Anecdotal interest only

### Linux input and media

6. [GTK4 Layer Shell](https://github.com/wmww/gtk4-layer-shell/blob/main/README.md) · KDE support and link order

7. [Wayland layer-shell protocol](https://wayland.app/protocols/wlr-layer-shell-unstable-v1) · Input semantics and anchoring

8. [XDG RemoteDesktop](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.RemoteDesktop.html) · Grant and input session lifecycle

9. [Rust EI bindings](https://docs.rs/reis/latest/reis/) · Proposed keyboard adapter

10. [libxkbcommon](https://xkbcommon.org/doc/current/group__components.html) · Keymap and symbol resolution

11. [MPRIS player interface](https://specifications.freedesktop.org/mpris/latest/Player_Interface.html) · Transport commands and capabilities

12. [XDG session monitoring](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Inhibit.html) · State changes and session loss

### Storage and packaging

13. [XDG base directories](https://specifications.freedesktop.org/basedir/latest/) · Configuration and state

14. [Flatpak sandbox permissions](https://docs.flatpak.org/en/latest/sandbox-permissions.html) · Wayland and D-Bus scope

15. [Flatpak single-file bundles](https://docs.flatpak.org/en/latest/single-file-bundles.html) · Runtime and distribution limits

### Optional support

16. [Ko-fi fee schedule](https://help.ko-fi.com/hc/en-us/articles/360002506494-Does-Ko-fi-take-a-fee) · Free and Standard settings

17. [Ko-fi creator privacy](https://help.ko-fi.com/hc/en-us/articles/115004001294-What-personal-information-is-shared-on-Ko-fi-as-a-creator) · Names visible during payment

### Future platforms and features

18. [KWin scripting API](https://develop.kde.org/docs/plasma/kwin/api/) · Optional window activation signals

19. [Microsoft window styles](https://learn.microsoft.com/en-us/windows/win32/winmsg/extended-window-styles) · Non-activating desktop windows

20. [Microsoft SendInput](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput) · Windows input restrictions

**Before shipping**  
Recheck platform rules and fees at release. Treat dates, targets, costs and workload as estimates. Record the actual test versions and replace estimates with observations as you go.
