# Using PointSlate

PointSlate puts a small slate of buttons above your windows. A button sends a keyboard shortcut, such as Reopen tab, to the window you are working in. Other buttons ask your media player to play, pause or change the track. You can change the buttons and how they look, keep several slates, and pass a slate on as a file.

[Installing PointSlate](install.md) says what it needs, how to install it, and how to remove it.

## The first minute

1. **The slate** is at the bottom right of your screen: six buttons for a browser, and nothing else. Its icon is in your desktop's tray, perhaps behind the tray's arrow.
2. **Press New tab.** Nothing is sent yet. A window explains the permission that PointSlate needs. Press **Enable shortcuts** there, and your desktop asks you for it. Plasma's question is called "Remote Control Requested" and speaks of moving the pointer and typing keystrokes: it says that whatever a program asks for. PointSlate only asks for the keyboard. It can't see your screen or which keys you type, and the permission ends when you quit, unless you tick **Don't ask again at the next start**. If you say no, in either window, nothing is sent, and the next press on a button asks again.

   While these two windows are open, the slate goes behind your other windows, so that it can't lie over them. It comes back when they are closed.
3. **Click the window you want to control,** for example Firefox.
4. **Close a tab in Firefox, and press Reopen tab on the slate.** PointSlate sends Ctrl+Shift+T. What happens next is up to the browser.

A shortcut goes to the window that has the keyboard, usually the one you clicked last. So click the window you mean first.

When a button did what it says, the slate says nothing. When it couldn't, a short message next to the slate says why, and goes away by itself.

Nothing is sent while the screen is locked or the editing window is open. After you quit PointSlate and start it again, the first press asks for the permission again. That is right: it ended when you quit.

### If you don't want to be asked at every start

Tick **Don't ask again at the next start** in the window that explains the permission, before you press Enable shortcuts. Plasma's question then has a box of its own, for allowing it in future sessions. Leave that one ticked. The box in PointSlate's window is the one that counts: Plasma 6.6 remembers the permission even without its own. From the next start on, the slate works at once.

- **To be asked again,** open the editing window and press **Forget permission**. The permission you have now lasts until you quit.
- **Choosing End in Plasma's tray icon** ends the permission for now only. The next start has it again, unless you forget it.
- **Your desktop has the last word.** If it no longer knows the permission, it asks right when PointSlate starts. If you say no there, PointSlate forgets it too.
- **With more than one keyboard layout,** a button can say "Which layout?" after such a start. Press Shift once on your keyboard.

## Moving, resizing and hiding it

- **Move it:** drag it by any place that isn't a button, such as the edge or the gap between two buttons.
- **Put it next to a window:** drag it near the edge of another program's window, and it goes to that edge. On Plasma you have to allow that first: see below.
- **Make it larger or smaller:** pull a corner. Everything on it grows and shrinks together.
- **Hide it:** click the slate with the middle mouse button, also on one of its buttons, or click PointSlate's icon in the tray. A click on the icon brings it back.
- **The tray icon's menu** (right click) has all of your slates, **Edit slates**, **About PointSlate**, which says the version you have, and **Quit**.
- **Lost it?** Start PointSlate again, or click its icon: that shows the slate. **Reset size and position**, in the editing window, puts it back at the bottom right.

### If you want it to stop at the edges of windows

On Plasma, only KWin knows where windows are, and a Flatpak can't ask KWin unless you allow it. This does, from the next start of PointSlate on:

    flatpak override --user --talk-name=org.kde.KWin com.dlnkd.PointSlate

- **What PointSlate does with it:** each time you begin to drag the slate, it gives KWin a small script that answers with the places and sizes of the windows that you can see, and takes it out again. It gets no window's name and nothing of what is in one.
- **What the permission allows is more than that.** A program that may talk to KWin can move and close windows, and read their titles. That is why PointSlate doesn't come with it.
- **To take it back:** the same line with `--no-talk-name` in place of `--talk-name`.

On Windows it works without any of this.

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

- **Touch** is untested on real hardware. If you try it, please [say how it went](report.md).
- **Two screens** were tried on one PC. Unplug the slate's screen and the slate moves to the other one, and goes back when the screen does.
- **A shortcut whose letter isn't on your keyboard layout,** as on a Russian layout, isn't sent. Its button says so. On Plasma 6.6, with several layouts, a shortcut is only sent if its letter is on the same key in all of them, and its button says so too.
- **Slates can't be put in another order,** and a deleted slate can't be brought back.
- **Older builds can't read** a slate that uses what is new in this one.
- **Only one media player was tried,** Elisa. After a player was closed and opened again, you have to choose it again.
- **The slate goes behind your other windows** while the permission is asked for and while a file is chosen. With a browser window that fills the screen, the slate is out of sight then. It comes back when those windows are closed.
- **The slate can lie over PointSlate's own windows.** Drag it out of the way.
- **The slate can't be used with the keyboard,** and a screen reader says nothing for it. PointSlate's windows can be used with the keyboard, and a screen reader reads them.
- **The editing window scrolls** on a screen that isn't high enough for it.
- **The slate's text doesn't follow your desktop's text size.** Pull a corner of the slate to make it larger.
- **It doesn't update itself.** See [Updating PointSlate, and going back](update.md).
- **Waking from sleep** is untested.

## What it keeps and what it can reach

PointSlate saves your slates and a copy of them from before the last save, the slate's place and size, the editing window's size, the colors that you saved, and copies of the images that you chose. It has no account, and it can't use the network. Of other programs it can only talk to media players, and to KWin if you allowed that. It can only open or write a file that you chose in your desktop's own window.

It can't see which keys you type. Your desktop does tell it whether Shift, Ctrl, Alt or Meta is held down, so that it sends nothing then, and which keyboard layout is on.

PointSlate is free software under the MIT license. It is built from other people's free software: [this page](third-party.md) lists it, and the license texts are in the package, in `~/.local/share/flatpak/app/com.dlnkd.PointSlate/current/active/files/share/licenses/`.

It prints a line for what it does, such as which shortcut a tap sent. Your system keeps those lines in its journal on your computer, as it does for other programs. They don't have what you type, and nothing sends them anywhere. [the page about problems](report.md) says what is in them.

Something went wrong? See [the page about problems](report.md).
