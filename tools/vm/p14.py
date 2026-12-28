"""The P14 checks, with T12: buttons are moved, swapped, made wide, removed and added in the draft, and every step can be taken back (see drive.py).
Usage: p14.py [steps|pointer|keyboard|add|panel]...

"pointer" and "keyboard" make the same panel in two ways, and compare what was saved.
"""
import sys

from p13 import *

B = ["Button 1, New tab, Ctrl+T", "Button 2, Next tab, Ctrl+Tab", "Button 3, Reopen tab, Ctrl+Shift+T", "Button 4, Find, Ctrl+F", "Button 5, Address, Ctrl+L", "Button 6, Play / pause, Media"]
HOW = "Press the place it should go to. Or use the arrow keys and Enter. Escape leaves it where it is."
def in_the_way(name): return f"“{name}” is in the way, and the two can't swap places there. Nothing was moved."
# What both ways of arranging have to end in: Address and New tab swapped, Reopen tab gone, Play / pause in its place.
WANT = ["Address", "Next tab", "Play / pause", "Find", "New tab"]
def places():
    """The draft's picture, place by place: its buttons and empty places, as a screen reader gets them."""
    return [n for n in names() if n.startswith("Empty place") or (n.startswith("Button ") and ", " in n)]
def short(order): return [n.split(", ")[1] if n.startswith("Button") else "-" for n in order]
def draft_box():
    """Where the draft's picture is on the screen. The panel in use is further right."""
    return seen(shot(f"{OUT}/p14.png"), 0, 825)
