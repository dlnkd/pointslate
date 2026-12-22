# PointSlate · Quick start for testers

This page goes with the test build `PointSlate-f168e9d.flatpak` (P12). Later versions differ: Edit changes the buttons there and saves them, and where the panel goes is behind its Placement button. The page has to be rewritten for the test build of P16.

PointSlate is a small panel of buttons that floats above your windows. A button sends a keyboard shortcut, such as Reopen tab, to the window you are working in. This is a test build: it has one panel, for a web browser, and its buttons can't be changed yet.

## What you need

- KDE Plasma 6 in a Wayland session. This build was tested on Fedora KDE 45 (Plasma 6.8), and an earlier one also on Kubuntu 26.04 (Plasma 6.6).
- Flatpak. Fedora has it. On Kubuntu, install it first and log in again.
- A mouse. Touchscreens haven't been tested on real hardware.

Other desktops aren't supported. Where the panel can't float above other windows, PointSlate opens in an ordinary window that only shows what its buttons would do.

## Install and start

    flatpak install --user PointSlate.flatpak

This also fetches the GNOME runtime from Flathub, about 1.1 GB, if you don't have it. Start PointSlate from the app menu, or with `flatpak run com.dlnkd.PointSlate`.

## The first minute

1. The panel starts as a **preview**. Press its buttons: each one says which shortcut it would send and what Firefox does with it. Nothing is sent.
2. Press **Preview · Enable**. A window explains the permission, and then your desktop asks for it. PointSlate only asks for the keyboard. It can't see your screen or what you type, and the permission ends when you quit. If you say no, the preview goes on, and you can ask again later.
3. Click the window you want to control, for example Firefox. Then press **Paused · Arm** on the panel. It now says **Ready**.
4. Close a tab in Firefox, and press **Reopen tab** on the panel. The panel says that it sent Ctrl+Shift+T. What happens next is up to the browser.

Press **Ready** to pause the panel. It also pauses by itself when the screen is locked, when a screen is plugged in or changes, and while its Edit window is open.

## Finding, moving and closing it

- **Hide it:** the button with the six dots leaves only a small handle. Press the handle to get the panel back.
- **Lost it?** Start PointSlate again. That brings back a hidden panel. If the panel is there but in the way or covered, it opens the Edit window.
- **Move it:** Edit has the four corners, three sizes and, with more than one screen, a list of screens. "Reset placement" puts it back at the bottom right.
- **Quit:** Edit, then "Quit PointSlate".

## What doesn't work yet

- Play / pause is shown but does nothing.
- The buttons can't be edited, and there is only the Browser panel.
- On a keyboard layout that doesn't have a shortcut's letter, such as Russian, that button says so and sends nothing.

## Remove it

    flatpak uninstall --user --delete-data com.dlnkd.PointSlate

PointSlate itself saves one small file, with the panel's place and size. It has no account, and it can't use the network.
