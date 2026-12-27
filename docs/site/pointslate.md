# The project page · Draft

Draft copy for PointSlate's page on dlnkd.com, at the stage "test build" of the [website brief](../kit/delivery/Website-Brief.md). **Nothing here is published,** and no domain, hosting or link has been changed. What is in square brackets is for dlnkd to decide. Below the line is the page itself.

What the page has to keep, from the brief: the status next to the name; the permission explained before anybody installs; help and reporting without a payment flow; no sign-in, no email address and no waiting to get the file; and no promise that the tested record doesn't back.

---

# PointSlate

**Test build · for KDE Plasma 6 on Wayland**

Your shortcuts, one tap away. PointSlate puts a small slate of buttons above your windows. A button presses a keyboard shortcut in the window you are working in, such as "reopen the closed tab", or asks your media player to play, pause or change the track. You use it with the mouse, from the couch or at the desk, without reaching for the keyboard.

![A slate of six buttons in the corner of the screen, over a browser](panel.png)

## What it does

- **It starts with two slates:** one for a browser, with new tab, next tab, reopen tab, find, address bar and play or pause, and one for listening. You can keep up to twelve, and the tray icon's menu has them all.
- **A slate is only your buttons.** Drag it by any place that isn't a button, pull a corner to make it larger or smaller, and click the tray icon to hide it or bring it back.
- **You make the buttons your own.** Each has a label, a shortcut or a media command, a width, a color or an image, and one of 244 icons, or none. A shortcut can be any of Ctrl, Alt, Shift and Meta with a key, and you can record it by pressing it.
- **You choose how a slate looks:** how many columns, how much space around the buttons, an image behind them, and how much shows through.
- **You can pass a slate on as a file.** Before one from a file is added, PointSlate shows every button and what it really does. Images aren't in the file.
- **It stays out of the way.** The slate never takes the keyboard from the window you work in.

![The editing window: the list of slates, a draft of the marked one, and the selected button's label, shortcut, color and icon](editor.png)

## What it asks for

To press shortcuts for you, PointSlate needs the keyboard, and your desktop asks you before it gets it, at every start. Plasma's question is called "Remote Control Requested" and speaks of moving the pointer and typing keystrokes: it says that whatever a program asks for. PointSlate asks for the keyboard only.

- The first press on a button opens a window that explains this, and does nothing else. Until you say yes, no button does anything, the media buttons too.
- It presses only what one of your buttons says, and only when you press that button. Nothing is pressed while the screen is locked or the editing window is open. There is one exception: with more than one keyboard layout, it may press Shift up to three times in its own window when the permission arrives, to find out what your desktop reports.
- The permission ends when you quit PointSlate, and you can end it in your desktop's tray at any time.
- It can't see your screen or which keys you type, it can't use the network, and it has no account.

## What you need

- A 64-bit Intel or AMD computer with **KDE Plasma 6 in a Wayland session**. This design was checked on Kubuntu 26.04 with Plasma 6.6, and its author uses it with Plasma 6.8.
- **Flatpak.** PointSlate is one file of about 1.5 MB. The runtime that it runs on comes from Flathub, once: about 600 MB to download.
- **A mouse.** Touchscreens are not tested on real hardware yet.

Other desktops aren't supported.

## Where it stands

PointSlate is a test build: unfinished, and tried by its checks in virtual machines and by its author on one PC. Nobody else has used it yet.

- Touchscreens, and waking from sleep, are untested on real hardware.
- A shortcut whose letter isn't on your keyboard layout isn't sent, and its button says so.
- Slates can't be put in another order.
- A slate itself can't be used with the keyboard, and a screen reader says nothing for it. Its windows can, and are read.
- It doesn't update itself: a newer build is a newer file.

## Get the test build

[How somebody gets the file is yours to decide. There is no public download yet. Until five people have tried it and a candidate is frozen, the build goes to testers one by one, with the consent note and the quick start next to it.]

The file comes with its SHA-256, a quick start, and the steps to remove everything again.

## Free

Every feature is free, for everybody: all buttons, all slates, import and export, and every fix. There is nothing to unlock, no account and no reminder in the app.

[A link to leave a one-time tip, if and when there is one, belongs on the site's own support section and not here in the way of the download. See the brief.]

## Help, and telling me what went wrong

[How to reach you: yours to decide.]

If a button ever presses something that you didn't press it for, quit PointSlate and tell me. That matters more than anything else.

## What it is built from

PointSlate is free software under the MIT license. It is written in Rust, with GTK 4, and built from other people's free software, which is listed in [its third-party page](../third-party.md), with the license texts in the package. [Its source is on dlnkd's GitHub. The address goes here once the repository is there.]

---

## Before this page goes anywhere

- [ ] The five-user test (P16) has been done, and the page's "Where it stands" says what it found.
- [ ] A real touchscreen has been tried (P25), or the page still says that it hasn't.
- [x] The license is decided and named: MIT, on 2026-12-24.
- [ ] The source of the build that the page offers is at the same place as the file.
- [ ] The way to get the build and the way to reach you are filled in, and both work without signing in.
- [ ] Every sentence above still matches the newest record in `docs/evidence/`.
- [ ] The pictures are of the build that the page offers.
