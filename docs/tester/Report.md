# PointSlate · If something goes wrong

For the test build `PointSlate-test-0.1.0-e679289.flatpak`.

## Stop it first

Any of these stops PointSlate from sending anything:

- Press **Ready** on the panel. It then says Paused.
- Press the grip with the six dots, then **Quit PointSlate**.
- End the permission in your desktop's tray: Plasma shows an icon of its own there while a program has remote control, perhaps behind the tray's arrow. Open its menu and choose **End**.
- PointSlate's own icon can be in the tray too. Its menu there has **Quit PointSlate (test build)**, which ends PointSlate at once.
- In a terminal: `flatpak kill com.dlnkd.PointSlate`.

## Tell me at once if

- a button sent something that you didn't press it for,
- something was sent while the panel said Preview, Paused or Locked, or while one of PointSlate's own windows was open,
- the panel was gone and starting PointSlate again didn't bring it back,
- a panel or a change that you saved was gone after a new start.

These matter more than every task. A few words are enough to begin with.

## For everything else

Copy this, fill in what you know, and send it to me the way we are in touch. Leave out what you don't know. Please don't send screenshots or recordings of your desktop.

    Build: PointSlate-test-0.1.0-e679289.flatpak
    What the installed build says (flatpak run com.dlnkd.PointSlate --version):
    Desktop and version (plasmashell --version):
    Wayland session? (echo $XDG_SESSION_TYPE says wayland or x11):
    Mouse or touch:
    Keyboard layout (for example US, German):
    One screen or several:

    What I did, step by step:

    What I expected:

    What happened instead, and what the panel said:

    Does it happen again when I do the same?

## If you want to help more: what PointSlate printed

This is optional. Quit PointSlate, then start it in a terminal, do the same again, and copy the lines that it prints:

    flatpak run com.dlnkd.PointSlate 2>&1 | tee pointslate-log.txt

Read them before you send them: they are short, and they are yours to send or not.

- **What is in them:** which build it is, your desktop's text size and whether its animations are on, and then what PointSlate did, step by step. Which shortcut a tap sent or why it didn't, whether your desktop gave the permission, where the panel is and on which screen (the screen's connector, such as DP-1, and its size), the name of your keyboard layout, the name of a media player that a button asked and how many players were open, when the screen was locked or the computer slept, and what was saved, imported or exported: for a save each button's place, color, icon and shortcut, and otherwise how many buttons. There can also be warnings from the libraries that PointSlate is built on.
- **What is not in them:** what you typed, the titles of your windows, what was playing, the names of your files and panels, and the labels that you gave your buttons.

PointSlate writes no log file of its own, and nothing sends these lines anywhere. When you start it from the app menu, your system keeps them in its own journal on your computer, as it does for other programs.
