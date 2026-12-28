"""The P13 checks, with T11: one button is changed in a draft. The draft can't act, and only becomes the panel when it is saved (see drive.py).
Usage: p13.py [isolation|cancel|save|controls]...
"""
import sys

from p11 import *

def chord(*names): return [f"down {n}" for n in names] + [f"up {n}" for n in reversed(names)]
CTRL_L, CTRL_D, CTRL_SHIFT_T = chord("Control_L", "l"), chord("Control_L", "d"), chord("Control_L", "Shift_L", "T")
LABELS = ["New tab, Ctrl+T", "Next tab, Ctrl+Tab", "Reopen tab, Ctrl+Shift+T", "Find, Ctrl+F", "Address, Ctrl+L", "Play / pause, Media"]
PRESETS = ["Custom shortcut", "New tab", "Close tab", "Reopen tab", "Next tab", "Previous tab", "Find", "Address", "Reload", "New window", "Bookmark", "Undo", "Redo", "Cut", "Copy", "Paste", "Select all", "Save", "Play / pause", "Next track", "Previous track"]
COLORS = {"Mint": "9ceacd", "Sky": "b3d9fe", "Lilac": "cdc3ff", "Amber": "ffd28d", "Rose": "ffbebc", "Dark blue": "32445c"}
ICONS = ["Plus", "Arrow", "Turn back", "Magnifier", "Globe", "Star", "Keyboard", "Play and pause"]
count = 0

def keys():
    """Every key event that reached the receiver since the last call."""
    global count
    lines = sh("grep -a '^down\\|^up' ps/receiver.log").splitlines(); new = lines[count:]; count = len(lines); return new
def begin(access=True):
    """Starts the receiver and the panel."""
    global count
    one_screen(); layouts("us"); fresh(); count = 0; s = where()
    if access: request("allow"); click(400, 200); time.sleep(.3); keys()
    return s
def usable(name):
    """Whether a button can be pressed. Not the choices of that name, such as the Undo icon."""
    return [can for role, can, n in tree() if n == name and role == "button"]
def edit(s=None): menu()
def close(): key("alt", "c"); time.sleep(.8)
def store():
    """Saves the draft. The window stays open."""
    key("alt", "s"); time.sleep(.9)
def select(n): act(f"Button {n}, {LABELS[n - 1]}")
def preset(name):
    """Chooses from the list of actions, by keyboard."""
    key("alt", "a"); time.sleep(.3); key("spc"); time.sleep(.6); key("home"); time.sleep(.1)
    for _ in range(PRESETS.index(name)): key("down"); time.sleep(.05)
    key("ret"); time.sleep(.5)
def letter(place):
    """Chooses a key for the shortcut from its list, by keyboard: A is 0, and Tab is 26."""
    key("alt", "t"); time.sleep(.3); key("spc"); time.sleep(.6); key("home"); time.sleep(.1)
    for _ in range(place): key("down"); time.sleep(.05)
    key("ret"); time.sleep(.5)
def label(words):
    key("alt", "l"); time.sleep(.2); key("ctrl", "a"); text(words); time.sleep(.4)
def color_of(s, tile):
    """The color inside a tile of the panel in use, near its top left."""
    return "%02x%02x%02x" % Image.open(shot(f"{OUT}/p13.png")).convert("RGB").getpixel((s["box"][0] + 28 + 136 * (NAMES.index(tile) % 3), s[tile][1] - 36))
def change_reopen():
    """Button 3 becomes "again", a rose star that sends Ctrl+D."""
    select(3); preset("Bookmark"); label("again"); act("Rose"); act("Star"); time.sleep(.3)

