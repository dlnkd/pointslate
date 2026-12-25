# PointSlate · Quick start for testers

This page goes with the test build `PointSlate-test-0.1.0-e679289.flatpak`. It is a test build: unfinished, and only for the people it was given to. Please read [Consent.md](Consent.md) before you install it.

PointSlate is a small panel of buttons that floats above your windows. A button sends a keyboard shortcut, such as Reopen tab, to the window you are working in. Other buttons ask your media player to play, pause or change the track. You can change the buttons, keep several panels, and pass a panel on as a file.

## What you need

- **A 64-bit Intel or AMD processor** (x86-64). There is no build for ARM.
- **KDE Plasma 6 in a Wayland session.** `echo $XDG_SESSION_TYPE` in a terminal has to say `wayland`. This build was tested on Fedora KDE 45 with Plasma 6.8. An earlier build was also tested on Kubuntu 26.04 with Plasma 6.6; this one was not.
- **Flatpak.** Fedora has it. On Kubuntu, install it first with `sudo apt install flatpak`, then log out and in again, so that the app menu learns of what Flatpak installs.
- **A mouse.** Touchscreens haven't been tested on real hardware yet.
- **The internet, to install,** and room for the runtime if you don't have it: the GNOME 51 runtime that the build runs on is about 600 MB to download, once, and about 1.7 GB on the disk. PointSlate itself never uses a network.

Other desktops aren't supported and weren't tried. In a session without Wayland, PointSlate can't show anything: your desktop shows a notification that says so, "PointSlate can't start here."

## Check the file

Open a terminal in the folder where you saved the file that I sent you.

    sha256sum PointSlate-test-0.1.0-e679289.flatpak

It has to print `38d29231a50e944e154743cba8761763937818c9a5026aa807f107b9a66b1ab4`. If it prints something else, don't install the file, and tell me.

## Install and start

    flatpak install --user PointSlate-test-0.1.0-e679289.flatpak

Flatpak asks up to three things. Enter says yes to each:

1. `Configure this as new remote 'flathub' [Y/n]:` only comes if you don't have Flathub yet. PointSlate runs on the GNOME 51 runtime, which comes from there.
2. `Do you want to install it? [Y/n]:` is about that runtime, if you don't have it.
3. `Proceed with these changes to the user installation? [Y/n]:` comes after a list of what will be fetched. The sizes in that list are upper limits, and add up to more than is fetched: if you have none of it yet, that is about 600 MB, and about 1.7 GB on the disk. PointSlate itself is the file that you have, of 1.4 MB, and takes about 7 MB on the disk.

Before the list, Flatpak shows what PointSlate may do: `wayland`, which is showing windows, and `dbus access` to `org.mpris.MediaPlayer2.*`, which is talking to media players. That is all of it.

Start PointSlate from the app menu, where it is called "PointSlate (test build)", or with `flatpak run com.dlnkd.PointSlate`. If Flatpak itself was new on your computer, the app menu should have PointSlate after you have logged in again. That wasn't tried on Kubuntu: the command starts it either way.

## The first minute

1. The panel starts as a **preview**. Press its buttons: each one says what it would do, such as which shortcut it would send and what Firefox does with it. Nothing is sent.
2. Press **Preview · Enable**. A window explains the permission. Press **Enable shortcuts** there, and your desktop asks you for it. Plasma's question is called "Remote Control Requested" and speaks of moving the pointer and typing keystrokes: it says that whatever a program asks for. PointSlate only asks for the keyboard. It can't see your screen or which keys you type, and the permission ends when you quit. If you say no, in either window, the preview goes on, and you can ask again later.

   While these two windows are open, the panel goes behind your other windows, so that it can't lie over them. It comes back when they are closed.
3. Click the window you want to control, for example Firefox. Then press **Paused · Arm** on the panel. It now says **Ready**.
4. Close a tab in Firefox, and press **Reopen tab** on the panel. The panel says that it sent Ctrl+Shift+T. What happens next is up to the browser.

A shortcut goes to the window that has the keyboard, usually the one you clicked last. So click the window you mean before you arm the panel.

Press **Ready** to pause the panel. It also pauses by itself when the screen is locked, when a screen is plugged in or changes, and while one of PointSlate's own windows is open. Afterwards, click your window and press **Arm** again.

After you quit PointSlate and start it again, the panel is a preview again. That is right: the permission ended when you quit, and your desktop asks at every start.

## Changing the buttons

**Edit** opens a window with a draft of the panel. While it is open, the panel itself is only its small grip, and nothing is sent.

- **Select a button** in the draft to change its label, what it does, its color and its icon. "Action" has ready-made shortcuts, and "Custom shortcut" lets you choose Ctrl, with or without Shift, and a letter or Tab.
- **Move** a button by dragging it to another place. Or press Move and then the place it should go to. Where another button of the same width is already there, the two change places. The Browser panel is full, so there every move is such a swap.
- **Wide** makes a button two places wide. **Remove** takes it away. Select an empty place and press **Add** for a new one.
- **Undo** takes back the last change to the draft.
- **Save panel** makes the draft your panel. **Cancel** drops it, after asking if you changed something. **Restore previous save** puts the panel from before your last save into the draft.

