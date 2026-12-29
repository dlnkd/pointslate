# PointSlate · If something goes wrong

PointSlate is a beta, and reports help. They go to the [issues on GitHub](https://github.com/dlnkd/pointslate/issues), where everybody can read them.

## Stop it first

Any of these stops PointSlate from sending anything:

- Right click PointSlate's icon in the tray, perhaps behind the tray's arrow, then **Quit**.
- Click that icon: it hides the slate, and nothing is sent while you press nothing.
- End the permission: Plasma shows an icon of its own in the tray while a program has remote control. Open its menu and choose **End**. If you had ticked "Don't ask again at the next start", also press **Forget permission** in the editing window.
- In a terminal: `flatpak kill com.dlnkd.PointSlate`. On Windows, end PointSlate in Task Manager.

## Tell me first of all if

- a button sent something that you didn't press it for,
- something was sent before you gave the permission, while the screen was locked, or while the editing window was open,
- the slate was gone and starting PointSlate again didn't bring it back,
- a slate or a change that you saved was gone after a new start.

These matter more than anything else. A few words are enough to begin with.

## For everything else

**On Windows,** say so, and leave out the lines about Plasma and Wayland. The version is in **About** in the menu of the tray icon.

Copy this into a new issue and fill in what you know. Leave out what you don't. If you add a picture, make sure that nothing private is in it: the issue is public.

    Which build (flatpak run com.dlnkd.PointSlate --version):
    Desktop and version (plasmashell --version):
    Wayland session? (echo $XDG_SESSION_TYPE says wayland or x11):
    Mouse or touch:
    Keyboard layout (for example US, German):
    One screen or several:

    What I did, step by step:

    What I expected:

    What happened instead, and what the slate said:

    Does it happen again when I do the same?

## If you want to help more: what PointSlate printed

This is optional. Quit PointSlate, then start it in a terminal, do the same again, and copy the lines that it prints:

    flatpak run com.dlnkd.PointSlate 2>&1 | tee pointslate-log.txt

Read them before you post them: they are short, and they are yours to post or not.

- **What is in them:** which build it is, your desktop's text size and whether its animations are on, and then what PointSlate did, step by step. Which shortcut a tap sent or why it didn't, whether your desktop gave the permission, where the slate is and on which screen (the screen's connector, such as DP-1, and its size; these lines call the slate a panel), the name of your keyboard layout, the name of a media player that a button asked and how many players were open, how many windows KWin told of when you dragged the slate, when the screen was locked or the computer slept, and what was saved, imported or exported: for a save each button's place, color, icon and shortcut, and otherwise how many buttons. There can also be warnings from the libraries that PointSlate is built on.
- **What is not in them:** what you typed, the titles of your windows, what was playing, the names of your files and slates, and the labels that you gave your buttons.

On Windows, the same lines are in `%LOCALAPPDATA%\pointslate\log.txt`, from the last start on. On Linux, PointSlate writes no log file of its own. Nothing sends these lines anywhere. When you start it from the app menu, your system keeps them in its own journal on your computer, as it does for other programs.
