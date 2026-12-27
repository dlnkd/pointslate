"""The checks of the panel that is dragged, its tray icon, and the one window that edits every panel.
Usage: p25.py [tray|drag|edit]...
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
def begin(arm=True):
    fresh(); s = where()
    if arm: request("allow"); click(400, 200); click(*s["status"]); time.sleep(.3)
    return s
def drag(a, b, steps=30, wait=.012):
    move(a[0] + 2, a[1]); time.sleep(.1); move(*a); time.sleep(.1); button(True); time.sleep(.05)
    for n in range(1, steps + 1): move(a[0] + (b[0] - a[0]) * n / steps, a[1] + (b[1] - a[1]) * n / steps); time.sleep(wait)
    time.sleep(.1); button(False); time.sleep(.4)

def tray():
    s = begin(); at = icon(); ok("the icon is in the tray, in sight", bool(at), True)
    if not at: return
    click(*at); time.sleep(.8); ok("a click hides the panel, and PointSlate goes on", (gone(), sh("pgrep -xc pointslate")), (None, "1"))
    click(*at); time.sleep(.8); ok("another one brings it back where it was", box(), s["box"]); ok("paused", "Paused. Arm the panel" in names(), True)
    n = keys(); click(*where()["tile"]); time.sleep(.4); ok("so a tap sends nothing", keys(), n)
    click(*where()["status"]); time.sleep(.3); click(*where()["tile"]); time.sleep(.4); ok("until it is armed", keys(), n + 2)
    click(*at, which="right"); time.sleep(1); shot(f"{OUT}/p25-menu.png"); text("e"); time.sleep(2)
    png = shot(f"{OUT}/p25-edit.png"); ok("the panel is behind it", near(seen(png, W // 2 + 200) or (), s["box"]), False); ok("the menu's second entry opens the editing window", "Save panel" in names(), True)
    key("alt", "c"); time.sleep(.8); ok("which has the keyboard: Alt+C closes it", "Save panel" in names(), False)
    def pick(downs): click(*at, which="right"); time.sleep(1); shot(f"{OUT}/p25-menu.png"); [key("down") for _ in range(downs)]; key("ret"); time.sleep(1)
    pick(3); ok("the menu has the panels: Listening is on the screen now, paused, without a window", ("New tab, Ctrl+T" in names(), "Paused. Arm the panel" in names(), "Save panel" in names(), json.loads(sh(f"cat {CONFIG}/panels.json"))["active"]), (False, True, False, 1))
    click(*at); time.sleep(.8); pick(2); ok("choosing one while the panel is hidden shows it", (box(), "New tab, Ctrl+T" in names()), (s["box"], True))
    sh("systemctl --user restart plasma-plasmashell"); time.sleep(9); at = icon(); ok("after Plasma's own panel started again the icon is back", bool(at), True)
    click(*at); time.sleep(.8); ok("and works", gone(), None); sh(RUN); time.sleep(1); ok("starting PointSlate again shows the panel", box(), s["box"])
    click(*icon(), which="right"); time.sleep(1); key("up"); key("ret"); time.sleep(1.2); ok("the menu's last entry quits", sh("pgrep -xc pointslate"), "0")

def dragged():
    s = begin(); l, t, r, b = s["box"]; n, f = keys(), focus()
    for name, a, to in (("its name", s["name"], (-500, -300)), ("the line at the bottom", None, (200, 90)), ("the gap between two tiles", None, (-120, 100))):
        w = where(); l, t, r, b = w["box"]; a = {"its name": w["name"], "the line at the bottom": w["note"]}.get(name, (l + 146, t + 120))
        drag(a, (a[0] + to[0], a[1] + to[1])); got = box(); ok(f"dragged by {name}", near(got, (l + to[0], t + to[1], r + to[0], b + to[1]), 1) or got, True)
    ok("still armed, nothing sent, and the app kept the keyboard", ("Ready. Pause the panel" in names(), keys() - n, focus() - f), (True, 0, 0))
    w = where(); click(*w["tile"]); time.sleep(.4); ok("a tap works there", keys() - n, 2)
    drag(w["tile"], (w["tile"][0] + 200, w["tile"][1] - 100)); ok("a tile doesn't drag it, and a press that leaves it sends nothing", (box(), keys() - n), (w["box"], 2))
    drag(w["name"], (w["name"][0] - 900, w["name"][1] - 700)); got = box(); ok("dragged off the top left: whole, in the corner", got[:2], (0, 0))
    ok("saved", (saved()["x"], saved()["y"]), (0, 0)); w = where(); drag(w["name"], (w["name"][0] + 333, w["name"][1] + 222)); want = box()
    sh("pkill -x pointslate; sleep .4"); panel(); ok("it is there after a new start", box(), want)
    w = where(); drag(w["name"], (W - 5, H - 5)); time.sleep(.3); shot(f"{OUT}/p25-corner.png"); ok("it can go over the taskbar", (saved()["x"], saved()["y"]), (W - 426, H - 312))
    menu(); key("alt", "o"); time.sleep(.5); key("alt", "c"); time.sleep(.6); ok("Reset position", box(), s["box"])

def edit():
    def rows(): return [name for role, _, name in tree() if role == "radio button"]
    def usable(name): return [on for role, on, n in tree() if n == name and role == "button"]
    def mark(name):
        """Marks the panel next to the one in use, with the keyboard: from its name back to the list, and then up or down."""
        key("alt", "n"); time.sleep(.2); key("shift", "tab"); time.sleep(.2); key("down" if name == "Listening" else "up"); time.sleep(.8)
    begin(arm=False); menu(); ok("every panel is in the list, and the draft is of the marked one", (rows(), "Button 1, New tab, Ctrl+T" in names(), usable("Save panel")), (["Browser", "Listening"], True, [False]))
    shot(f"{OUT}/p25-window.png"); mark("Listening"); ok("marking the other one: its draft, and it is on the screen", ("Button 1, New tab, Ctrl+T" in names(), any(n.startswith("Button 1,") for n in names())), (False, True))
    first = next(n for n in names() if n.startswith("Button 1,")); act(first); act("Remove"); ok("a change can be saved", usable("Save panel"), [True])
    mark("Browser"); shot(f"{OUT}/p25-ask.png"); ok("another panel is marked now: a question first", "Save your changes to “Listening” first?" in names(), True)
    act("Keep editing"); ok("Keep editing: the draft is still there", (first in names(), usable("Save panel")), (False, [True]))
    mark("Browser"); act("Save them"); time.sleep(.8); ok("Save them: saved, and then the other panel", ("Button 1, New tab, Ctrl+T" in names(), usable("Save panel")), (True, [False]))
    mark("Listening"); ok("the change is there", first in names(), False)
    act("Restore previous save"); time.sleep(.4); mark("Browser"); act("Discard them"); time.sleep(.6); mark("Listening"); ok("Discard them: gone", first in names(), False)
    act("Add Browser"); time.sleep(.6); ok("added", rows(), ["Browser", "Listening", "Browser 2"]); act("Delete"); time.sleep(.6); act("Delete it"); time.sleep(.6); ok("deleted", rows(), ["Browser", "Listening"])
    act("Large"); time.sleep(.6); ok("the size counts at once", saved()["size"], "large"); act("Standard"); key("esc"); time.sleep(.8); ok("Escape closes the window", "Save panel" in names(), False)
    # GTK says one thing itself about every window like the panel, once a program reads the windows out. It means nothing.
    ok("nothing went to the log as an error", [line for line in log("panicked\\|CRITICAL") if "set_a11y_properties" not in line], [])

parts = {"tray": tray, "drag": dragged, "edit": edit}
if __name__ == "__main__": run(parts, sys.argv[1:])
