# PointSlate

**In development · test builds only · for KDE Plasma 6 on Wayland**

PointSlate is a small panel of buttons that floats above your windows. A button presses a keyboard shortcut in the window you are working in, such as "reopen the closed tab", or asks your media player to play, pause or change the track. You use it with the mouse, without reaching for the keyboard, and the panel never takes the keyboard from the window you work in.

![The panel in the corner of the screen, over a browser: six buttons, and above them its name, its state and Edit](docs/site/panel.png)

## Where it stands

There is no release yet, and nothing to download. PointSlate has been tried in virtual machines, by its own checks, and nobody but its author has used it. Builds so far are test builds with the version 0.1.x. The first release will be 1.0.0.

- It is for KDE Plasma 6 in a Wayland session, and for nothing else. It was tested with Plasma 6.8 on Fedora KDE 45, and an earlier build with Plasma 6.6 on Kubuntu 26.04: see the [support matrix](docs/support-matrix.md).
- It is used with a mouse. Touchscreens, and waking from sleep, are untested on real hardware.
- [PLAN.md](PLAN.md) says what is done and what comes next. [docs/evidence/](docs/evidence/) has a record of each task: what was built, how it was checked, and what the checks could not show.

## What it does

- **It starts with two panels:** one for a browser, with new tab, next tab, reopen tab, find, address bar and play or pause, and one for listening.
- **You make the buttons your own.** Each has a label, a color, an icon, a place, and what it does: a shortcut made of Ctrl, with or without Shift, and a letter or Tab, or a media button.
- **You keep up to twelve panels,** and put the one you need in use.
- **You can pass a panel on as a file.** Before a panel from a file is added, PointSlate shows every button and what it really does.
- **It stays out of the way.** The panel can be made small, moved to any corner, or folded to its grip.

![The editor: a draft of the panel on the left, and the selected button's label, action, color and icon on the right](docs/site/editor.png)

## What it asks for

To press shortcuts for you, PointSlate needs the keyboard. It asks the desktop for it, through the RemoteDesktop portal, and the desktop asks you, at every start. Plasma's question is called "Remote Control Requested" and speaks of moving the pointer and typing keystrokes: it says that whatever a program asks for. PointSlate asks for the keyboard only.

- Until you say yes, the panel is a preview: each button says what it would do, and nothing is sent.
- It presses only what one of your buttons says, and only while the panel says Ready. There is one exception: with more than one keyboard layout, it may press Shift up to three times in its own window when the permission arrives, to find out what your desktop reports.
- The permission ends when you quit PointSlate, and you can end it in your desktop's tray at any time.
- As a Flatpak it has no network and none of your files. [docs/install.md](docs/install.md) lists what the package may do.

## Building it

You need Rust 1.100.0, which `rust-toolchain.toml` pins, and the development files of GTK 4.18 or newer and of GTK 4 Layer Shell.

    ./check.sh                          # formatting, lints, tests, a release build, and the project's other checks
    ./check.sh --fresh                  # the same for a clean checkout of the last commit, in a container
    tools/in-container.sh ./check.sh    # on a computer without Rust or a new enough GTK, with Podman or Docker

After that the program is `target/release/pointslate`. It needs a Plasma 6 Wayland session to show its panel.

    tools/build-flatpak.sh              # the Flatpak, with Podman, as an ordinary user

That builds the last commit in a new container, without the network for the program itself, from what `packaging/` names. The result is `PointSlate-<version>-<commit>.flatpak` in `target/flatpak-release/`. [docs/install.md](docs/install.md) says how to install and remove it, and [docs/update.md](docs/update.md) how a newer build takes the place of an older one.

## What is where

| | |
|---|---|
| `crates/pointslate-core` | Panels, buttons and their rules, the file format, and where the panel goes. It has no display or desktop code, so it is tested without one. |
| `crates/pointslate-app` | The program: the panel, its windows, the keyboard through the portal, and media players |
| `packaging/` | The Flatpak: its manifest, the entry for the desktop's menu, the icon, and the list of crates with their checksums |
| `tools/` | What builds and checks it. `tools/vm/` has the checks that drive a test VM, and `tools/receiver` is a window that reports the keys it gets. |
| `docs/` | Installing and updating, the support matrix, the third-party notices, the record of each task in `evidence/`, the pages for testers in `tester/`, and a draft of the project page in `site/` |
| `docs/kit/` | The planning kit that the project started from, under its working name Pinrow: the plan, the design, the specification, the tasks and the tests |

## License

PointSlate is free software under the [MIT license](LICENSE). It is built from other people's free software: [docs/third-party.md](docs/third-party.md) lists it, and the package carries the license texts.

One part of the program is made from a protocol file of KDE's under the LGPL-2.1-or-later. For that part, the source of a build belongs at the same place as the build. A build says which commit of this repository it was made from: in its file's name, and when asked with `pointslate --version`.
