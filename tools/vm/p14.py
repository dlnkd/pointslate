"""The P14 checks, with T12: buttons are moved, swapped, made wide, removed and added in the draft, and every step can be taken back (see drive.py).
Usage: p14.py [refusals|pointer|keyboard|add|panel]...

"pointer" and "keyboard" make the same panel in two ways, and compare what was saved.
"""
import sys

from p13 import *

B = ["Button 1, New tab, Ctrl+T", "Button 2, Next tab, Ctrl+Tab", "Button 3, Reopen tab, Ctrl+Shift+T", "Button 4, Find, Ctrl+F", "Button 5, Address, Ctrl+L", "Button 6, Play / pause, Not available yet"]
EDGE = "This button is at the right edge, and a wide one needs the place to its right. Move it first."
HOW = "Press the place it should go to. Or use the arrow keys and Enter. Escape leaves it where it is."
def taken(name): return f"“{name}” is in the place to the right. Move or remove it first."
def in_the_way(name): return f"“{name}” is in the way, and the two can't swap places there. Nothing was moved."
# What both ways of arranging have to end in: Address and New tab swapped, Reopen tab gone, Play / pause in its place, New tab wide.
# The buttons are named by their ids here, as the log has them: PointSlate doesn't write the user's labels to it.
WANT = ("layout: 0x1 address [slate globe Ctrl+L] | 1x1 next [sky next-tab Ctrl+Tab] | 2x1 toggle [amber play play_pause] | "
        "3x1 find [slate search Ctrl+F] | 4x2 new [mint plus Ctrl+T]")

def places():
    """The draft's picture, place by place: its buttons and empty places, as a screen reader gets them."""
    return [n for n in names() if n.startswith("Empty place") or (n.startswith("Button ") and ", " in n)]
def short(order): return [n.split(", ")[1] if n.startswith("Button") else "-" for n in order]
def draft_box():
    """Where the draft's picture is on the screen. The panel in use is further right."""
    return seen(shot(f"{OUT}/p14.png"), 0, 830)
