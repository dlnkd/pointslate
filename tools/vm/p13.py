"""The P13 checks, with T11: one button is changed in a draft. The draft can't act, and only becomes the panel when it is saved (see drive.py).
Usage: p13.py [isolation|cancel|save|controls|preview|grip]...
"""
import sys

from p11 import *

def chord(*names): return [f"down {n}" for n in names] + [f"up {n}" for n in reversed(names)]
CTRL_L, CTRL_D, CTRL_SHIFT_T = chord("Control_L", "l"), chord("Control_L", "d"), chord("Control_L", "Shift_L", "T")
LABELS = ["New tab, Ctrl+T", "Next tab, Ctrl+Tab", "Reopen tab, Ctrl+Shift+T", "Find, Ctrl+F", "Address, Ctrl+L", "Play / pause, Not available yet"]
PRESETS = ["Custom shortcut", "New tab", "Close tab", "Reopen tab", "Next tab", "Previous tab", "Find", "Address", "Reload", "New window", "Bookmark", "Undo", "Redo", "Cut", "Copy", "Paste", "Select all", "Save", "Play / pause", "Next track", "Previous track"]
COLORS = {"Mint": "9ceacd", "Sky": "b3d9fe", "Lilac": "cdc3ff", "Amber": "ffd28d", "Rose": "ffbebc", "Slate": "32445c"}
PAUSED_ROSE, PAUSED_LILAC = "b28584", "8f8ab0"
ICONS = ["Plus", "Arrow", "Turn back", "Magnifier", "Globe", "Star", "Keyboard", "Undo", "Redo", "Play and pause", "Next track", "Previous track"]
NO_MEDIA = "PointSlate can't control media players yet. Nothing was sent."
count = 0

def keys():
    """Every key event that reached the receiver since the last call."""
    global count
    lines = sh("grep -a '^down\\|^up' ps/receiver.log").splitlines(); new = lines[count:]; count = len(lines); return new
def begin(access=True):
    """Starts the receiver and the panel. With access, the panel is armed afterwards."""
    global count
    one_screen(); fresh(); count = 0; s = where()
    if access: request("allow"); click(400, 200); click(*s["status"]); time.sleep(.3); keys()
    return s
def usable(name):
    """Whether a button can be pressed. Not the choices of that name, such as the Undo icon."""
    return [can for role, can, n in tree() if n == name and role == "button"]
def edit(s): click(*s["edit"]); time.sleep(1.2)
def select(n): act(f"Button {n}, {LABELS[n - 1]}")
def preset(name):
    """Chooses from the list of actions, by keyboard."""
    key("alt", "a"); time.sleep(.8); key("home"); time.sleep(.1)
    for _ in range(PRESETS.index(name)): key("down"); time.sleep(.05)
    key("ret"); time.sleep(.5)
def letter(place):
    """Chooses a key for the shortcut from its list, by keyboard: A is 0, and Tab is 26."""
    key("alt", "t"); time.sleep(.8); key("home"); time.sleep(.1)
    for _ in range(place): key("down"); time.sleep(.05)
    key("ret"); time.sleep(.5)
def label(words):
    key("alt", "l"); time.sleep(.2); key("ctrl", "a"); text(words); time.sleep(.4)
def color_of(s, tile):
    """The color inside a tile of the panel in use, near its top left."""
    return "%02x%02x%02x" % Image.open(shot(f"{OUT}/p13.png")).convert("RGB").getpixel((s["box"][0] + 24 + 136 * (NAMES.index(tile) % 3), s[tile][1] - 36))
def change_reopen():
    """Button 3 becomes "again", a rose star that sends Ctrl+D."""
    select(3); preset("Bookmark"); label("again"); act("Rose"); act("Star"); time.sleep(.3)