def isolation():
    """T11: no live output while editing, from the panel in use or from the draft."""
    s = begin(); click(*s["reopen"]); time.sleep(.4); ok("before: Reopen tab sends Ctrl+Shift+T", keys(), CTRL_SHIFT_T)
    edit(); all_ = names(); shot(f"{OUT}/p13-1-editor.png"); ok("the window has a draft of the panel", ("Draft" in all_, [f"Button {n + 1}, {l}" in all_ for n, l in enumerate(LABELS)], usable("Save slate")), (True, [True] * 6, [False]))
    click(*s["reopen"]); click(*s["tile"]); time.sleep(.4); ok("a tap on the panel in use sends nothing", (keys(), taps()), ([], 1))
    for n in range(1, 7): select(n); time.sleep(.1)
    ok("pressing every button of the draft sends nothing", keys(), []); select(3)
    for name in list(COLORS) + ICONS: act(name)
    for name in PRESETS[1:]: preset(name)
    # The last of these was a media action. "Custom shortcut" makes it a shortcut again: Ctrl+S, from Save.
    preset("Custom shortcut"); key("alt", "h"); time.sleep(.3); letter(11); label("typed here"); shot(f"{OUT}/p13-2-changed.png")
    ok("nor does any control of the window, or typing in it", (keys(), "Sends Ctrl+Shift+L to the window with the keyboard." in names(), "Button 3, typed here, Ctrl+Shift+L" in names()), ([], True, True))
    close(); act("Discard"); time.sleep(.8); click(400, 200); time.sleep(.3); ok("after Close and Discard the panel is as it was", ("Save slate" in names(), "Reopen tab, Ctrl+Shift+T" in names(), where()["box"], color_of(s, "reopen")), (False, True, s["box"], COLORS["Lilac"]))
    keys(); click(*s["reopen"]); time.sleep(.4); ok("and sends the old Ctrl+Shift+T", keys(), CTRL_SHIFT_T)

def cancel():
    """T11: Close preserves the original."""
    s = begin(access=False); edit(); change_reopen(); all_ = names(); shot(f"{OUT}/p13-3-draft.png")
    ok("the draft shows the change, and what the button really sends", ("Button 3, again, Ctrl+D" in all_, "Sends Ctrl+D to the window with the keyboard." in all_, usable("Save slate")), (True, True, [True]))
    close(); shot(f"{OUT}/p13-4-question.png"); ok("Close asks first", ("Discard your changes?" in names(), "The slate stays as it was." in names() or "The slate stays as it was, and your changes are lost." in names()), (True, True))
    key("alt", "f4"); time.sleep(.8); ok("closing the question is not an answer: the draft and its window stay", ("Button 3, again, Ctrl+D" in names(), "Discard your changes?" in names()), (True, False))
    close(); act("Keep editing"); time.sleep(.6); ok("Keep editing: the draft is still there", ("Button 3, again, Ctrl+D" in names(), "Discard your changes?" in names()), (True, False))
    key("alt", "f4"); time.sleep(.8); ok("closing the window asks too", "Discard your changes?" in names(), True); act("Discard"); time.sleep(.8)
    ok("Discard: the window is gone, and the panel is as it was", ("Save slate" in names(), "Reopen tab, Ctrl+Shift+T" in names(), "again, Ctrl+D" in names(), color_of(s, "reopen")), (False, True, False, COLORS["Lilac"]))
    edit(); ok("a new draft starts from the panel, not from the discarded one", ("Button 3, Reopen tab, Ctrl+Shift+T" in names(), "Button 3, again, Ctrl+D" in names(), usable("Save slate")), (True, False, [False])); close(); ok("with nothing changed, Close closes at once", ("Save slate" in names(), "Discard your changes?" in names()), (False, False))