def cell(box, n):
    """The middle of the nth place of the draft's picture."""
    return box[0] + 61 + (n % 3) * 105, box[1] + 47 + (n // 3) * 76
def drag(a, b):
    move(a[0] + 1, a[1]); time.sleep(.1); move(*a); time.sleep(.15); button(True); time.sleep(.2)
    for step in range(1, 7): move(a[0] + (b[0] - a[0]) * step // 6, a[1] + (b[1] - a[1]) * step // 6); time.sleep(.06)
    time.sleep(.25); button(False); time.sleep(.7)
def said(text): return text in names()
def the(label):
    """The button with this label in the draft's picture. Its number is its place, which changes when it moves."""
    return next(n for n in places() if n.split(", ")[1:2] == [label])
def press(name): act(name); time.sleep(.3)
WIDTH = """import gi; gi.require_version('Atspi', '2.0'); from gi.repository import Atspi; Atspi.set_timeout(800, 800)
def walk(o):
    yield o
    for n in range(o.get_child_count()): yield from walk(o.get_child_at_index(n))
desk = Atspi.get_desktop(0)
for n in range(desk.get_child_count()):
    if desk.get_child_at_index(n).get_name() == 'pointslate':
        for o in walk(desk.get_child_at_index(n)):
            if o.get_role_name() == 'spin button' and o.get_name() == 'Width': o.get_value_iface().set_current_value(COUNT)"""
def width(count):
    """Makes the selected button this many columns wide."""
    sh(f"echo {base64.b64encode(WIDTH.replace('COUNT', str(count)).encode()).decode()} | base64 -d | timeout 20 python3 -"); time.sleep(.6)
def grid(): got = json.loads(sh(f"cat {CONFIG}/panels.json"))["panels"][0]; return got["grid"]["columns"], [(b["slot"], b["span"], b["id"]) for b in sorted(got["buttons"], key=lambda b: b["slot"])]
def start():
    s = begin(access=False); edit(s); return s, draft_box()

def steps():
    """T12: no silent overwrites, and Undo restores the previous draft."""
    s, box = start(); ok("the draft has the panel's six buttons, in its order, and an empty row", places(), B + [f"Empty place, row 3, column {n}" for n in (1, 2, 3)])
    press(B[2]); key("alt", "r"); time.sleep(.5); one = places(); ok("Remove leaves an empty place", first_six(one), ["New tab", "Next tab", "-", "Find", "Address", "Play / pause"])
    press(the("Next tab")); width(2); two = places(); shot(f"{OUT}/p14-2-wide.png"); ok("Next tab can be two wide there", short(two)[:5], ["New tab", "Next tab", "Find", "Address", "Play / pause"])
    drag(cell(box, 3), cell(box, 1)); time.sleep(.3); shot(f"{OUT}/p14-3-drop.png"); ok("Find dropped on the wide button: nothing moves, and it says why", (said(in_the_way("Next tab")), places()), (True, two))
    drag(cell(box, 0), cell(box, 1)); ok("New tab dropped on the wide button: the same", (said(in_the_way("Next tab")), places()), (True, two))
    drag(cell(box, 3), cell(box, 4)); three = places(); ok("Find dropped on Address: they swap", short(three)[:5], ["New tab", "Next tab", "Address", "Find", "Play / pause"])
    key("alt", "u"); time.sleep(.4); ok("Undo: the draft before the swap", places(), two); key("alt", "u"); time.sleep(.4); ok("Undo: before the width", places(), one)
    key("alt", "u"); time.sleep(.4); ok("Undo: before Remove, and that is the panel again", (places()[:6], usable("Undo"), usable("Save slate")), (B, [False], [False]))
    for _ in range(6): press(next(n for n in places() if n.startswith("Button"))); key("alt", "r"); time.sleep(.3)
    ok("every button removed: the draft has none, and says how to add one", ([n for n in places() if n.startswith("Button")], said("This slate is blank. Click an empty place in the draft to add a button.")), ([], True))
    for _ in range(6): key("alt", "u"); time.sleep(.3)
    ok("six times Undo: all back", (places()[:6], usable("Save slate")), (B, [False])); close(); ok("so Close has nothing to ask", ("Discard your changes?" in names(), "Save slate" in names()), (False, False))
def first_six(order): return short(order)[:6]

def pointer():
    """The panel of WANT, made with the mouse: dragging, and Move with a click on the place."""
    s, box = start()
    drag(cell(box, 0), cell(box, 4)); ok("dragged onto each other, New tab and Address swap", first_six(places()), ["Address", "Next tab", "Reopen tab", "Find", "New tab", "Play / pause"])
    click(*cell(box, 2)); time.sleep(.3); press("Remove"); ok("Reopen tab is removed", short(places())[2], "-"); drag(cell(box, 5), cell(box, 2)); ok("Play / pause is dragged to the empty place", first_six(places()), WANT + ["-"])
    # Move, and then a click: the way without dragging, for a finger too.
    click(*cell(box, 3)); time.sleep(.3); act_move(); ok("Move says what to do", said(HOW), True); click(*cell(box, 0)); time.sleep(.7); ok("a click on Address: Find and Address swap", first_six(places()), ["Find", "Next tab", "Play / pause", "Address", "New tab", "-"])
    act_move(); click(*cell(box, 3)); time.sleep(.7); ok("and back the same way", (first_six(places()), said(HOW)), (WANT + ["-"], False)); store(); ok("saved", [(slot, id_) for slot, _, id_ in grid()[1]], SAVED)
def act_move(): key("alt", "m"); time.sleep(.4)
SAVED = [(0, "address"), (1, "next"), (2, "toggle"), (3, "find"), (4, "new")]

def keyboard():
    """The same panel, made with the keyboard: Move with the arrow keys and Enter."""
    s, box = start()
    press(B[0]); act_move(); key("down"); key("right"); time.sleep(.3); shot(f"{OUT}/p14-5-moving.png"); key("ret"); time.sleep(.7); ok("Move, down, right, Enter: New tab and Address swap", first_six(places()), ["Address", "Next tab", "Reopen tab", "Find", "New tab", "Play / pause"])
    press(the("Reopen tab")); key("alt", "r"); time.sleep(.5); ok("Reopen tab is removed", short(places())[2], "-"); press(the("Play / pause")); act_move(); key("up"); key("ret"); time.sleep(.7); ok("Move, up, Enter: Play / pause goes to the empty place", first_six(places()), WANT + ["-"])
    # The keys stop at the draft's edges, and Escape gives up.
    press(the("Find")); act_move()
    for k in ("left", "left", "down", "down", "up", "up", "up", "right", "right", "right", "right"): key(k)
    key("esc"); time.sleep(.6); ok("Move, many arrows, Escape: nothing moved, and the window stays", (first_six(places()), said(HOW)), (WANT + ["-"], False)); act_move()
    for k in ("up", "right", "right", "right"): key(k)
    key("ret"); time.sleep(.7); ok("to the top right, where Play / pause is: they swap", first_six(places()), ["Address", "Next tab", "Find", "Play / pause", "New tab", "-"]); key("alt", "u"); time.sleep(.4); ok("Undo takes that back", first_six(places()), WANT + ["-"])
    # Move is on, the keyboard is somewhere else: the arrow keys and Enter are that control's, and using it ends the move.
    press(the("Find")); act_move(); key("alt", "l"); time.sleep(.3); key("ctrl", "a"); text("seek"); key("left"); key("ret"); time.sleep(.5)
    ok("typing a label while Move was on: the label changes, nothing moves, and Move is off", (first_six(places()), said(HOW)), (["Address", "Next tab", "Play / pause", "seek", "New tab", "-"], False)); key("alt", "u"); time.sleep(.4)
    store(); ok("saved: the same panel as with the mouse", [(slot, id_) for slot, _, id_ in grid()[1]], SAVED)

def add():
    """A button for an empty place, by clicking it."""
    s, box = start(); press(B[2]); key("alt", "r"); time.sleep(.5); click(*cell(box, 2)); time.sleep(.6); shot(f"{OUT}/p14-6-added.png"); ok("a click on the empty place adds a button, with a shortcut to set", ("Button 3, Shortcut, Ctrl+B" in places(), usable("Remove")), (True, [True]))
    key("alt", "u"); time.sleep(.4); ok("Undo takes it away", short(places())[2], "-"); click(*cell(box, 2)); time.sleep(.6); preset("Reload"); time.sleep(.3)
    ok("choosing an action gives it that", (first_six(places()), said("Sends Ctrl+R to the window with the keyboard."), "Button 3, Reload, Ctrl+R" in places()), (["New tab", "Next tab", "Reload", "Find", "Address", "Play / pause"], True, True)); label("again"); act("Rose"); store()
    ok("and it is a button like the others", (len(grid()[1]), "again, Ctrl+R" in names()), (6, True))

def in_use():
    """The panel in use follows a saved arrangement, and its taps go to the buttons where they are now."""
    s = begin(); edit(s); press(B[5]); key("alt", "r"); time.sleep(.4); press(B[2]); key("alt", "r"); time.sleep(.4); press(B[0]); act_move(); key("down"); key("right"); key("ret"); time.sleep(.7); press(the("New tab")); width(2); store(); close(); click(400, 200); move(500, 300); time.sleep(.3); shot(f"{OUT}/p14-7-panel.png")
    ok("saved: Address first, an empty place, New tab wide at the bottom", grid(), (3, [(0, 1, "address"), (1, 1, "next"), (3, 1, "find"), (4, 2, "new")]))
    l, t, r, b = s["box"]; at = lambda n: (l + 81 + 136 * (n % 3), t + 62 + 98 * (n // 3)); ok("the panel kept its size", box(), s["box"]); keys()
    for n, (name, want) in enumerate([("Address", chord("Control_L", "l")), ("Next tab", chord("Control_L", "Tab")), ("the empty place", []), ("Find", chord("Control_L", "f")), ("New tab, on its left half", chord("Control_L", "t")), ("New tab, on its right half", chord("Control_L", "t"))]):
        click(*at(n)); time.sleep(.5); ok(f"a tap on {name}", keys(), want)
    click((at(4)[0] + at(5)[0]) // 2, at(4)[1]); time.sleep(.5); ok("and in the middle of the wide one, where the gap was", keys(), chord("Control_L", "t"))

parts = {"steps": steps, "pointer": pointer, "keyboard": keyboard, "add": add, "panel": in_use}
__all__ = exports(parts)
if __name__ == "__main__":
    try: run(parts, sys.argv[1:])
    finally: one_screen()
