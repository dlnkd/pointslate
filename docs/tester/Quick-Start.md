# PointSlate · Quick start for testers

This page goes with the test build `PointSlate-test-0.1.0-d8ead2a.flatpak`. It is a test build: unfinished, and only for the people it was given to. Please read [Consent.md](Consent.md) before you install it.

PointSlate puts a small slate of buttons above your windows. A button sends a keyboard shortcut, such as Reopen tab, to the window you are working in. Other buttons ask your media player to play, pause or change the track. You can change the buttons and how they look, keep several slates, and pass a slate on as a file.

## What you need

- **A 64-bit Intel or AMD processor** (x86-64). There is no build for ARM.
- **KDE Plasma 6 in a Wayland session.** `echo $XDG_SESSION_TYPE` in a terminal has to say `wayland`. This build was checked on Kubuntu 26.04 with Plasma 6.6, and its author uses it with Plasma 6.8. Earlier builds were also tested on Fedora KDE 45.
- **Flatpak.** Fedora has it. On Kubuntu, install it first with `sudo apt install flatpak`, then log out and in again, so that the app menu learns of what Flatpak installs.
- **A mouse.** Touchscreens haven't been tested on real hardware yet.
- **The internet, to install,** and room for the runtime if you don't have it: the GNOME 51 runtime that the build runs on is about 600 MB to download, once, and about 1.7 GB on the disk. PointSlate itself never uses a network.

Other desktops aren't supported and weren't tried. In a session without Wayland, PointSlate can't show anything: your desktop shows a notification that says so, "PointSlate can't start here."

## Check the file

Open a terminal in the folder where you saved the file that I sent you.

    sha256sum PointSlate-test-0.1.0-d8ead2a.flatpak

It has to print `c1fbe580c3d0806f7eb8552173f8d1023a04b7f14030dd3ee162206bee735947`. If it prints something else, don't install the file, and tell me.

## Install and start

    flatpak install --user PointSlate-test-0.1.0-d8ead2a.flatpak

Flatpak asks up to three things. Enter says yes to each:

1. `Configure this as new remote 'flathub' [Y/n]:` only comes if you don't have Flathub yet. PointSlate runs on the GNOME 51 runtime, which comes from there.
2. `Do you want to install it? [Y/n]:` is about that runtime, if you don't have it.
3. `Proceed with these changes to the user installation? [Y/n]:` comes after a list of what will be fetched. The sizes in that list are upper limits, and add up to more than is fetched: if you have none of it yet, that is about 600 MB, and about 1.7 GB on the disk. PointSlate itself is the file that you have, of 1.5 MB, and takes about 8 MB on the disk.

Before the list, Flatpak shows what PointSlate may do: `wayland`, which is showing windows, and `dbus access` to `org.mpris.MediaPlayer2.*`, which is talking to media players, and to `org.kde.StatusNotifierWatcher`, which is the icon in the tray. That is all of it.

Start PointSlate from the app menu, where it is called "PointSlate (test build)", or with `flatpak run com.dlnkd.PointSlate`. If Flatpak itself was new on your computer, the app menu should have PointSlate after you have logged in again. That wasn't tried on Kubuntu: the command starts it either way.

## The first minute

1. **The slate** is at the bottom right of your screen: six buttons for a browser, and nothing else. Its icon is in your desktop's tray, perhaps behind the tray's arrow.
2. **Press New tab.** Nothing is sent yet. A window explains the permission that PointSlate needs. Press **Enable shortcuts** there, and your desktop asks you for it. Plasma's question is called "Remote Control Requested" and speaks of moving the pointer and typing keystrokes: it says that whatever a program asks for. PointSlate only asks for the keyboard. It can't see your screen or which keys you type, and the permission ends when you quit. If you say no, in either window, nothing is sent, and the next press on a button asks again.

   While these two windows are open, the slate goes behind your other windows, so that it can't lie over them. It comes back when they are closed.
3. **Click the window you want to control,** for example Firefox.
4. **Close a tab in Firefox, and press Reopen tab on the slate.** PointSlate sends Ctrl+Shift+T. What happens next is up to the browser.

A shortcut goes to the window that has the keyboard, usually the one you clicked last. So click the window you mean first.

When a button did what it says, the slate says nothing. When it couldn't, a short message next to the slate says why, and goes away by itself.

Nothing is sent while the screen is locked or the editing window is open. After you quit PointSlate and start it again, the first press asks for the permission again. That is right: it ended when you quit.

## Moving, resizing and hiding it

- **Move it:** drag it by any place that isn't a button, such as the edge or the gap between two buttons.
- **Make it larger or smaller:** pull a corner. Everything on it grows and shrinks together.
- **Hide it:** click PointSlate's icon in the tray. Another click brings it back.
- **The tray icon's menu** (right click) has all of your slates, **Edit slates** and **Quit**.
- **Lost it?** Start PointSlate again, or click its icon: that shows the slate. **Reset size and position**, in the editing window, puts it back at the bottom right.

## Changing a slate

Right click a button, or choose **Edit slates** in the tray icon's menu. A window opens with your slates on the left, a draft of the marked one in the middle, and what you can change about the selected button on the right. While it is open, the slate's buttons send nothing.