def save():
    """T11: Save keeps the change."""
    s = begin(); edit(); change_reopen(); store(); all_ = names(); ok("Save slate: the panel has the change, and the window and the selected button stay", ("again, Ctrl+D" in all_, "Reopen tab, Ctrl+Shift+T" in all_, log("^edit")[-1:], "Button 3" in all_, usable("Save slate")), (True, False, ["edit: saved"], True, [False]))
    ok("the other five are as before", [n for n in ("New tab, Ctrl+T", "Next tab, Ctrl+Tab", "Find, Ctrl+F", "Address, Ctrl+L", "Play / pause, No player") if n not in all_], []); click(*s["reopen"]); time.sleep(.4); ok("a tap sends nothing while the window is open", keys(), [])
    close(); click(400, 200); time.sleep(.3); keys(); click(*s["reopen"]); time.sleep(.4); shot(f"{OUT}/p13-5-saved.png"); ok("afterwards: exactly Ctrl+D", (keys(), color_of(s, "reopen")), (CTRL_D, COLORS["Rose"])); click(*s["tile"]); time.sleep(.4); ok("and Address still sends Ctrl+L", keys(), CTRL_L)
    edit(); ok("the next draft starts from the saved panel", "Button 3, again, Ctrl+D" in names(), True); select(4); preset("Play / pause"); store(); close(); ok("a button can be given a media action", [n for n in names() if n.startswith("Play / pause,")], ["Play / pause, No player"] * 2)
    click(400, 200); time.sleep(.3); keys(); click(*s["find"]); time.sleep(.4); ok("and without a player a tap on it sends nothing", (keys(), (says() or "")[:24]), ([], "No media player is open.")); again(); ok("a new start has the saved panel", ("Reopen tab, Ctrl+Shift+T" in names(), "again, Ctrl+D" in names()), (False, True))

def controls():
    """Every color, shortcuts built from the controls, and labels that can't be."""
    s = begin(access=False); edit(); LONG = "A label has 1 to 18 characters, without line breaks or direction marks."
    for n, name in enumerate(COLORS): select(n + 1); act(name)
    select(1); letter(26); select(2); key("alt", "h"); time.sleep(.3); letter(10); shot(f"{OUT}/p13-6-controls.png")
    ok("Tab and a letter, with and without Shift, by keyboard", ("Button 1, New tab, Ctrl+Tab" in names(), "Button 2, Next tab, Ctrl+Shift+K" in names(), "Sends Ctrl+Shift+K to the window with the keyboard." in names()), (True, True, True))
    select(6); preset("Custom shortcut"); ok("Custom shortcut on the media button starts from Ctrl+B, whatever was looked at before", "Button 6, Play / pause, Ctrl+B" in names(), True); preset("Play / pause")
    select(3); key("alt", "l"); key("ctrl", "a"); key("backspace"); time.sleep(.4); ok("an empty label: said, Save is off, and the draft keeps the label from before", (LONG in names(), usable("Save slate"), "Button 3, Reopen tab, Ctrl+Shift+T" in names()), (True, [False], True))
    select(4); select(3); ok("looking at another button and back: the old label, and no complaint", ("Button 3, Reopen tab, Ctrl+Shift+T" in names(), LONG in names()), (True, False)); key("alt", "l"); key("ctrl", "a"); key("backspace"); time.sleep(.4)
    text("  "); time.sleep(.4); ok("only spaces: said, and Save is off", ("A label needs something to read." in names(), usable("Save slate")), (True, [False])); key("ctrl", "a"); text("12345678901234567890"); time.sleep(.4); ok("more than 18 characters can't be typed, and 18 are fine", ("Button 3, 123456789012345678, Ctrl+Shift+T" in names(), usable("Save slate")), (True, [True]))
    store(); close(); move(400, 200); time.sleep(.5); shot(f"{OUT}/p13-7-colors.png"); ok("saved: the six colors", [color_of(s, tile) for tile in NAMES], list(COLORS.values()))
    ok("and the shortcuts and the long label", [n for n in ("New tab, Ctrl+Tab", "Next tab, Ctrl+Shift+K", "123456789012345678, Ctrl+Shift+T") if n not in names()], []); ok("the panel keeps its size with the longest label", box(), s["box"])

parts = {"isolation": isolation, "cancel": cancel, "save": save, "controls": controls}
__all__ = exports(parts)
if __name__ == "__main__":
    try: run(parts, sys.argv[1:])
    finally: one_screen()
