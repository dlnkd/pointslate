"""The checks of the panel that only has buttons, is dragged and resized, its tray icon, and the one window that edits every panel.
Usage: p25.py [tray|drag|resize|says|edit|many|columns|lock]...
"""
import json, sys
from drive import *

def saved(): return json.loads(sh(f"cat {STATE}/placement.json"))
def keys(): return len(sh("grep -a '^down' ps/receiver.log").splitlines())
def focus(): return recv()["losses"]
def icon():
    """Where PointSlate's icon is in the tray: a spot of mint in the right half of the taskbar."""
    move(400, 200); time.sleep(.6)  # The tray shows the icon under the pointer in other colors.
    im = Image.open(shot(f"{OUT}/p25-bar.png")).convert("RGB").crop((W // 2, H - 48, W, H)); px = im.load()
    at = [(x, y) for y in range(im.height) for x in range(im.width) if px[x, y] == (0x9c, 0xea, 0xcd)]
    return at and ((min(x for x, _ in at) + max(x for x, _ in at)) // 2 + W // 2, (min(y for _, y in at) + max(y for _, y in at)) // 2 + H - 48)
def gone(): return seen(shot(f"{OUT}/p25-gone.png")) or None
def begin(allow=True):
    fresh(); s = where()
    if allow: request("allow"); click(400, 200); time.sleep(.3)
    return s
def size(b): return b[2] - b[0], b[3] - b[1]
def drag(a, b, steps=30, wait=.012):
    move(a[0] + 2, a[1]); time.sleep(.1); move(*a); time.sleep(.1); button(True); time.sleep(.05)
    for n in range(1, steps + 1): move(a[0] + (b[0] - a[0]) * n / steps, a[1] + (b[1] - a[1]) * n / steps); time.sleep(wait)
    time.sleep(.1); button(False); time.sleep(.4)

def tray():
    s = begin(); at = icon(); ok("the icon is in the tray, in sight", bool(at), True)
    if not at: return
    n = keys(); click(*s["tile"]); time.sleep(.4); ok("with access a tap works at once", keys(), n + 2)
    click(*at); time.sleep(.8); ok("a click hides the panel, and PointSlate goes on", (gone(), sh("pgrep -xc pointslate")), (None, "1"))
    click(*s["tile"]); time.sleep(.4); ok("a press where it was sends nothing", keys(), n + 2); click(400, 200)
    click(*at); time.sleep(.8); ok("another one brings it back where it was", box(), s["box"]); click(*s["tile"]); time.sleep(.4); ok("and it works", keys(), n + 4)
    click(*at, which="right"); time.sleep(1); text("e"); time.sleep(2)
    png = shot(f"{OUT}/p25-edit.png"); ok("the menu opens the editing window", "Save panel" in names(), True)
    key("alt", "c"); time.sleep(.8); ok("which has the keyboard: Alt+C closes it", "Save panel" in names(), False)
    def pick(downs): click(*at, which="right"); time.sleep(1); shot(f"{OUT}/p25-menu.png"); [key("down") for _ in range(downs)]; key("ret"); time.sleep(1)
    pick(3); ok("the menu has the panels: Listening is on the screen now, without a window", ("New tab, Ctrl+T" in names(), "Save panel" in names(), json.loads(sh(f"cat {CONFIG}/panels.json"))["active"]), (False, False, 1))
    click(*at); time.sleep(.8); pick(2); ok("choosing one while the panel is hidden shows it", (box(), "New tab, Ctrl+T" in names()), (s["box"], True))
    sh("systemctl --user restart plasma-plasmashell"); time.sleep(9); at = icon(); ok("after Plasma's own panel started again the icon is back", bool(at), True)
    click(*at); time.sleep(.8); ok("and works", gone(), None); sh(RUN); time.sleep(1); ok("starting PointSlate again shows the panel", box(), s["box"])
    click(*icon(), which="right"); time.sleep(1); key("up"); key("ret"); time.sleep(1.2); ok("the menu's last entry quits", sh("pgrep -xc pointslate"), "0")

def dragged():
    s = begin(); ok("only the buttons: as large as they need, at the bottom right", s["box"], (830, 506, 1264, 728)); n, f = keys(), focus()
    ok("and nothing else on it", {name for role, _, name in tree() if role == "label" and name}, {"New tab", "Next tab", "Reopen tab", "Find", "Address", "Play / pause", "Ctrl+T", "Ctrl+Tab", "Ctrl+Shift+T", "Ctrl+F", "Ctrl+L", "No player"})
    for name, part, to in (("the space around the buttons", "edge", (-400, -300)), ("the gap between two buttons", "gap", (150, 90))):
        w = where(); l, t, r, b = w["box"]; a = w[part]; drag(a, (a[0] + to[0], a[1] + to[1])); got = box(); ok(f"dragged by {name}", near(got, (l + to[0], t + to[1], r + to[0], b + to[1]), 1) or got, True)
    ok("nothing sent, and the app kept the keyboard", (keys() - n, focus() - f), (0, 0))
    w = where(); click(*w["tile"]); time.sleep(.4); ok("a tap works there", keys() - n, 2)
    drag(w["tile"], (w["tile"][0] + 200, w["tile"][1] - 100)); ok("a button doesn't drag it, and a press that leaves it sends nothing", (box(), keys() - n), (w["box"], 2))
    drag(w["edge"], (w["edge"][0] - 900, w["edge"][1] - 700)); got = box(); ok("dragged off the top left: whole, in the corner", got[:2], (0, 0))
    ok("saved", (saved()["x"], saved()["y"]), (0, 0)); w = where(); drag(w["gap"], (w["gap"][0] + 333, w["gap"][1] + 222)); want = box()
    sh("pkill -x pointslate; sleep .4"); panel(); ok("it is there after a new start", box(), want)
    w = where(); drag(w["gap"], (W - 5, H - 5)); time.sleep(.3); ok("it can go over the taskbar", (saved()["x"], saved()["y"]), (W - 434, H - 222))
    menu(); key("alt", "o"); time.sleep(.5); key("alt", "c"); time.sleep(.6); ok("Reset size and position", box(), s["box"])

def resize():
    s = begin(); w = where(); drag(w["gap"], (w["gap"][0] - 430, w["gap"][1] - 260)); n, f = keys(), focus(); w = where(); l, t, r, b = w["box"]; ok("moved to the middle", (l, t), (400, 246))
    drag((r - 3, t + 60), (r + 214, t + 60)); got = box(); shot(f"{OUT}/p25-large.png"); ok("the right edge: larger, and the left side stays", near(got, (l, t, l + 651, t + 333), 3) or got, True)
    ok("saved", 149 <= saved()["scale"] <= 151, True); w = where(); click(*w["tile"]); time.sleep(.4); ok("Address is where it looks, and works", (keys() - n, log("^tap")[-1].split(": ")[1]), (2, "Sent Ctrl+L."))
    r, b = got[2], got[3]; drag((l + 3, t + 100), (l + 163, t + 100)); got = box(); ok("the left edge: smaller, and the right side stays", near((got[2], got[1], size(got)[0]), (r, t, 491), 4) or got, True)
    l, t, r, b = got; drag((l + 4, t + 4), (l - 150, t - 80)); got = box(); ok("the top left corner: larger, and the bottom right stays", near(got[2:], (r, b), 3) and size(got)[0] > 600 or got, True)
    l, t, r, b = got; drag((r - 4, b - 4), (l + 20, t + 20)); got = box(); shot(f"{OUT}/p25-small.png"); ok("not smaller than its words can be read", (size(got), saved()["scale"]), ((304, 156), 70)); ok("the top left stays", near(got[:2], (l, t), 2), True)
    drag((got[2] - 3, got[1] + 60), (W - 2, got[1] + 60), steps=60); got = box(); ok("not off the screen", got[2] <= W and got[3] <= H and size(got)[0] > 500 or got, True)
    ok("nothing sent, and the app kept the keyboard", (keys() - n, focus() - f), (2, 0)); want = box()
    sh("pkill -x pointslate; sleep .4"); panel(); ok("it has that size after a new start", near(box(), want, 1), True)

def says_():
    s = begin(allow=False); ok("nothing to say at first", says(), None); request("deny"); ok("refused: the window says so, not the panel", (says(), "Try again" in names()), (None, True)); key("esc"); time.sleep(.6)
    request("allow"); click(400, 200); n = keys(); click(*s["tile"]); time.sleep(.5); ok("it worked: nothing to say", (keys() - n, says()), (2, None))
    click(*s["play"]); time.sleep(.5); ok("no player: a message", (says() or "")[:24], "No media player is open. "[:24]); shot(f"{OUT}/p25-says.png"); ok("the app kept the keyboard", keys() - n, 2)
    time.sleep(7); ok("it goes away", says(), None); click(*s["play"]); time.sleep(.5); click(*s["tile"]); time.sleep(.5); ok("or with the next tap that works", (says(), keys() - n), (None, 4))
    f = focus(); click(*s["play"]); time.sleep(.5); m = s["box"][1] - 25; click((s["box"][0] + s["box"][2]) // 2, m); time.sleep(.4); ok("or when it is pressed", (says(), focus() - f), (None, 0))
    end_access(); time.sleep(.5); ok("access ended: a message", says(), "Keyboard access has ended. The next press on the panel asks for it again.")
    click(400, 200); click(*s["tile"]); time.sleep(1.2); ok("and the next press asks", "Enable shortcuts" in names(), True)

def edit():
    def rows(): return [name for role, _, name in tree() if role == "radio button"]
    def usable(name): return [on for role, on, n in tree() if n == name and role == "button"]
    def mark(name):
        """Marks the panel next to the one in use, with the keyboard: from its name back to the list, and then up or down."""
        key("alt", "n"); time.sleep(.2); key("shift", "tab"); time.sleep(.2); key("down" if name == "Listening" else "up"); time.sleep(.8)
    begin(allow=False); menu(); ok("every panel is in the list, and the draft is of the marked one", (rows(), "Button 1, New tab, Ctrl+T" in names(), usable("Save panel")), (["Browser", "Listening"], True, [False]))
    shot(f"{OUT}/p25-window.png"); mark("Listening"); ok("marking the other one: its draft, and it is on the screen", ("Button 1, New tab, Ctrl+T" in names(), any(n.startswith("Button 1,") for n in names())), (False, True))
    first = next(n for n in names() if n.startswith("Button 1,")); act(first); act("Remove"); ok("a change can be saved", usable("Save panel"), [True])
    mark("Browser"); shot(f"{OUT}/p25-ask.png"); ok("another panel is marked now: a question first", "Save your changes to “Listening” first?" in names(), True)
    act("Keep editing"); ok("Keep editing: the draft is still there", (first in names(), usable("Save panel")), (False, [True]))
    mark("Browser"); act("Save them"); time.sleep(.8); ok("Save them: saved, and then the other panel", ("Button 1, New tab, Ctrl+T" in names(), usable("Save panel")), (True, [False]))
    mark("Listening"); ok("the change is there", first in names(), False)
    act("Restore previous save"); time.sleep(.4); mark("Browser"); act("Discard them"); time.sleep(.6); mark("Listening"); ok("Discard them: gone", first in names(), False)
    act("Add Browser"); time.sleep(.6); ok("added", rows(), ["Browser", "Listening", "Browser 2"]); act("Delete"); time.sleep(.6); act("Delete it"); time.sleep(.6); ok("deleted", rows(), ["Browser", "Listening"])
    key("esc"); time.sleep(.8); ok("Escape closes the window", "Save panel" in names(), False)
    # GTK says one thing itself about every window like the panel, once a program reads the windows out. It means nothing.
    ok("nothing went to the log as an error", [line for line in log("panicked\\|CRITICAL") if "set_a11y_properties" not in line], [])

def many():
    def free(row, column): return f"Empty place, row {row}, column {column}"
    def grid(): panel = json.loads(sh(f"cat {CONFIG}/panels.json"))["panels"][0]; return panel["version"], panel["grid"]["columns"], panel["grid"]["rows"], len(panel["buttons"])
    s = begin(); menu(); act(free(3, 1)); act("Add"); act(free(3, 2)); act("Add"); act(free(4, 3)); act("Add"); shot(f"{OUT}/p25-more.png"); key("alt", "s"); time.sleep(.8); key("alt", "c"); time.sleep(.8)
    got = box(); shot(f"{OUT}/p25-nine.png"); ok("three more buttons in two more rows: the panel grew by those", (size(got), grid()), ((434, 418), (3, 3, 4, 9)))
    n = keys(); w = where(); click(round(w["box"][0] + 81), round(w["box"][1] + 258)); time.sleep(.4); ok("a new button works", (keys() - n, log("^tap")[-1].split(": ")[1]), (2, "Sent Ctrl+B."))
def columns():
    def grid(): panel = json.loads(sh(f"cat {CONFIG}/panels.json"))["panels"][0]; return panel["version"], panel["grid"]["columns"], panel["grid"]["rows"], len(panel["buttons"])
    begin(allow=False)
    def columns(count):
        """Types a number into the field for the columns: it is the stop before the draft."""
        sh(f"echo {base64.b64encode(COLUMNS.replace('COUNT', str(count)).encode()).decode()} | base64 -d | timeout 20 python3 -"); time.sleep(.7)
    menu(); columns(6); shot(f"{OUT}/p25-bar.png"); key("alt", "s"); time.sleep(.8); key("alt", "c"); time.sleep(.8); got = box(); ok("six columns: one row", (size(got), grid()), ((842, 124), (3, 6, 1, 6)))
    menu(); columns(1); shot(f"{OUT}/p25-column.png"); key("alt", "s"); time.sleep(.8); key("alt", "c"); time.sleep(.8); got = box(); ok("one column", (grid(), size(got)), ((3, 1, 6, 6), (162, 614)))
    menu(); act("Button 1, New tab, Ctrl+T"); act("Remove"); act("Button 2, Next tab, Ctrl+Tab"); act("Remove"); key("alt", "s"); time.sleep(.8); key("alt", "c"); time.sleep(.8); got = box(); shot(f"{OUT}/p25-four.png"); ok("fewer buttons: a smaller panel, without the empty places above", (grid()[3], size(got)), (4, (162, 418)))
    ok("nothing went to the log as an error", [line for line in log("panicked\\|CRITICAL\\|WARNING") if "set_a11y_properties" not in line], [])

def lock():
    s = begin(); n = keys(); session = "$(loginctl list-sessions --no-legend | awk '$3 == \"'$USER'\" && $4 ~ /seat/ {print $1}')"
    sh(f"loginctl lock-session {session}"); time.sleep(3); ok("locked", log("^screen"), ["screen: locked"]); click(*s["tile"]); time.sleep(.5)
    sh(f"loginctl unlock-session {session}"); time.sleep(3); ok("a press on the lock screen sends nothing", (keys() - n, taps()), (0, 0))
    click(400, 200); click(*s["tile"]); time.sleep(.5); ok("after unlocking it works at once", (keys() - n, taps(), log("^screen")[-1]), (2, 1, "screen: unlocked"))

COLUMNS = """import gi; gi.require_version('Atspi', '2.0'); from gi.repository import Atspi
def walk(o):
    yield o
    for n in range(o.get_child_count()): yield from walk(o.get_child_at_index(n))
desk = Atspi.get_desktop(0)
for n in range(desk.get_child_count()):
    if desk.get_child_at_index(n).get_name() == 'pointslate':
        for o in walk(desk.get_child_at_index(n)):
            if o.get_role_name() == 'spin button': o.get_value_iface().set_current_value(COUNT)"""

parts = {"tray": tray, "drag": dragged, "resize": resize, "says": says_, "edit": edit, "many": many, "columns": columns, "lock": lock}
if __name__ == "__main__": run(parts, sys.argv[1:])