- **Select a button** in the draft to change its label, width, action, colors, image and icon. **Click an empty place** to add a button there.
- **The shortcut:** "Action" has ready-made ones. For any other, choose Ctrl, Alt, Shift or Meta and a key, or press **Record shortcut** and then the keys. Your desktop keeps some shortcuts for itself, and those can't be recorded: choose their keys instead.
- **How it looks:** a color, one of your own with **Custom…**, or an image. **Save color** keeps a color for later. The text can be dark or light, the shortcut text can be hidden, and "No icon" is the first in the list of icons.
- **Move** a button by dragging it to another place. Or press Move and then the place it should go to. Where another button of the same width is already there, the two change places.
- **A button that drags the slate:** the action "Move" makes one.
- **The whole slate:** the number of columns, an image behind the buttons, how much shows through, and the space around the buttons.
- **Undo** takes back the last change to the draft. **Save slate** makes the draft your slate. **Close** drops it, after asking if you changed something. **Restore previous save** puts the slate from before your last save into the draft.

Everything in PointSlate's windows can also be done with the keyboard alone, and Escape closes a window. The slate itself never takes the keyboard, so that it stays with the window you work in: a slate is pressed with the pointer.

## Several slates

- **Mark a slate** in the editing window, or choose it in the tray icon's menu, to have it on the screen. A first start has two: Browser, and Listening with buttons for a media player.
- **Add new slate** makes a blank one. **Duplicate** copies the marked one. **Rename** and **Delete** work on the marked one.
- There can be up to 12 slates, and there is always at least one.
- **Export…** writes the marked slate to a file that you can keep or give to somebody. Its images aren't in the file. **Import…** adds a slate from such a file. It shows you what is in the file first: every button, and what it really does.

## Media buttons

A media button shows the name of the player it is for, such as "Elisa", under its own name. With no player open it says "No player" and has a dashed outline. With several open it says "Choose player", and a press lets you choose. When that player closes, you choose again. Media buttons wait for the permission too, although they don't press keys.

## Known issues

- **Touch** is untested on real hardware. Please say so if you try it.
- **Two screens** haven't been tried with this design.
- **A shortcut whose letter isn't on your keyboard layout,** as on a Russian layout, isn't sent. Its button says so. On Plasma 6.6, with several layouts, a shortcut is only sent if its letter is on the same key in all of them, and its button says so too.
- **Slates can't be put in another order,** and a deleted slate can't be brought back.
- **Older builds can't read** a slate that uses what is new in this one.
- **Only one media player was tried,** Elisa. After a player was closed and opened again, you have to choose it again.
- **The slate goes behind your other windows** while the permission is asked for and while a file is chosen. With a browser window that fills the screen, the slate is out of sight then. It comes back when those windows are closed.
- **The slate can lie over PointSlate's own windows.** Drag it out of the way.
- **The slate can't be used with the keyboard,** and a screen reader says nothing for it. PointSlate's windows can be used with the keyboard, and a screen reader reads them.
- **The editing window scrolls** on a screen that isn't high enough for it.
- **The slate's text doesn't follow your desktop's text size.** Pull a corner of the slate to make it larger.
- **It doesn't update itself.** See the next section.
- **Waking from sleep** was not tried with this build.

## A newer test build

A newer build is a newer file. Install it the same way, over this one, then quit PointSlate and start it again:

    flatpak install --user PointSlate-test-<newer>.flatpak

Your slates and the slate's place stay. This tells you which build is installed:

    flatpak run com.dlnkd.PointSlate --version

It answers `pointslate`, the version, and in brackets twelve characters that name the build. The first seven of those are at the end of the file's name.

## Remove it

    flatpak uninstall --user --delete-data com.dlnkd.PointSlate

Flatpak asks two things. `Proceed with these changes to the user installation? [Y/n]:` takes Enter for yes. `Delete data for com.dlnkd.PointSlate? [y/n]:` wants a `y`: after Enter alone it asks again.

That takes PointSlate and what it saved. The runtime stays, in case other programs use it: `flatpak uninstall --user --unused` removes it if none does. If Flathub was added for this and you don't want it, `flatpak remote-delete --user flathub` removes it once nothing from it is installed any more.

## What it keeps and what it can reach

PointSlate saves your slates and a copy of them from before the last save, the slate's place and size, the editing window's size, the colors that you saved, and copies of the images that you chose. It has no account, and it can't use the network. Of other programs it can only talk to media players. It can only open or write a file that you chose in your desktop's own window.

It can't see which keys you type. Your desktop does tell it whether Shift, Ctrl, Alt or Meta is held down, so that it sends nothing then, and which keyboard layout is on.

PointSlate is free software under the MIT license. It is built from other people's free software: [this page](../third-party.md) lists it, and the license texts are in the package, in `~/.local/share/flatpak/app/com.dlnkd.PointSlate/current/active/files/share/licenses/`.

It prints a line for what it does, such as which shortcut a tap sent. Your system keeps those lines in its journal on your computer, as it does for other programs. They don't have what you type, and nothing sends them anywhere. [Report.md](Report.md) says what is in them.

Something went wrong? See [Report.md](Report.md).
