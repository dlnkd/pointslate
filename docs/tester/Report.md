# PointSlate · If something goes wrong

For the test build `PointSlate-test-0.1.0-9c469e3.flatpak`.

## Stop it first

Any of these stops PointSlate from sending anything:

- Right click PointSlate's icon in the tray, perhaps behind the tray's arrow, then **Quit**.
- Click that icon: it hides the slate, and nothing is sent while you press nothing.
- End the permission: Plasma shows an icon of its own in the tray while a program has remote control. Open its menu and choose **End**.
- In a terminal: `flatpak kill com.dlnkd.PointSlate`.

## Tell me at once if

- a button sent something that you didn't press it for,
- something was sent before you gave the permission, while the screen was locked, or while the editing window was open,
- the slate was gone and starting PointSlate again didn't bring it back,
- a slate or a change that you saved was gone after a new start.

These matter more than every task. A few words are enough to begin with.

## For everything else

Copy this, fill in what you know, and send it to me the way we are in touch. Leave out what you don't know. Please don't send screenshots or recordings of your desktop.

    Build: PointSlate-test-0.1.0-9c469e3.flatpak
    What the installed build says (flatpak run com.dlnkd.PointSlate --version):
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

Read them before you send them: they are short, and they are yours to send or not.

- **What is in them:** which build it is, your desktop's text size and whether its animations are on, and then what PointSlate did, step by step. Which shortcut a tap sent or why it didn't, whether your desktop gave the permission, where the slate is and on which screen (these lines call it a panel) (the screen's connector, such as DP-1, and its size), the name of your keyboard layout, the name of a media player that a button asked and how many players were open, when the screen was locked or the computer slept, and what was saved, imported or exported: for a save each button's place, color, icon and shortcut, and otherwise how many buttons. There can also be warnings from the libraries that PointSlate is built on.
- **What is not in them:** what you typed, the titles of your windows, what was playing, the names of your files and slates, and the labels that you gave your buttons.

PointSlate writes no log file of its own, and nothing sends these lines anywhere. When you start it from the app menu, your system keeps them in its own journal on your computer, as it does for other programs.
