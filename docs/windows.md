# PointSlate on Windows

**A first beta.** [Download it here](https://github.com/dlnkd/pointslate/releases/tag/v0.1.4-windows). It was tried in one virtual machine with Windows 11, and on no real PC.

It is the same program as on Linux: the same slates, editing window and file format, so that a slate exported on one can be imported on the other. The [guide](guide.md) is right for both, except for what is said here.

## What it needs

Windows 11 on a 64-bit Intel or AMD processor. Windows 10 is untested. It needs nothing else: GTK, which draws its windows, comes with it.

## Install, update, remove

Download `PointSlate-<version>-setup.exe` and its `.sha256` file from the [release for Windows](https://github.com/dlnkd/pointslate/releases/tag/v0.1.4-windows), and run the first. It installs for you only, in `%LOCALAPPDATA%\Programs\PointSlate`, and needs no administrator. It takes 47 MB. If you tick "Start it when I sign in", it does.

- The installer isn't signed, so Windows can say that it protected your PC: "More info" and "Run anyway" go on. Compare the file with its `.sha256` file first, with `certutil -hashfile <file> SHA256`.
- The first start of a new version can take 20 seconds, while Windows checks its files.
- To update, run the newer installer. It ends the PointSlate that is running, and keeps your slates.
- To remove it, use Settings, Apps, Installed apps. It asks whether your slates should go too.

Your slates and settings are in `%LOCALAPPDATA%\pointslate`, and so is `log.txt`: what PointSlate did since it was last started. It has the shortcuts that were sent and the names of media players, and nothing that you typed.

## What is different

- **No permission is asked for.** Windows lets every program press keys. PointSlate still presses only what one of your buttons says, and only when you press it.
- **Meta is called Win.** In files, it stays `Meta`.
- **A program that runs as administrator** gets no keys: Windows doesn't allow it. PointSlate says so and sends nothing. Task Manager is one.
- **Win+L and Ctrl+Alt+Delete** can't be on a button that works: Windows only takes them from a real keyboard.
- **Media buttons** work with the programs that Windows shows in its own media controls. A player that starts something else, or that was closed and opened again, is still the one that the buttons are for.
- **The icon in the tray** may be behind the arrow at first. Drag it next to the clock to keep it in sight.
- **Record shortcut** also takes what Windows would act on itself, such as Win+E and Alt+Tab. Only while it waits for a shortcut does PointSlate see the keys that you press, and it keeps none but the shortcut.

## Known issues

- **A screen reader says nothing** about PointSlate's windows: GTK as it is built here has no support for it. On Linux it has.
- **WebP images** can't be chosen. PNG, JPEG, GIF, BMP and TIFF can.
- **Going to the edge of another window** when the slate is dragged there was tried on one screen at 100%. Other scales are untested.
- **Several screens, sleep, and a real touchscreen** are untested. Touch was tried with simulated touches.
- **A game that takes the whole screen for itself** may cover the slate. That is untested.

## Building it

On Linux, with Podman or Docker:

    tools/windows/build.sh        # target/windows/dist: the program's folder, and the installer
    tools/windows/tests.sh        # target/windows/tests-<time>.iso: the unit tests, to run in a virtual machine

The first run makes a container image with Fedora's compiler and libraries for Windows. The code that only Windows needs is in `crates/pointslate-windows`, which alone may use unsafe code, and in `crates/pointslate-app/src/windows`. [What it is built from](third-party-windows.md) is another list than on Linux.