After saving, the panel is paused: click your window and arm it again.

Everything in PointSlate's windows can also be done with the keyboard alone, and Escape closes a window. The panel itself never takes the keyboard, so that it stays with the window you work in: the panel is pressed with the pointer.

## Several panels

The panel's name, such as **Browser**, is a button too. It opens the list of panels.

- **Mark a panel** to use it. A first start has two: Browser, and Listening with buttons for a media player.
- **Add Browser** and **Add Listening** make a new panel from those two. **Duplicate** copies the panel in use. **Rename** and **Delete** work on the panel in use.
- There can be up to 12 panels, and there is always at least one.
- **Export…** writes the panel in use to a file that you can keep or give to somebody. **Import…** adds a panel from such a file. It shows you what is in the file first: every button, and what it really does.

## Media buttons

A media button shows the name of the player it is for, such as "Elisa", under its own name. With no player open it says "No player". With several open it says "Choose player", and a tap lets you choose. When that player closes, you choose again. Media buttons only act while the panel is enabled and armed, like shortcuts.

## Finding, moving and closing it

The button with the six dots, the grip, opens the window for the panel itself.

- **Move it:** four corners, three sizes and, with more than one screen, a list of screens. "Reset placement" puts it back at the bottom right.
- **Hide it:** "Collapse" leaves only the grip. Press the grip to get the panel back.
- **Lost it?** Start PointSlate again. That brings back a hidden panel, or opens this window.
- **Its icon in the tray:** Plasma lists programs that run without an ordinary window in its system tray, and the panel isn't one. So PointSlate's icon can be there while it runs. A click on it does what starting PointSlate again does. Its menu there has a Quit of Plasma's own, which ends PointSlate at once, as `flatpak kill` does: a draft in the Edit window that wasn't saved is lost.
- **Edit panel…** and **Panels…** open the editor and the list of panels from here, which is the keyboard's way to them.
- **Quit:** "Quit PointSlate". While the Edit window is open, close that first.

## Known issues

- **Touch** is untested on real hardware. Please say so if you try it.
- **Only Plasma 6.8** was tested with this build, on Fedora KDE 45.
- **A shortcut whose letter isn't on your keyboard layout,** as on a Russian layout, isn't sent. Its button says so. On Plasma 6.6, with several layouts, a shortcut is only sent if its letter is on the same key in all of them, and its button says so too.
- **Panels can't be put in another order,** and a deleted panel can't be brought back.
- **Only one media player was tried,** Elisa. After a player was closed and opened again, you have to choose it again.
- **The panel goes behind your other windows** while the permission is asked for and while a file is chosen, and on a small screen also while one of PointSlate's own windows is open. With a browser window that fills the screen, the panel is out of sight then. It comes back when those windows are closed.
- **The panel can't be used with the keyboard,** and a screen reader says nothing for it. PointSlate's windows can be used with the keyboard, and a screen reader reads them.
- **PointSlate's windows can't be made larger or smaller.** Where the screen is too small for one, the part above its buttons scrolls.
- **The panel's text doesn't follow your desktop's text size.** The panel has three sizes of its own, and Large is the answer to larger text.
- **It doesn't update itself.** See the next section.
- **Waking from sleep** was not tried with this build.

## A newer test build

A newer build is a newer file. Install it the same way, over this one, then quit PointSlate and start it again:

    flatpak install --user PointSlate-test-<newer>.flatpak

Your panels and the panel's place stay. This tells you which build is installed:

    flatpak run com.dlnkd.PointSlate --version

It answers `pointslate`, the version, and in brackets twelve characters that name the build. The first seven of those are at the end of the file's name.

## Remove it

    flatpak uninstall --user --delete-data com.dlnkd.PointSlate

Flatpak asks two things. `Proceed with these changes to the user installation? [Y/n]:` takes Enter for yes. `Delete data for com.dlnkd.PointSlate? [y/n]:` wants a `y`: after Enter alone it asks again.

That takes PointSlate and what it saved. The runtime stays, in case other programs use it: `flatpak uninstall --user --unused` removes it if none does. If Flathub was added for this and you don't want it, `flatpak remote-delete --user flathub` removes it once nothing from it is installed any more.

## What it keeps and what it can reach

PointSlate saves up to three small files: one with the panel's place and size, one with your panels, and a copy of that one from before the last save. It has no account, and it can't use the network. Of other programs it can only talk to media players. It can only open or write a file that you chose in your desktop's own window.

It can't see which keys you type. Your desktop does tell it whether Shift, Ctrl, Alt or Meta is held down, so that it sends nothing then, and which keyboard layout is on.

PointSlate is free software under the MIT license. It is built from other people's free software: [this page](../third-party.md) lists it, and the license texts are in the package, in `~/.local/share/flatpak/app/com.dlnkd.PointSlate/current/active/files/share/licenses/`.

It prints a line for what it does, such as which shortcut a tap sent. Your system keeps those lines in its journal on your computer, as it does for other programs. They don't have what you type, and nothing sends them anywhere. [Report.md](Report.md) says what is in them.

Something went wrong? See [Report.md](Report.md).