def isolation():
    """T11: no live output while editing, from the panel in use or from the draft."""
    s = begin(); click(*s["reopen"]); time.sleep(.4); ok("before: Reopen tab sends Ctrl+Shift+T", keys(), CTRL_SHIFT_T)
    edit(s); all_ = names(); shot(f"{OUT}/p13-1-editor.png")
    ok("Edit opens a draft of the panel", ("Draft" in all_, [f"Button {n + 1}, {l}" in all_ for n, l in enumerate(LABELS)], usable("Save panel")), (True, [True] * 6, [False]))
    h = seen(f"{OUT}/p13-1-editor.png", 1050); ok("the panel in use makes room: only its grip is left, and no tile to tap", (h[2] - h[0] < 90, h[3] - h[1] < 90, "Show the editor" in all_, "Reopen tab, Ctrl+Shift+T" in all_), (True, True, True, False))
    key("alt", "tab"); time.sleep(.8); click((h[0] + h[2]) // 2, (h[1] + h[3]) // 2); time.sleep(.8); key("alt", "l"); text("x"); key("backspace"); time.sleep(.3)
    ok("its grip brings the editor back in front, with the keyboard, and sends nothing", (keys(), "Save panel" in names()), ([], True))
    for n in range(1, 7): select(n); time.sleep(.1)
    ok("pressing every button of the draft sends nothing", keys(), [])
    select(3)
    for name in list(COLORS) + ICONS: act(name)
    for name in PRESETS[1:]: preset(name)
    # The last of these was a media action. "Custom shortcut" makes it the shortcut in the controls again: Ctrl+S, from Save.
    preset("Custom shortcut"); key("alt", "h"); time.sleep(.3); letter(11); label("typed here"); shot(f"{OUT}/p13-2-changed.png")
    ok("nor does any control of the editor, or typing in it", (keys(), "Sends Ctrl+Shift+L to the window with the keyboard." in names(), "Button 3, typed here, Ctrl+Shift+L" in names()), ([], True, True))
    key("alt", "c"); time.sleep(.8); act("Discard"); time.sleep(.8); move(500, 300); time.sleep(.3)
    ok("after Cancel and Discard the panel is back as it was, and paused, not armed", ("Paused. Arm the panel" in names(), "Save panel" in names(), "Reopen tab, Ctrl+Shift+T" in names(), where()["box"], color_of(s, "reopen")), (True, False, True, s["box"], PAUSED_LILAC))
    click(400, 200); click(*s["reopen"]); time.sleep(.4); ok("so a tap sends nothing", keys(), []); click(*s["status"]); time.sleep(.3); click(*s["reopen"]); time.sleep(.4); ok("until it is armed: the old Ctrl+Shift+T", keys(), CTRL_SHIFT_T)

def cancel():
    """T11: Cancel preserves the original."""
    s = begin(); edit(s); change_reopen(); all_ = names(); shot(f"{OUT}/p13-3-draft.png")
    ok("the draft shows the change, and what the button really sends", ("Button 3, again, Ctrl+D" in all_, "Sends Ctrl+D to the window with the keyboard." in all_, usable("Save panel")), (True, True, [True]))
    key("alt", "c"); time.sleep(.8); shot(f"{OUT}/p13-4-question.png"); ok("Cancel asks first", ("Discard your changes?" in names(), "The panel stays as it was." in names()), (True, True))
    key("alt", "f4"); time.sleep(.8); ok("closing the question is not an answer: the draft and its window stay", ("Button 3, again, Ctrl+D" in names(), "Discard your changes?" in names()), (True, False))
    key("alt", "c"); time.sleep(.8); act("Keep editing"); time.sleep(.6); ok("Keep editing: the draft is still there", ("Button 3, again, Ctrl+D" in names(), "Discard your changes?" in names()), (True, False))
    key("alt", "f4"); time.sleep(.8); ok("closing the window asks too", "Discard your changes?" in names(), True); act("Discard"); time.sleep(.8)
    ok("Discard: the editor is gone, and the panel is as it was", ("Save panel" in names(), [n for n in names() if n.endswith(("Ctrl+Shift+T", "Ctrl+D"))], color_of(s, "reopen")), (False, ["Reopen tab, Ctrl+Shift+T", "Ctrl+Shift+T"], PAUSED_LILAC))
    click(400, 200); click(*s["status"]); time.sleep(.3); click(*s["reopen"]); time.sleep(.4); ok("armed again, it sends what it sent before", keys(), CTRL_SHIFT_T)
    edit(s); ok("a new draft starts from the panel, not from the discarded one", ("Button 3, Reopen tab, Ctrl+Shift+T" in names(), "Button 3, again, Ctrl+D" in names(), usable("Save panel")), (True, False, [False]))
    key("alt", "c"); time.sleep(.8); ok("with nothing changed, Cancel closes at once", ("Save panel" in names(), "Discard your changes?" in names()), (False, False))

def save():
    """T11: Save keeps the change, and the target must be refocused before use."""
    s = begin(); edit(s); change_reopen(); act("Save panel"); time.sleep(.8); all_ = names()
    ok("Save panel closes the editor, and the panel has the change", ("Save panel" in all_, "again, Ctrl+D" in all_, "Reopen tab, Ctrl+Shift+T" in all_, log("^edit"), color_of(s, "reopen")), (False, True, False, ["edit: saved"], PAUSED_ROSE))
    ok("the other five are as before", [n for n in all_ if n in ("New tab, Ctrl+T", "Next tab, Ctrl+Tab", "Find, Ctrl+F", "Address, Ctrl+L", "Play / pause, Not available yet")], ["New tab, Ctrl+T", "Next tab, Ctrl+Tab", "Find, Ctrl+F", "Address, Ctrl+L", "Play / pause, Not available yet"])
    click(*s["reopen"]); time.sleep(.4); ok("it comes back paused: a tap sends nothing", (keys(), "Paused. Arm the panel" in names()), ([], True))
    # The desktop gives the keyboard back to the window that had it before the editor. A click there makes sure.
    click(400, 200); click(*s["status"]); time.sleep(.3); ok("arming sends nothing", keys(), [])
    click(*s["reopen"]); time.sleep(.4); shot(f"{OUT}/p13-5-saved.png"); ok("armed: exactly Ctrl+D, and the panel says so", (keys(), "Sent Ctrl+D." in names(), color_of(s, "reopen")), (CTRL_D, True, COLORS["Rose"]))
    click(*s["tile"]); time.sleep(.4); ok("and Address still sends Ctrl+L", keys(), CTRL_L)
    edit(s); ok("the next draft starts from the saved panel", "Button 3, again, Ctrl+D" in names(), True); select(4); preset("Play / pause"); act("Save panel"); time.sleep(.8)
    ok("a button can be given a media action, which the panel shows as not available", [n for n in names() if n.startswith("Play / pause,")], ["Play / pause, Not available yet"] * 2)
    click(400, 200); click(*s["status"]); time.sleep(.3); click(*s["find"]); time.sleep(.4); ok("and a tap on it sends nothing", (keys(), NO_MEDIA in names()), ([], True))
    sh("pkill -x pointslate; sleep .5"); panel(); ok("kept after quitting: a new start has the saved panel", ("Reopen tab, Ctrl+Shift+T" in names(), "again, Ctrl+D" in names()), (False, True))

def controls():
    """Every color, shortcuts built from the controls, and labels that can't be."""
    s = begin(access=False); edit(s)
    for n, name in enumerate(COLORS): select(n + 1); act(name)
    select(1); letter(26); select(2); key("alt", "h"); time.sleep(.3); letter(10); shot(f"{OUT}/p13-6-controls.png")
    ok("Tab and a letter, with and without Shift, by keyboard", ("Button 1, New tab, Ctrl+Tab" in names(), "Button 2, Next tab, Ctrl+Shift+K" in names(), "Sends Ctrl+Shift+K to the window with the keyboard." in names()), (True, True, True))
    # A media button gets a shortcut that the user builds, starting from one that no preset has.
    select(6); preset("Custom shortcut"); ok("Custom shortcut on the media button starts from Ctrl+B, whatever was looked at before", ("Button 6, Play / pause, Ctrl+B" in names(), "Custom shortcut" in names()), (True, True)); preset("Play / pause")
    select(3); key("alt", "l"); key("ctrl", "a"); key("backspace"); time.sleep(.4)
    ok("an empty label: said, Save is off, and the draft keeps the label from before", ("A label has 1 to 18 characters, without line breaks or direction marks." in names(), usable("Save panel"), "Button 3, Reopen tab, Ctrl+Shift+T" in names()), (True, [False], True))
    select(4); select(3); ok("looking at another button and back: the old label, and no complaint", ("Button 3, Reopen tab, Ctrl+Shift+T" in names(), "A label has 1 to 18 characters, without line breaks or direction marks." in names()), (True, False))
    key("alt", "l"); key("ctrl", "a"); key("backspace"); time.sleep(.4)
    text("  "); time.sleep(.4); ok("only spaces: said, and Save is off", ("A label needs something to read." in names(), usable("Save panel")), (True, [False]))
    key("ctrl", "a"); text("12345678901234567890"); time.sleep(.4); ok("more than 18 characters can't be typed, and 18 are fine", ("Button 3, 123456789012345678, Ctrl+Shift+T" in names(), usable("Save panel")), (True, [True]))
    act("Save panel"); time.sleep(.8); move(400, 200); time.sleep(.3); got = [color_of(s, tile) for tile in NAMES]; shot(f"{OUT}/p13-7-colors.png")
    ok("saved: the six colors, in preview", got[:5], list(COLORS.values())[:5]); ok("the sixth button is the media one, which keeps its dark look", ("Play / pause, Not available yet" in names(), got[5]), (True, "18263b"))
    ok("and the shortcuts and the long label", ("New tab, Ctrl+Tab" in names(), "Next tab, Ctrl+Shift+K" in names(), "123456789012345678, Ctrl+Shift+T" in names()), (True, True, True))
    for size in SIZES:
        choose("Top left", size.capitalize()); there(f"{size}: the panel keeps its size with the longest label", "top-left", size, (1280, 800)); shot(f"{OUT}/p13-long-{size}.png")

def preview():
    """A changed panel in preview: it says what it would send, and no longer what Firefox does."""
    s = begin(access=False); edit(s); select(5); preset("Reload"); act("Save panel"); time.sleep(.8); click(*s["tile"]); time.sleep(.4)
    ok("preview names the new shortcut, and sends nothing", ("This would send Ctrl+R. Nothing was sent. To use it, press Enable." in names(), keys(), "Reload, Ctrl+R" in names()), (True, [], True))
    click(*s["find"]); time.sleep(.4); ok("for the others too, without the words about Firefox", "This would send Ctrl+F. Nothing was sent. To use it, press Enable." in names(), True)
    edit(s); act("Button 5, Reload, Ctrl+R"); preset("Address"); act("Save panel"); time.sleep(.8); click(*s["tile"]); time.sleep(.4)
    ok("changed back to the example, it says what Firefox does again", "Ctrl+L goes to the address bar in Firefox. Nothing was sent. To use it, press Enable." in names(), True)

def grip():
    """The grip while the editor is open, also of a panel that was collapsed from the window it had open before."""
    s = begin(); act("Panel settings"); time.sleep(1.2); edit(s); ok("Edit with the panel's own window open", "Save panel" in names(), True)
    act("Collapse"); time.sleep(.8); all_ = names()
    ok("Collapse from that window: the grip still leads to the editor", (saved()["shown"], "Show the editor" in all_, "Show the panel" in all_, "Save panel" in all_), ("handle", True, False, True))
    act("Show the editor"); time.sleep(.8); all_ = names()
    ok("and pressing it leaves the panel as it is", (saved()["shown"], "Show the editor" in all_, "Save panel" in all_, "Reopen tab, Ctrl+Shift+T" in all_), ("handle", True, True, False))
    act("Cancel"); time.sleep(.8); all_ = names()
    ok("after the editor, it is the grip of a collapsed panel", ("Show the panel" in all_, "Show the editor" in all_, "Save panel" in all_), (True, False, False))
    act("Show the panel"); time.sleep(.8); ok("which brings the panel back", (saved()["shown"], "Reopen tab, Ctrl+Shift+T" in names(), keys()), ("panel", True, []))
    edit(s); sh(RUN); time.sleep(1.2); all_ = names()
    ok("started again while editing: the editor, and no other window", ("Save panel" in all_, "Quit PointSlate" in all_, sh("pgrep -x -c pointslate")), (True, False, "1")); key("alt", "c"); time.sleep(.6)
    sh(RUN); time.sleep(1.2); ok("started again otherwise: the panel's own window", "Quit PointSlate" in names(), True); key("alt", "c")

parts = {"isolation": isolation, "cancel": cancel, "save": save, "controls": controls, "preview": preview, "grip": grip}
__all__ = exports(parts)
if __name__ == "__main__":
    try: run(parts, sys.argv[1:])
    finally: one_screen()
