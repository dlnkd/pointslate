# PointSlate

**Beta · for KDE Plasma 6 on Wayland, and a first beta for Windows 11 · [download](https://github.com/dlnkd/pointslate/releases) · [dlnkd.com/pointslate](https://dlnkd.com/pointslate/)**

PointSlate puts a small slate of buttons above your windows. A button presses a keyboard shortcut in the window you are working in, such as "reopen the closed tab", or asks your media player to play, pause or change the track. You use it with the mouse, without reaching for the keyboard, and the slate never takes the keyboard from the window you work in.

> **AI disclosure:** an AI coding assistant (Claude) wrote the code in PointSlate. I designed and tested it.

![The Browser slate on a colorful desktop: New tab (Ctrl+T), Next tab (Ctrl+Tab), Reopen tab (Ctrl+Shift+T), Find (Ctrl+F), Address (Ctrl+L), and Play / pause for the music player Elisa](docs/site/browser.jpg)

*A screenshot of the Browser slate, made larger. Wallpaper by Milad Fakurian. [See it at its normal size over Firefox](docs/site/panel.png).*

## Where it stands

PointSlate is a beta, with the version 0.1.x. It has been tried by its own checks in virtual machines, and by its author on one PC. Nobody else has used it yet, so please [say what goes wrong](docs/report.md). 1.0.0 comes when other people have used it.

- It is for KDE Plasma 6 in a Wayland session. A [version for Windows 11](docs/windows.md) is a first beta, tried in one virtual machine. The current design was checked with Plasma 6.6 on Kubuntu 26.04, and its author uses it with Plasma 6.8. Earlier builds were tested more widely: see the [support matrix](docs/support-matrix.md).
- It is used with a mouse. Touchscreens, and waking from sleep, are untested on real hardware.
- [PLAN.md](PLAN.md) says what is done and what comes next. [docs/evidence/](docs/evidence/README.md) has a record of each task: what was built, how it was checked, and what the checks could not show.

## Installing it

You need KDE Plasma 6 in a Wayland session, a 64-bit Intel or AMD processor, and Flatpak. Download the `.flatpak` file and its `.sha256` file from the [releases](https://github.com/dlnkd/pointslate/releases), then, in the folder where they are:

    sha256sum -c PointSlate-*.flatpak.sha256
    flatpak install --user PointSlate-*.flatpak

If you don't have the GNOME 51 runtime yet, Flatpak fetches it from Flathub: about 600 MB, once. Then start PointSlate from the desktop's menu, or with `flatpak run com.dlnkd.PointSlate`.

**On Windows 11** there is a first beta, with an installer: see [PointSlate on Windows](docs/windows.md).

[docs/install.md](docs/install.md) has the details for Linux and how to remove it, and [docs/guide.md](docs/guide.md) shows the first minute and everything after it.

## What it does

- **It starts with two slates:** one for a browser, with new tab, next tab, reopen tab, find, address bar and play or pause, and one for listening. You can keep up to twelve, and the tray icon's menu has them all.
- **A slate is only your buttons.** Drag it by any place that isn't a button, also to [the edge of another window](docs/guide.md#if-you-want-it-to-stop-at-the-edges-of-windows), pull a corner to make it larger or smaller, click it with the middle mouse button to hide it, and click the tray icon to bring it back.
- **You make the buttons your own.** Each has a label, a shortcut or a media command, a width, a color or an image, and one of 244 icons, or none. A shortcut can be any of Ctrl, Alt, Shift and Meta with a key, and you can record it by pressing it.
- **You choose how a slate looks:** how many columns, how much space around the buttons, an image behind them, and how much shows through.
- **You can pass a slate on as a file.** Before one from a file is added, PointSlate shows every button and what it really does. Images aren't in the file.

### Try a one-row music slate

![Now playing preview with a double-width Play / pause button between Previous and Next](docs/site/now-playing.webp)

Save [Now playing](docs/site/now-playing.json) using GitHub’s **Download raw file** button, then choose **Edit slates → Import…**. The middle button is twice as wide as its neighbors. The player name follows your selection in PointSlate.

*Rendered preview with Elisa as the example player. The desktop wallpaper by Paweł Czerwiński shows through the slate and stays separate from the file.*

### Edit a shortcut

Right-click **Reopen tab** to change its shortcut, color or icon. Choose **Record shortcut**, press the new combination and select **Save slate**.

![The editing window: the list of slates, a draft of the marked one, and the selected button's label, shortcut, color and icon](docs/site/editor.png)

## What it asks for

To press shortcuts for you, PointSlate needs the keyboard. It asks the desktop for it, through the RemoteDesktop portal, and the desktop asks you, at every start unless you choose otherwise. Plasma's question is called "Remote Control Requested" and speaks of moving the pointer and typing keystrokes: it says that whatever a program asks for. PointSlate asks for the keyboard only.

- The first press on a button opens a window that explains this, and does nothing else. Until you say yes, no button does anything, the media buttons too.
- It presses only what one of your buttons says, and only when you press that button. Nothing is pressed while the screen is locked or the editing window is open. There is one exception: with more than one keyboard layout, it may press Shift up to three times in its own window when the permission arrives, to find out what your desktop reports.
- The permission ends when you quit PointSlate, and you can end it in your desktop's tray at any time.
- If you tick "Don't ask again at the next start", the next start gets the permission without a question. "Forget permission" in the editing window undoes that.
- As a Flatpak it has no network and none of your files. [docs/install.md](docs/install.md) lists what the package may do.

## Building it

You need Rust 1.100.0, which `rust-toolchain.toml` pins, and the development files of GTK 4.18 or newer and of GTK 4 Layer Shell.

    ./check.sh                          # formatting, lints, tests, a release build, and the project's other checks
    ./check.sh --fresh                  # the same for a clean checkout of the last commit, in a container
    tools/in-container.sh ./check.sh    # on a computer without Rust or a new enough GTK, with Podman or Docker

After that the program is `target/release/pointslate`. It needs a Plasma 6 Wayland session to show a slate.

    tools/build-flatpak.sh              # the Flatpak, with Podman, as an ordinary user

That builds the last commit in a new container, without the network for the program itself, from what `packaging/` names. The result is `PointSlate-<version>-<commit>.flatpak` in `target/flatpak-release/`. [docs/install.md](docs/install.md) says how to install and remove it, and [docs/update.md](docs/update.md) how a newer build takes the place of an older one.

## What is where

| | |
|---|---|
| `crates/pointslate-core` | Slates, buttons and their rules, the file format, and where the slate goes. The code calls a slate a panel, from before it had this name. It has no display or desktop code, so it is tested without one. |
| `crates/pointslate-app` | The program: the slate, the editing window, the tray icon, the keyboard through the portal, and media players |
| `crates/pointslate-windows` | What the version for Windows asks of Windows. It is a first beta: see [docs/windows.md](docs/windows.md). |
| `packaging/` | The Flatpak: its manifest, the entry for the desktop's menu, the icon, and the list of crates with their checksums |
| `tools/` | What builds and checks it. `tools/vm/` has the checks that drive a test VM, and `tools/receiver` is a window that reports the keys it gets, and `tools/windows/` builds the version for Windows. |
| `docs/` | Installing, using and updating it, reporting a problem, the support matrix, the third-party notices, the file format in `format/`, the record of each task in `evidence/`, and the pictures for the project page in `site/` |

## License

PointSlate is free software under the [MIT license](LICENSE). It is built from other people's free software: [docs/third-party.md](docs/third-party.md) lists it, and the package carries the license texts.

One part of the program is made from a protocol file of KDE's under the LGPL-2.1-or-later. For that part, the source of a build belongs at the same place as the build. A build says which commit of this repository it was made from: in its file's name, and when asked with `pointslate --version`.