def cell(box, n):
    """The middle of the nth place of the draft's picture."""
    return box[0] + 62 + (n % 3) * 106, box[3] - 48 - (1 - n // 3) * 78
def drag(a, b):
    move(a[0] + 1, a[1]); time.sleep(.1); move(*a); time.sleep(.15); button(True); time.sleep(.2)
    for step in range(1, 7): move(a[0] + (b[0] - a[0]) * step // 6, a[1] + (b[1] - a[1]) * step // 6); time.sleep(.06)
    time.sleep(.25); button(False); time.sleep(.7)
def said(text): return text in names()
def the(label):
    """The button with this label in the draft's picture. Its number is its place, which changes when it moves."""
    return next(n for n in places() if n.split(", ")[1:2] == [label])
def press(name): act(name); time.sleep(.3)
def start():
    s = begin(access=False); edit(s); return s, draft_box()

def refusals():
    """T12: no silent overwrites, no spans across rows, and Undo restores the previous draft."""
    s, box = start(); ok("the draft has the panel's six buttons, in its order", places(), B)
    press(B[2]); key("alt", "w"); time.sleep(.4); shot(f"{OUT}/p14-1-edge.png")
    ok("Wide at the right edge: refused, with what to do", (said(EDGE), places(), usable("Save panel"), usable("Undo")), (True, B, [False], [False]))
    press(B[1]); key("alt", "w"); time.sleep(.4); ok("Wide over a neighbor: refused, and the neighbor is named", (said(taken("Reopen tab")), places(), usable("Undo")), (True, B, [False]))
    press(B[5]); key("alt", "w"); time.sleep(.4); ok("Wide in the last place: refused, not carried into nothing", (said(EDGE), places()), (True, B))
    press(B[2]); key("alt", "r"); time.sleep(.5); one = places(); ok("Remove leaves an empty place", short(one), ["New tab", "Next tab", "-", "Find", "Address", "Play / pause"])
    press(the("Next tab")); key("alt", "w"); time.sleep(.5); two = places(); shot(f"{OUT}/p14-2-wide.png"); ok("now Next tab can be wide", (short(two), said(taken("Reopen tab"))), (["New tab", "Next tab", "Find", "Address", "Play / pause"], False))
    drag(cell(box, 3), cell(box, 1)); time.sleep(.3); shot(f"{OUT}/p14-3-drop.png")
    ok("Find dropped on the wide button: nothing moves, and it says why", (said(in_the_way("Next tab")), places()), (True, two))
    drag(cell(box, 1), cell(box, 5)); ok("the wide button dropped on the last place would end there, over two others: nothing moves, and it says why", (said(in_the_way("Address")), places()), (True, two))
    drag(cell(box, 0), cell(box, 1)); ok("New tab dropped on the wide button: the same", (said(in_the_way("Next tab")), places()), (True, two))
    drag(cell(box, 3), cell(box, 4)); three = places(); ok("Find dropped on Address: they swap", short(three), ["New tab", "Next tab", "Address", "Find", "Play / pause"])
    key("alt", "u"); time.sleep(.4); ok("Undo: the draft before the swap", places(), two)
    key("alt", "u"); time.sleep(.4); ok("Undo: before Wide", places(), one)
    key("alt", "u"); time.sleep(.4); ok("Undo: before Remove, and that is the panel again", (places(), usable("Undo"), usable("Save panel")), (B, [False], [False]))
    for _ in range(6): press(next(n for n in places() if n.startswith("Button"))); key("alt", "r"); time.sleep(.3)
    ok("with every button removed, Save is off and the window says why", (short(places()), said("A panel needs at least one button."), usable("Save panel")), (["-"] * 6, True, [False]))
    for _ in range(6): key("alt", "u"); time.sleep(.3)
    ok("six times Undo: all back", (places(), usable("Save panel")), (B, [False])); key("alt", "c"); time.sleep(.6); ok("so Cancel has nothing to ask", "Discard your changes?" in names(), False)

def pointer():
    """The panel of WANT, made with the mouse: dragging, and Move with a click on the place."""
    s, box = start()
    drag(cell(box, 0), cell(box, 4)); ok("dragged onto each other, New tab and Address swap", short(places()), ["Address", "Next tab", "Reopen tab", "Find", "New tab", "Play / pause"])
    click(*cell(box, 2)); time.sleep(.3); press("Remove"); ok("Reopen tab is removed", short(places())[2], "-")
    drag(cell(box, 5), cell(box, 2)); ok("Play / pause is dragged to the empty place", short(places()), ["Address", "Next tab", "Play / pause", "Find", "New tab", "-"])
    # Wide is a check box, which the screen reader interface doesn't switch. Its key does.
    click(*cell(box, 4)); time.sleep(.3); key("alt", "w"); time.sleep(.4); shot(f"{OUT}/p14-4-pointer.png"); ok("and New tab is made wide", short(places()), ["Address", "Next tab", "Play / pause", "Find", "New tab"])
    # Move, and then a click: the way without dragging, for a finger too.
    click(*cell(box, 3)); time.sleep(.3); press("Move"); ok("Move says what to do", said(HOW), True); click(*cell(box, 0)); time.sleep(.7)
    ok("a click on Address: Find and Address swap", short(places()), ["Find", "Next tab", "Play / pause", "Address", "New tab"])
    press("Move"); click(*cell(box, 3)); time.sleep(.7); ok("and back the same way", (short(places()), said(HOW)), (["Address", "Next tab", "Play / pause", "Find", "New tab"], False))
    press("Save panel"); time.sleep(.8); ok("saved", log("^layout")[-1:], [WANT])

def keyboard():
    """The same panel, made with the keyboard: Move with the arrow keys and Enter."""
    s, box = start()
    press(B[0]); key("alt", "m"); time.sleep(.3); key("down"); key("right"); time.sleep(.3); shot(f"{OUT}/p14-5-moving.png"); key("ret"); time.sleep(.7)
    ok("Move, down, right, Enter: New tab and Address swap", short(places()), ["Address", "Next tab", "Reopen tab", "Find", "New tab", "Play / pause"])
    press(the("Reopen tab")); key("alt", "r"); time.sleep(.5); ok("Reopen tab is removed", short(places())[2], "-")
    press(the("Play / pause")); key("alt", "m"); time.sleep(.3); key("up"); key("ret"); time.sleep(.7)
    ok("Move, up, Enter: Play / pause goes to the empty place", short(places()), ["Address", "Next tab", "Play / pause", "Find", "New tab", "-"])
    press(the("New tab")); key("alt", "w"); time.sleep(.5); ok("and New tab is made wide, and is button 5 now", (short(places()), the("New tab")), (["Address", "Next tab", "Play / pause", "Find", "New tab"], "Button 5, New tab, Ctrl+T"))
    # The keys stop at the panel's edges, and Escape gives up.
    press(the("Find")); key("alt", "m"); time.sleep(.3)
    for k in ("left", "left", "down", "down", "up", "up", "up", "right", "right", "right", "right"): key(k)
    key("esc"); time.sleep(.6); ok("Move, many arrows, Escape: nothing moved", (short(places()), said(HOW)), (["Address", "Next tab", "Play / pause", "Find", "New tab"], False))
    key("alt", "m"); time.sleep(.3)
    for k in ("up", "right", "right", "right"): key(k)
    key("ret"); time.sleep(.7); ok("to the top right, where Play / pause is: they swap", short(places()), ["Address", "Next tab", "Find", "Play / pause", "New tab"])
    key("alt", "u"); time.sleep(.4); ok("Undo takes that back", short(places()), ["Address", "Next tab", "Play / pause", "Find", "New tab"])
    # Move is on, the keyboard is somewhere else: the arrow keys and Enter are that control's, and using it ends the move.
    press(the("Find")); key("alt", "m"); time.sleep(.3); key("alt", "l"); time.sleep(.3); key("ctrl", "a"); text("seek"); key("left"); key("ret"); time.sleep(.5)
    ok("typing a label while Move was on: the label changes, nothing moves, and Move is off", (short(places()), said(HOW)), (["Address", "Next tab", "Play / pause", "seek", "New tab"], False))
    key("alt", "u"); time.sleep(.4)
    key("alt", "s"); time.sleep(.8); ok("saved: the same panel as with the mouse", log("^layout")[-1:], [WANT])

def add():
    """A button for an empty place, by choosing an action."""
    s, box = start(); press(B[2]); key("alt", "r"); time.sleep(.5); press("Empty place, row 1, column 3"); shot(f"{OUT}/p14-6-empty.png")
    ok("an empty place: an action can be chosen, or Add pressed", (said("Empty"), said("Choose an action to put a button here, or press Add for a shortcut of your own."), usable("Add"), [can for role, can, n in tree() if n == "Move" and role == "toggle button"]), (True, True, [True], [False]))
    key("alt", "d"); key("alt", "r"); time.sleep(.5); ok("Add: a button with a shortcut to set, which no preset has. Remove right after it, as in a double-click, does nothing", ("Button 3, Shortcut, Ctrl+B" in places(), said("Custom shortcut"), usable("Remove")), (True, True, [True]))
    time.sleep(.5); key("alt", "u"); time.sleep(.4); press("Empty place, row 1, column 3")
    preset("Reload"); time.sleep(.3); ok("choosing one puts a button there", (short(places()), said("Sends Ctrl+R to the window with the keyboard.")), (["New tab", "Next tab", "Reload", "Find", "Address", "Play / pause"], True))
    new = "Button 3, Reload, Ctrl+R"; ok("it is numbered by its place, like the others", new in places(), True)
    label("again"); act("Rose"); press("Save panel"); time.sleep(.8)
    ok("and it is a button like the others", (log("^layout")[-1].split(" | ")[2], "again, Ctrl+R" in names()), ("2x1 button-1 [rose restore Ctrl+R]", True))

def in_use():
    """The panel in use follows a saved arrangement, and its taps go to the buttons where they are now."""
    s = begin(); edit(s); press(B[5]); key("alt", "r"); time.sleep(.4); press(B[2]); key("alt", "r"); time.sleep(.4); press(B[0]); key("alt", "m"); time.sleep(.3); key("down"); key("right"); key("ret"); time.sleep(.7)
    press(the("New tab")); key("alt", "w"); time.sleep(.4); press("Save panel"); time.sleep(.8); click(400, 200); move(500, 300); time.sleep(.3); shot(f"{OUT}/p14-7-panel.png")
    ok("saved: Address first, an empty place, New tab wide at the bottom", log("^layout")[-1], "layout: 0x1 address [slate globe Ctrl+L] | 1x1 next [sky next-tab Ctrl+Tab] | 3x1 find [slate search Ctrl+F] | 4x2 new [mint plus Ctrl+T]")
    l, t, r, b = s["box"]; at = lambda n: (l + 78 + 137 * (n % 3), t + 112 + 98 * (n // 3)); ok("the panel kept its size", seen(f"{OUT}/p14-7-panel.png", 600), s["box"])
    click(*s["status"]); time.sleep(.3); keys()
    for n, (name, want) in enumerate([("Address", chord("Control_L", "l")), ("Next tab", chord("Control_L", "Tab")), ("the empty place", []), ("Find", chord("Control_L", "f")), ("New tab, on its left half", chord("Control_L", "t")), ("New tab, on its right half", chord("Control_L", "t"))]):
        click(*at(n)); time.sleep(.5); ok(f"a tap on {name}", keys(), want)
    click((at(4)[0] + at(5)[0]) // 2, at(4)[1]); time.sleep(.5); ok("and in the middle of the wide one, where the gap was", keys(), chord("Control_L", "t"))
    for size in SIZES:
        choose("Top left", size.capitalize()); there(f"{size}: the panel keeps its size with a wide button and an empty place", "top-left", size, (1280, 800)); shot(f"{OUT}/p14-panel-{size}.png")

parts = {"refusals": refusals, "pointer": pointer, "keyboard": keyboard, "add": add, "panel": in_use}
__all__ = exports(parts)
if __name__ == "__main__":
    try: run(parts, sys.argv[1:])
    finally: one_screen()
