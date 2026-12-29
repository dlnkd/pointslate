"""The P20a checks, with T17: editing without the pointer and without dragging, what a screen reader says, large text, small screens,
contrast, motion, touch and the sizes of what is pressed (see drive.py).
Usage: p20a.py [keys|lists|order|order2|icons|reader|reader2|text|small|contrast|motion|touch|still|sizes|dark|light]...

"reader" needs Orca in the VM, and reads what it would say from its log. "touch" adds a touchscreen to the VM.
"text", "small", "motion", "dark" and "light" change settings of the VM's desktop, and put them back.
"""
import sys

import drive
import p11
import p14
import p17
from p19 import *

CSS = os.path.join(os.path.dirname(__file__), "../../crates/pointslate-app/src/style.css")
SRC = os.path.join(os.path.dirname(__file__), "../../crates/pointslate-app/src")
B, HOW, EDITOR = p14.B, p14.HOW, "Edit slates"
SWATCHES, GLYPHS = list(COLORS), ICONS

def py(code, *args): return sh("echo " + base64.b64encode(code.encode()).decode() + " | base64 -d | timeout 30 python3 - " + " ".join(args) + " 2> /dev/null").strip()
WALK = """import gi, sys; gi.require_version('Atspi', '2.0'); from gi.repository import Atspi; Atspi.set_timeout(800, 800)
def walk(o, window=None):
    try:
        if o.get_role_name() in ('frame', 'dialog'): window = o
        yield o, window
        for n in range(o.get_child_count()):
            c = o.get_child_at_index(n)
            if c is not None: yield from walk(c, window)
    except Exception: return
def all_():
    desk = Atspi.get_desktop(0)
    for n in range(desk.get_child_count()):
        a = desk.get_child_at_index(n)
        if a.get_name() == 'pointslate': yield from walk(a)
def line(o): return ' '.join(o.get_name().splitlines())
"""
FOCUS = WALK + """for o, w in all_():
    try:
        if o.get_state_set().contains(Atspi.StateType.FOCUSED): print(o.get_role_name() + '|' + line(o))
    except Exception: pass"""
PARTS = WALK + """for o, w in all_():
    try:
        s = o.get_state_set(); e = o.get_extents(Atspi.CoordType.WINDOW); f = w.get_extents(Atspi.CoordType.WINDOW) if w else e
        if s.contains(Atspi.StateType.SHOWING) and o.get_role_name() in ('frame', 'dialog', 'button', 'toggle button', 'radio button', 'check box', 'combo box', 'text'):
            print('|'.join([w.get_name() if w else '', o.get_role_name(), line(o), str(e.x), str(e.y), str(e.width), str(e.height), str(f.width), str(f.height), str(int(s.contains(Atspi.StateType.FOCUSABLE))), str(int(s.contains(Atspi.StateType.CHECKED) or s.contains(Atspi.StateType.PRESSED)))]))
    except Exception: pass"""
def focused():
    """Where the keyboard is in PointSlate's windows: the role and the name that a screen reader has for it. "nothing" if it is nowhere."""
    return py(FOCUS) or "nothing"
def parts_(window=None):
    """What can be pressed in PointSlate's windows, or in one of them: its window, role, name, place and size in that window, the window's size, and whether the keyboard can go to it and whether it is marked."""
    rows = [line.split("|") for line in py(PARTS).splitlines()]
    return [{"window": r[0], "role": r[1], "name": r[2], "x": int(r[3]), "y": int(r[4]), "w": int(r[5]), "h": int(r[6]), "W": int(r[7]), "H": int(r[8]), "focusable": r[9] == "1", "marked": r[10] == "1"} for r in rows if len(r) == 11 and (window is None or r[0] == window)]
def frames(): return [n[2] for n in tree() if n[0] in WINDOWS]
def to(name, back=False, most=45):
    """Presses Tab until the keyboard is on this, and returns whether it got there with the keyboard on something all the way."""
    for _ in range(most):
        key("shift", "tab") if back else key("tab"); time.sleep(.2); now = focused()
        if now == "nothing": return False
        if now.split("|", 1)[1] == name: return True
    return False
def around(most=60):
    """Presses Tab until the keyboard is back where it was, and returns the names it was on, starting with where it was."""
    first = focused(); out = [first.split("|", 1)[-1]]
    for _ in range(most):
        key("tab"); time.sleep(.2); now = focused()
        if now == first: return out
        out.append(now.split("|", 1)[-1])
    return out + ["… and on"]
def again(): menu(); time.sleep(.3)
def new(access=False): return begin(access=access)
def tapped(): return log("^tap ")

def to_icons():
    """Tab until the keyboard is in the list of icons."""
    for _ in range(45):
        if focused().split("|", 1)[1:] and focused().split("|", 1)[1] in every_icon(): return True
        key("tab"); time.sleep(.2)
    return False
def every_icon(): return [p["name"] for p in parts_(EDITOR) if p["role"] == "toggle button" and p["w"] == p["h"] == 36]
def arrows(name, most=300):
    """From the first icon to this one with the right arrow key, which also shows that each one is reached."""
    key("home"); time.sleep(.3)
    for _ in range(most):
        if focused().endswith("|" + name): return True
        key("right"); time.sleep(.05)
    return False

def keys_():
    """T17, keyboard-only editing: a button is chosen, changed, moved, removed and saved, without the pointer and without dragging."""
    new(); again(); ok("starting PointSlate again opens the editing window, with the keyboard in it", (frames(), focused() != "nothing"), (["PointSlate", EDITOR], True))
    ok("Tab goes to the draft", to(B[0], most=20), True); key("right"); time.sleep(.2); key("right"); time.sleep(.2); key("spc"); time.sleep(.4); ok("the arrow keys go to the third button, and Space selects it", ("Button 3" in names(), focused()), (True, "toggle button|" + B[2]))
    preset("Bookmark"); after = focused(); label("again"); ok("an action from the list, with the keyboard back on the list's button afterwards, and a label typed", ("Button 3, again, Ctrl+D" in p14.places(), after), (True, "toggle button|Action"))
    key("alt", "h"); time.sleep(.3); letter(10); ok("Shift and another key for the shortcut", ("Button 3, again, Ctrl+Shift+K" in p14.places(), focused()), (True, "toggle button|Shortcut"))
    ok("Tab to a color, and Space", to("Rose"), True); key("spc"); time.sleep(.3); ok("Tab to the list of icons, and the arrow keys to one", (to_icons(), arrows("Star")), (True, True)); key("spc"); time.sleep(.3); ok("both are marked", [p["name"] for p in parts_(EDITOR) if p["marked"] and p["name"] in SWATCHES + GLYPHS], ["Rose", "Star"])
    key("alt", "m"); time.sleep(.5); ok("Move: it says how, and the keyboard is on the button that moves", (said(HOW), focused()), (True, "toggle button|Button 3, again, Ctrl+Shift+K")); key("left"); key("left"); time.sleep(.3); shot(f"{OUT}/p20a-1-moving.png"); key("ret"); time.sleep(.8)
    ok("left, left, Enter: it swaps with New tab, and the keyboard went with it", (p14.first_six(p14.places()), focused()), (["again", "Next tab", "New tab", "Find", "Address", "Play / pause"], "toggle button|Button 1, again, Ctrl+Shift+K"))
    key("right"); time.sleep(.2); key("spc"); time.sleep(.3); key("alt", "r"); time.sleep(.8); ok("Remove: the place is empty, and the keyboard is on it", (p14.first_six(p14.places())[1], focused()), ("-", "toggle button|Empty place, row 1, column 2"))
    key("spc"); time.sleep(.9); ok("Space on the empty place adds a button there", (p14.places()[1], focused() != "nothing"), ("Button 2, Shortcut, Ctrl+B", True)); key("alt", "u"); time.sleep(.6); ok("Alt+U takes that back, and the keyboard is still somewhere", (p14.short(p14.places())[1], focused() != "nothing"), ("-", True))
    key("alt", "s"); time.sleep(1); ok("Alt+S saves, and the window stays", (log("^edit")[-1:], frames()), (["edit: saved"], ["PointSlate", EDITOR])); key("esc"); time.sleep(.8); ok("Escape closes it", frames(), ["PointSlate"]); ok("in all of this, nothing on the panel was pressed", tapped(), [])

def lists():
    """The same for the slates: another one in use, renamed, copied, deleted, exported and imported, and a media player chosen."""
    sh(f"rm -rf {PLACE}; mkdir -p {PLACE}"); subprocess.run(["scp", "-q", *SSH[1:-1], os.path.join(os.path.dirname(__file__), "fake_player.py"), f"{HOST}:ps/"], check=True); p17.stop(); new(); again()
    key("alt", "n"); time.sleep(.2); key("shift", "tab"); time.sleep(.3); ok("back from the name: the list, on the one in use", focused(), "radio button|Browser"); key("down"); time.sleep(.9); one = kept()[1]; key("up"); time.sleep(.9); ok("down and up: the other one is in use, and then this one again", (one, kept()[1]), (1, 0))
    key("alt", "n"); time.sleep(.3); key("ctrl", "a"); type_("Mine"); key("ret"); time.sleep(.9); ok("a name typed, and Enter", kept()[2], ["Mine", "Listening"]); key("alt", "e"); time.sleep(.9); ok("Alt+E: a copy next to it, which is in use", (kept()[1:], focused() != "nothing"), ((1, ["Mine", "Mine 2", "Listening"]), True))
    key("alt", "n"); time.sleep(.2); ok("Tab to Delete", to("Delete", most=10), True); key("spc"); time.sleep(1); ok("it asks, with the keyboard on the answer that keeps it", focused(), "button|Keep it"); key("tab"); key("ret"); time.sleep(1.2); ok("Tab and Enter: deleted, and the keyboard is back in the window", (kept()[1:], focused() != "nothing", frames()), ((0, ["Mine", "Listening"]), True, ["PointSlate", EDITOR]))
    key("alt", "x"); time.sleep(2.5); key("ctrl", "a"); type_(f"{PLACE}/mine.json"); time.sleep(.5); key("ret"); time.sleep(2.5); ok("Alt+X, and a name typed in the desktop's window: it is in that file", (there(), said(copied("Mine"))), (["mine.json"], True))
    key("alt", "i"); time.sleep(2.5); type_(f"{PLACE}/mine.json"); time.sleep(.5); key("ret"); time.sleep(2.4); ok("Alt+I, and the file's name typed: what is in it, with the keyboard in the name, which is taken", (frames(), focused(), review()["add"]), (["PointSlate", EDITOR, "Import a slate"], "text|Name", [False]))
    key("ctrl", "a"); type_("Theirs"); time.sleep(.5); key("alt", "a"); time.sleep(1.2); ok("another name, and Alt+A adds it", (kept()[1:], frames()), ((2, ["Mine", "Listening", "Theirs"]), ["PointSlate", EDITOR]))
    p17.player("One"); p17.player("Two"); key("alt", "y"); time.sleep(1.2); ok("Alt+Y asks which player, with the keyboard on the first one", (p17.chooser()[1:], focused()), ((["One", "Two"], [], [False]), "radio button|One")); key("down"); time.sleep(.4); key("alt", "u"); time.sleep(1); ok("down marks the second one, and Alt+U takes it", (frames(), said("Media buttons are for Two.")), (["PointSlate", EDITOR], True)); p17.stop(); key("esc"); time.sleep(.6)

def outside():
    """How far the editing window is from the corner of the screen: from the draft's first button, which a picture finds."""
    box = p14.draft_box(); part = next(p for p in parts_(EDITOR) if p["name"] == "Mint" and p["role"] == "toggle button"); px = Image.open(f"{OUT}/p14.png").convert("RGB").load(); mint = (0x9c, 0xea, 0xcd)
    at = [(x, y) for y in range(box[1] + 100, min(H, box[3] + 200)) for x in range(box[2] + 40, min(W, box[2] + 460)) if px[x, y] == mint]
    return (min(x for x, _ in at) + max(x for x, _ in at)) / 2 - (part["x"] + part["w"] / 2), (min(y for _, y in at) + max(y for _, y in at)) / 2 - (part["y"] + part["h"] / 2)
LEFT = ["Name", "Add new slate", "Duplicate", "Import…", "Export…", "Delete"]
def in_order(way, wanted):
    """Whether these come in this order in what Tab went through, wherever the round began."""
    at = [way.index(name) for name in wanted if name in way]; missing = [name for name in wanted if name not in way]
    return missing or sum(b < a for a, b in zip(at, at[1:] + at[:1])) <= 1 or way
def order2():
    """The same with a button selected. The list of icons is one stop, and the arrow keys go through it."""
    new(); again(); act(B[0]); time.sleep(.3); act("Rose"); time.sleep(.3); key("alt", "l"); time.sleep(.3); way = around(60); all_ = every_icon(); at = way[way.index("Icon") + 1:way.index("Quit PointSlate")]; print("       icons:", len(all_), flush=True)
    ok("with a button selected and changed, Tab goes once around the window: its fields from top to bottom, one icon, and the window's buttons", (way[-1] != "… and on", in_order(way, ["Label", "Width", "Action", "Shift", "Shortcut", "Record shortcut", "Rose", "Custom…", "Icon", "Close", "Save slate", "Browser", "Name", B[0]]), len(at), at[0] in all_, len(all_) > 200), (True, True, 1, True, True)); print("      ", " / ".join(way), flush=True)
def icons_():
    """The list of icons with the keyboard: arrows, Home, End, Space, and what is the stop afterwards. And with the pointer and a search."""
    new(); again(); act(B[0]); time.sleep(.3); key("alt", "l"); all_ = every_icon(); here = lambda: focused().split("|", 1)[-1]; chosen = lambda: [p["name"] for p in parts_(EDITOR) if p["marked"] and p["name"] in all_]
    def press_(k): key(k); time.sleep(.25); return here()
    was = chosen(); to_icons(); ok("Tab goes to the chosen icon", [here()], was); ok("Home and End: the first and the last", (press_("home"), press_("end")), (all_[0], all_[-1])); ok("and the last one is in sight", seen_icon(here()), True)
    ok("at the ends the keys stay", (press_("right"), press_("down"), press_("home"), press_("left"), press_("up")), (all_[-1], all_[-1], all_[0], all_[0], all_[0])); one = press_("right"); down = press_("down"); ok("right, down and up", (one, all_.index(down) >= 11, press_("up")), (all_[1], True, all_[1]))
    ok("none of that chose one", chosen(), was); key("tab"); time.sleep(.4); out = here(); key("shift", "tab"); time.sleep(.4); ok("Tab leaves the list, and back in it is the chosen one", (out in all_, [here()]), (False, was))
    press_("home"); press_("right"); key("spc"); time.sleep(.5); ok("Space chooses, and the keyboard stays", (chosen(), here()), ([all_[1]], all_[1])); key("alt", "u"); time.sleep(.6); ok("Undo takes it back", chosen(), was)
    key("alt", "l"); time.sleep(.2); act("Star"); time.sleep(.4); ok("pressed otherwise, the keyboard is on it, and goes on from there", (here(), press_("right") != "Star", here() in all_), ("Star", True, True))
    for _ in range(3):
        if focused() == "entry|Icon": break
        key("shift", "tab"); time.sleep(.3)
    text("arrow left"); time.sleep(.9); key("tab"); time.sleep(.4); found = here(); ok("after a search, Tab goes to the first that was found, and the arrow key to the next", (found, press_("right"), press_("end")), ("Arrow left", "Arrow left right", every_icon()[-1])); key("esc"); time.sleep(.6); key("tab"); key("ret")
def seen_icon(name):
    p = next(p for p in parts_(EDITOR) if p["name"] == name and p["role"] == "toggle button"); low = min(q["y"] for q in parts_(EDITOR) if q["name"] == "Close"); return 0 < p["y"] and p["y"] + p["h"] <= low
def order():
    """T17, focus order: Tab goes through what can be used in the order it is read, column by column, Shift+Tab goes back the same way, and questions start on the answer that does no harm."""
    new(); again(); way = around(); ok("nothing selected: the slates, the draft, what belongs to the whole slate, and the window's buttons", in_order(way, ["Browser", *LEFT, "Columns", B[0], "Reset size and position", "Media player…", "Quit PointSlate", "Close"]), True); ok("and the keyboard is always on something", ("nothing" in way, "… and on" in way), (False, False))
    back = [focused().split("|", 1)[1]]
    for _ in range(len(way) - 1): key("shift", "tab"); time.sleep(.2); back.append(focused().split("|", 1)[1])
    ok("Shift+Tab goes the other way round", back, way[:1] + way[:0:-1]); to(B[0]); steps = []
    for k in ("right", "down", "left", "up"): key(k); time.sleep(.25); steps.append(focused().split("|", 1)[1])
    ok("in the draft the arrow keys go to the button on that side", steps, [B[1], B[4], B[3], B[0]]); time.sleep(.3); box = p14.draft_box(); x, y = p14.cell(box, 0); px = Image.open(f"{OUT}/p14.png").convert("RGB").load(); ring = (0xb3, 0xd9, 0xfe)
    ok("the draft's button that has the keyboard has a ring around it", ring in [px[x - 50 - d, y] for d in range(1, 9)], True); key("spc"); time.sleep(.3); act("Rose"); act(B[0]); time.sleep(.3)
    key("esc"); time.sleep(1); ok("Escape asks about the change, with the keyboard on the answer that keeps it", focused(), "button|Keep editing"); key("tab"); key("ret"); time.sleep(1); ok("Discard closes the window", frames(), ["PointSlate"])
    s = where(); click(*s["tile"]); time.sleep(1.3); ok("the window before the desktop's question starts on Not now", (focused(), around()), ("button|Not now", ["Not now", "Enable shortcuts", "Don't ask again at the next start"])); key("esc"); time.sleep(.8); ok("and Escape is Not now", (frames(), log("^access")), (["PointSlate"], []))

def orca(on):
    """Starts Orca with a log of what it says, or stops it. Its speech service doesn't end by itself when Orca is stopped, and the next Orca would wait for it."""
    sh('pkill -f "bin/[o]rca"; pkill -x orca; sleep 1; pkill -9 -x speech-dispatch; pkill -9 -f "^/usr/bin/speech-dispatche[r]"; sleep .5; rm -rf $XDG_RUNTIME_DIR/speech-dispatche?')
    if on: sh('export XDG_SESSION_TYPE=wayland; rm -f /tmp/orca.log; (setsid nohup orca --replace --debug-file /tmp/orca.log > /tmp/orca.out 2>&1 < /dev/null &); sleep 9')
SPEECH = """import re, sys
data = open('/tmp/orca.log', 'rb').read()
for m in re.finditer(r"SPEECH OUTPUT: '(.*?)' ?\\{'established'|(PRESENTATION MANAGER: Interrupting presentation)", data[int(sys.argv[1]):].decode('utf-8', 'replace'), re.S): print('<cut>' if m.group(2) else ' '.join(m.group(1).split()))
print(len(data))"""
heard_to = 0
def heard(wait=1.3):
    """What Orca has said since the last call, one piece after the other. "<cut>" is where it stopped what it was saying, as it does for a key that is pressed."""
    global heard_to
    time.sleep(wait); out = py(SPEECH, str(heard_to)).splitlines(); heard_to = int(out[-1]); return out[:-1]
def orca_cuts():
    """Whether this Orca stops a program's message for the reading of where the keyboard went. Orca 51.2 lets it finish, and 50.2 doesn't."""
    return int((re.search(r"\d+", sh("orca --version")) or [51])[0]) < 51
def hears(name, *wanted, wait=1.3):
    """Passes if Orca said all of these since the last call, and stopped none of them for what came after it. Where the VM is slow, Orca is too, so this waits up to 20 seconds for them. An Orca that is known to stop messages is only written down."""
    got = heard(wait); end_ = time.time() + 20
    while any(not any(w in piece for piece in got) for w in wanted) and time.time() < end_: got += heard(.7)
    missing = [w for w in wanted if not any(w in piece for piece in got)]; cut = [w for w in wanted if w not in missing and "<cut>" in got[max(n for n, piece in enumerate(got) if w in piece):]]
    if cut and orca_cuts(): print(f"      this Orca began and then stopped: {' / '.join(cut)}", flush=True); cut = []
    ok(name, (missing or cut) and (missing, cut, " / ".join(got)), [])
def settle():
    """Waits until Orca has nothing more to say, and forgets it."""
    while heard(1): pass
DENIED = "Keyboard access is off. To use the shortcuts, try again and allow it when your desktop asks. You can still edit and preview this slate."
def listen(part):
    """Runs a part with Orca on."""
    global heard_to
    if "orca" not in sh("command -v orca"): ok("Orca is in the VM", False, True); return
    ready(); sh(f"rm -rf {PLACE}; mkdir -p {PLACE}"); s = new(); orca(True); heard_to = 0
    try: hears("Orca is on", "Screen reader on."); part(s)
    finally: orca(False); p17.stop(); sh(f"pkill -x pointslate; rm -f {CONFIG}/panels.json {STATE}/placement.json")
def reader():
    """T17, a screen reader: what Orca says while the editing window is used with the keyboard. What is only shown, such as why something was refused, has to be said too."""
    def part(s):
        click(*s["tile"]); hears("the window before the desktop's question: all it says comes with the button that the keyboard starts on", "Set up shortcuts", "Not now", "PointSlate needs your desktop's permission to use the keyboard", wait=2); key("tab"); hears("and the button that agrees", "Enable shortcuts"); key("ret"); time.sleep(2.5); settle(); key("alt", "d")
        hears("the desktop's No: why there is no access", "Try again", DENIED, wait=2.5); key("esc"); settle(); again(); hears("the editing window: its name", "Edit slates", wait=1.8); to(B[0], most=20); hears("the draft and its first button, with what it does", "Draft of the slate", B[0]); key("right"); time.sleep(.1); key("right"); settle(); key("spc"); hears("Space selects, and it says so", "pressed")
        key("alt", "l"); settle(); key("ctrl", "a"); key("backspace"); hears("a label that can't be one: why", "A label has 1 to 18 characters, without line breaks or direction marks."); text("x"); settle()
        key("alt", "m"); hears("Move: how, and the button that moves", HOW, "Button 3, x, Ctrl+Shift+T"); key("left"); hears("each place on the way, and what is there", "Row 1, column 2. “Next tab” is there."); key("left"); hears("the next one", "Row 1, column 1. “New tab” is there."); key("ret")
        hears("Enter: where it went, and the button in its new place", "Moved to row 1, column 1.", "Button 1, x, Ctrl+Shift+T"); key("alt", "m"); settle(); key("down"); settle(); key("esc"); hears("Escape: that it didn't move", "Not moved."); key("right"); settle(); key("spc"); settle(); key("alt", "r"); hears("Remove: what was removed", "“Next tab” was removed. Its place is empty now.", "Empty place, row 1, column 2")
        key("spc"); hears("Space on the empty place: the new button and what it does", "Shortcut, Ctrl+B"); key("alt", "u"); hears("Undo: that it was taken back", "The last change was taken back."); key("esc"); hears("Escape with changes: the question is read out, and the answer that keeps them", "Discard your changes?", "Keep editing", wait=1.8); key("tab"); key("ret"); settle()
    listen(part)
def reader2():
    """The same for the list of slates, files and media players."""
    def part(s):
        again(); settle(); key("alt", "n"); time.sleep(.2); key("shift", "tab"); hears("the list: the slate in use", "Browser"); key("down"); hears("another one in use", "Listening"); key("alt", "n"); time.sleep(.2); key("ctrl", "a"); type_("Browser"); hears("a name that is taken: so", "Another slate has this name."); key("ctrl", "a"); type_("Listening"); settle()
        key("alt", "x"); time.sleep(2.5); key("ctrl", "a"); type_(f"{PLACE}/said.json"); time.sleep(.5); key("ret"); hears("exported: so", copied("Listening"), wait=3); pick("text.json"); hears("a file that isn't a slate: so, and why", "That file isn't a slate that PointSlate can add. The file isn't complete, valid JSON. Your slates are as they were.", wait=1.8)
        pick("valid-browser.json"); hears("a slate from a file: its name, and that the name is taken", "Name", "A slate with this name already exists. Give this one another name to add it.", wait=1.8); key("esc"); time.sleep(.6); settle()
        key("alt", "n"); time.sleep(.2); to("Delete", most=10); settle(); key("spc"); hears("Delete: the question is read out", "Delete the slate “Listening”?", "Keep it", wait=1.8); key("tab"); key("ret"); hears("the last but one deleted: that, and why this one can't be", "“Listening” was deleted.", "This is the only slate, and there is always one.", wait=1.8)
        key("alt", "y"); hears("no media player: the keyboard starts on Cancel, and the window's line comes with it", "Media player", "Cancel", "No media player is open. Open one, and it will be listed here.", wait=1.8); p17.player("One"); hears("a player opens: what the window asks now", "Which player are the media buttons for?", wait=1.8)
        p17.player("Two"); settle(); key("shift", "tab"); settle(); key("spc"); settle(); key("alt", "u"); hears("taken: what the media buttons are for now", "Media buttons are for Two.", wait=1.8); key("esc"); settle()
        click(*s["tile"]); said_ = [piece for piece in heard(2) if piece != "<cut>"]; print(f"      a tap on the panel, which answered: {(log('^tap ') or ['nothing'])[-1]} Orca said: {' / '.join(said_) or 'nothing'}", flush=True)
    listen(part)

BOTTOM = {EDITOR: ["Close", "Quit PointSlate", "Restore previous save", "Save slate"], "Set up shortcuts": ["Enable shortcuts", "Not now"], "Media player": ["Cancel", "Use this player"], "Import a slate": ["Add slate", "Cancel"]}
TITLE = 26
def fits(window, screen):
    """Whether a window is on the screen whole: no larger than the room above the taskbar and below its own title, with the buttons at its bottom inside it. Returns that, and its size."""
    ps = parts_(window); frame = next((p for p in ps if p["role"] in WINDOWS and p["name"] == window), None)
    if not frame: return False, ("not open", "")
    low = [p for p in ps if p["role"] == "button" and p["name"] in BOTTOM[window]]; inside_ = all(0 <= p["x"] and p["x"] + p["w"] <= frame["w"] and 0 <= p["y"] and p["y"] + p["h"] <= frame["h"] for p in low)
    return frame["w"] <= screen[0] and frame["h"] <= screen[1] - p11_bar() - TITLE and inside_ and sorted(p["name"] for p in low) == BOTTOM[window], (frame["w"], frame["h"])
def p11_bar(): return 46
def each(by=1):
    """Opens PointSlate's ordinary windows one after the other, without the pointer, and closes each after it was looked at."""
    again(); act(B[0]); time.sleep(.4); yield EDITOR
    key("alt", "y"); time.sleep(1.2); yield "Media player"
    key("esc"); time.sleep(.6); pick("valid-browser.json"); yield "Import a slate"
    key("esc"); time.sleep(.6); key("esc"); time.sleep(.8); (x, y), _, scale = p11.spot()[:3]; click(round(by * (x + scale * .81)), round(by * (y + scale * .62))); time.sleep(1.3); yield "Set up shortcuts"
    key("esc"); time.sleep(.8)
def ready():
    subprocess.run(["scp", "-q", *SSH[1:-1], os.path.join(os.path.dirname(__file__), "fake_player.py"), f"{HOST}:ps/"], check=True); p17.stop(); make()
def text_():
    """T17, increased type size: the windows follow the desktop's text size and stay on the screen whole. The panel doesn't: the user makes it larger by its corners."""
    ready(); was = sh("gsettings get org.gnome.desktop.interface text-scaling-factor")
    try:
        s = new(); place_ = s["box"]; plain = Image.open(f"{OUT}/box.png").convert("RGB").crop(place_).tobytes(); ok("at the desktop's normal text size, PointSlate says so in its log", log("^settings")[-1:], ["settings: text at 100%, animations on"])
        for factor in (1.5, 2):
            sh(f"gsettings set org.gnome.desktop.interface text-scaling-factor {factor}"); time.sleep(1); s = new(); ok(f"text at {factor:.0%}: the setting arrives", log("^settings")[-1:], [f"settings: text at {factor * 100:.0f}%, animations on"])
            now = Image.open(f"{OUT}/box.png").convert("RGB").crop(place_).tobytes(); ok(f"text at {factor:.0%}: the panel is where it was and looks the same, dot for dot", (s["box"], sum(a != b for a, b in zip(now, plain))), (place_, 0)); p17.player("One"); p17.player("Two")
            for window_ in each(): good_, size = fits(window_, (W, H)); shot(f"{OUT}/p20a-text-{factor * 100:.0f}-{window_.split()[0].lower()}.png"); ok(f"text at {factor:.0%}: “{window_}” is on the screen whole, with its buttons ({size[0]} × {size[1]})", good_, True)
            p17.stop()
    finally: sh(f"gsettings set org.gnome.desktop.interface text-scaling-factor {was}"); p17.stop()
def small():
    """T17 on a small screen: at a display scale of 200% there is room for 640 by 400. Every window is on it whole, what doesn't fit above its buttons scrolls, and the keyboard brings into sight what it goes to."""
    ready()
    try:
        new(); p17.player("One"); p17.player("Two"); p11.kscreen(f"output.{p11.ONE}.scale.2"); time.sleep(1)
        for window_ in each(2): good_, size = fits(window_, (640, 400)); shot(f"{OUT}/p20a-small-{window_.split()[0].lower()}.png"); ok(f"640 × 400: “{window_}” is on the screen whole, with its buttons ({size[0]} × {size[1]})", good_, True)
        again(); time.sleep(.5)
        def seen_(name): ps = parts_(EDITOR); p = next((p for p in ps if p["name"] == name), None); low = min(q["y"] for q in ps if q["name"] in BOTTOM[EDITOR]); return bool(p) and 0 <= p["y"] and p["y"] + p["h"] <= low
        before = seen_("Media player…"); there_ = to("Media player…"); time.sleep(.5); shot(f"{OUT}/p20a-small-scrolled.png"); ok("a button that was out of sight comes into sight when Tab gets to it", (before, there_, seen_("Media player…")), (False, True, True)); key("esc"); time.sleep(.8)
    finally: p11.one_screen(); p17.stop()

def rules():
    """The style sheet's rules: what each selector sets."""
    out = {}
    for selectors, body in re.findall(r"([^{}]+)\{([^}]*)\}", re.sub(r"/\*.*?\*/", "", open(CSS).read(), flags=re.S)):
        for selector in selectors.split(","): out.setdefault(" ".join(selector.split()), {}).update({k.strip(): v.strip() for k, v in (d.split(":", 1) for d in body.split(";") if ":" in d)})
    return out
def lum(color):
    if isinstance(color, str): color = tuple(int(color.lstrip("#")[i:i + 2], 16) for i in (0, 2, 4))
    return sum(k * (c / 12.92 if c <= .03928 else ((c + .055) / 1.055) ** 2.4) for k, c in zip((.2126, .7152, .0722), (v / 255 for v in color)))
def ratio(a, b): return round((max(lum(a), lum(b)) + .05) / (min(lum(a), lum(b)) + .05), 2)
def contrast():
    """T17, contrast, and status without color: every text on the panel stands out from what it is on by 4.5 to 1 or more, and every line that says something by 3 to 1. What the user chooses otherwise is up to the user."""
    css = rules(); col = lambda selector, what: re.search(r"#[0-9a-fA-F]{6}", css[selector][what]).group(0); slate_ = col(".slate .backdrop", "background"); white = col(".slate", "color"); dark_ = col(".tile", "color")
    texts = {"the panel's own text": (white, slate_), "a blank slate's text": (col(".slate .blank", "color"), slate_), "a message": (col(".beside", "color"), col(".beside", "background")), "a slate tile": (col(".tile.color-slate", "color"), col(".tile.color-slate .fill", "background")), "a slate tile, dimmed": (col(".tile.color-slate.off", "color"), col(".tile.color-slate.off .fill", "background"))}
    for name in ("mint", "sky", "lilac", "amber", "rose"): texts[f"a {name} tile"] = (dark_, col(f".tile.color-{name} .fill", "background")); texts[f"a {name} tile, dimmed"] = (dark_, col(f".tile.color-{name}.off .fill", "background"))
    lines = {"the ring around a pressed tile": col(".tile.pressed", "outline"), "the ring around the draft's button that has the keyboard": col(".slate button.pick:focus-visible", "outline"), "the dashes around an empty place of the draft": col(".slate button.pick .free", "outline"), "the ring around the selected one": col(".slate button.pick:checked .tile", "outline"), "the dashes around the place a button would move to": col(".slate button.pick.target .tile", "outline")}
    low = {name: ratio(*pair) for name, pair in texts.items()}; ok("every text on the panel: 4.5 to 1 or more", {name: r for name, r in low.items() if r < 4.5}, {}); edges = {name: ratio(color, slate_) for name, color in lines.items()}; ok("every line that says something: 3 to 1 or more against the panel", {name: r for name, r in edges.items() if r < 3}, {})
    print(f"      texts, lowest first: {', '.join(f'{name} {r}' for name, r in sorted(low.items(), key=lambda kv: kv[1])[:4])}\n      lines: {', '.join(f'{name} {r}' for name, r in sorted(edges.items(), key=lambda kv: kv[1]))}")
    s = new(); move(400, 200); time.sleep(.3); px = Image.open(shot(f"{OUT}/p20a-grey.png")).convert("L").load()
    def dashes(tile): x, y = s[tile]; row = [px[v, y - 45] > 100 for v in range(x - 50, x + 50)]; return sum(a != b for a, b in zip(row, row[1:]))
    ok("in grey, the tile that has no player has dashes around it, and one that can act has none; it says why in words", (dashes("play") >= 6, dashes("new"), [n for n in tiles() if n.startswith("Play")]), (True, 0, ["Play / pause, No player"]))

def told():
    """What the desktop tells GTK programs about animations, through the portal that a sandboxed program asks."""
    return sh("gdbus call --session --dest org.freedesktop.portal.Desktop --object-path /org/freedesktop/portal/desktop --method org.freedesktop.portal.Settings.ReadOne org.gnome.desktop.interface enable-animations")
def motion():
    """T17, reduced motion: PointSlate moves nothing by itself, and what GTK animates in its windows follows the desktop's setting."""
    css = open(CSS).read(); code = "".join(open(os.path.join(root, name)).read() for root, _, names_ in os.walk(SRC) for name in names_ if name.endswith(".rs"))
    ok("the style sheet has no transition and no animation", [word for word in ("transition", "animation", "@keyframes") if word in css], [])
    ok("and the code has nothing that moves by itself", [word for word in ("Revealer", "Spinner", "add_tick_callback", "TransitionType", "ProgressBar", "adw::") if word in code], [])
    was = sh("kreadconfig6 --file kdeglobals --group KDE --key AnimationDurationFactor")
    try:
        sh("kwriteconfig6 --file kdeglobals --group KDE --key AnimationDurationFactor --notify 0"); time.sleep(3); new()
        ok("with the desktop's animations switched off, GTK's are off in PointSlate", log("^settings")[-1:], ["settings: text at 100%, animations off"])
        print("      what the desktop tells apps then: " + sh("gdbus call --session --dest org.freedesktop.portal.Desktop --object-path /org/freedesktop/portal/desktop --method org.freedesktop.portal.Settings.ReadOne org.freedesktop.appearance reduced-motion"))
    finally:
        back = "kwriteconfig6 --file kdeglobals --group KDE --key AnimationDurationFactor --notify " + (was or "--delete"); sh(back); time.sleep(3)
        # From the desktop's setting to what GTK programs are told is the desktop's own way, and it misses a change now and then: once in about ten runs here, it left
        # them told "off" for good. Then the setting is written out once, as the desktop's own settings window writes it, and put back again.
        for _ in range(3):
            if "true" in told(): break
            sh("kwriteconfig6 --file kdeglobals --group KDE --key AnimationDurationFactor --notify 1"); time.sleep(3); sh(back); time.sleep(3)
    new(); ok("and on again when the desktop's are: the desktop tells programs so, and PointSlate has it from there", (told(), log("^settings")[-1:]), ("(<true>,)", ["settings: text at 100%, animations on"]))

def touch():
    """T17, touch: a button of the draft is selected, moved, colored and removed with one finger, tap by tap. Nothing is dragged, and the pointer isn't used."""
    plug(); s = new(); again(); box = p14.draft_box(); at = lambda n: tuple(round(v) for v in p14.cell(box, n)); dx = [0, 0]
    def on(name, role="toggle button"): p = next(p for p in parts_(EDITOR) if p["name"] == name and p["role"] == role); tap((round(p["x"] + p["w"] / 2 + dx[0]), round(p["y"] + p["h"] / 2 + dx[1]))); time.sleep(.7)
    tap(at(2)); time.sleep(.7); ok("a tap on a button of the draft selects it", "Button 3" in names(), True); dx[:] = outside(); on("Rose"); ok("a tap on a color", [p["name"] for p in parts_(EDITOR) if p["marked"] and p["name"] in SWATCHES], ["Rose"])
    p = min((p for p in parts_(EDITOR) if p["name"] == "Move"), key=lambda p: p["y"]); tap((round(p["x"] + p["w"] / 2 + dx[0]), round(p["y"] + p["h"] / 2 + dx[1]))); time.sleep(.7); ok("a tap on Move says how", said(HOW), True); tap(at(0)); time.sleep(.7); ok("and a tap on a place puts it there: it swaps with New tab", p14.first_six(p14.places()), ["Reopen tab", "Next tab", "New tab", "Find", "Address", "Play / pause"])
    tap(at(1)); time.sleep(.7); on("Remove", "button"); ok("a tap on another button and on Remove takes it away", p14.short(p14.places())[1], "-"); tap(at(1)); time.sleep(.7); ok("a tap on the empty place adds one", p14.places()[1], "Button 2, Shortcut, Ctrl+B"); on("Undo", "button"); ok("Undo", p14.short(p14.places())[1], "-"); shot(f"{OUT}/p20a-3-touch.png")
    key("alt", "s"); time.sleep(.8); key("esc"); time.sleep(.8); ok("saved", [b["slot"] for b in file()["panels"][0]["buttons"] if b["label"] == "Reopen tab"], [0]); tap(s["find"]); time.sleep(.9); ok("and the panel itself answers a finger", [line.split(":")[0] for line in tapped()], ["tap 1 by=Touch"]); key("esc")

def still():
    """T17, the live surface remains non-focusing: nothing on the panel takes the keyboard, whatever is pressed on it, and keys never get to it."""
    s = new(access=True); ps = parts_("PointSlate"); ok("nothing on the panel can have the keyboard, and nothing has it", ([p["name"] for p in ps if p["focusable"]], focused(), len(ps)), ([], "nothing", 7)); losses = recv()["losses"]; keys(); click(*s["new"]); time.sleep(.6); click(*s["tile"]); time.sleep(.6)
    ok("taps go out as shortcuts, to the window that has the keyboard", keys(), chord("Control_L", "t") + CTRL_L); click(*s["edge"]); click(*s["gap"]); click(*s["play"]); time.sleep(.5); key("x"); time.sleep(.3); ok("after presses between the tiles too, a key goes to that window, which never lost the keyboard", (keys(), recv()["losses"] - losses), (["down x", "up x"], 0))
    for k in ("tab", "spc", "ret", "esc"): key(k)
    time.sleep(6); ok("Tab, Space, Enter and Escape go there too, and do nothing to the panel", (len(keys()), frames()), (8, ["PointSlate"])); again(); opened = frames(); key("esc"); time.sleep(.8); keys(); key("y"); time.sleep(.3); ok("the editing window takes the keyboard. Closed with Escape, the keyboard is back where it was", (opened, frames(), keys()), (["PointSlate", EDITOR], ["PointSlate"], ["down y", "up y"]))

def sizes():
    """T17, target sizes: every button on the panel is at least 48 by 48, also when the panel is as small as it gets. In the windows, what PointSlate draws itself has its sizes, and the rest is as large as the desktop's theme makes it."""
    ready(); s = new()
    for scale in (70, 100, 200):
        p11.place(100, 60, scale); tile = 130 * spot()[2] / 100, 92 * spot()[2] / 100; print(f"      at {spot()[2]}%: {tile[0]:.0f} × {tile[1]:.0f}", flush=True); ok(f"{scale}%: the panel's buttons are at least 48 by 48", min(tile) >= 48, True)
    p17.player("One"); p17.player("Two"); found = {}
    def kind(p):
        if p["role"] == "toggle button" and p["name"] in SWATCHES: return "a color"
        if p["role"] == "toggle button" and p["name"] in GLYPHS: return "an icon"
        if p["role"] == "toggle button" and p["name"].startswith(("Button ", "Empty place")): return "a button of the draft"
        return {"radio button": "a row of a list", "check box": "a check box", "text": "a text field", "combo box": "a list to open", "toggle button": "a button", "button": "a button"}[p["role"]]
    for window_ in each():
        for p in parts_(window_):
            if p["role"] not in WINDOWS and p["focusable"] and p["w"] and p["h"]: found.setdefault(kind(p), []).append((p["w"], p["h"], p["name"]))
    least = {k: (min(w for w, *_ in v), min(h for _, h, _ in v)) for k, v in found.items()}; p17.stop(); print("      in the windows, the smallest of each kind: " + ", ".join(f"{k} {w} × {h}" for k, (w, h) in sorted(least.items())), flush=True)
    ok("what PointSlate draws itself: colors 30 and icons 34 or more, and rows of a list 32 high or more", (min(least["a color"]) >= 30, min(least["an icon"]) >= 34, least["a row of a list"][1] >= 32), (True, True, True)); ok("nothing that takes the keyboard is smaller than 24 by 24", {k: [n for *_, n in found[k]][:4] for k, v in least.items() if min(v) < 24}, {})

def swatches(name):
    """How much each color to choose in the editor stands out from the window around it: its edge, or itself if that is more. Opens the editor and closes it."""
    again(); act(B[0]); time.sleep(.4); dx, dy = outside(); rgb = Image.open(shot(f"{OUT}/p20a-{name}-editor.png")).convert("RGB"); px = rgb.load()
    at = {p["name"]: (round(p["x"] + p["w"] / 2 + dx), round(p["y"] + p["h"] / 2 + dy)) for p in parts_(EDITOR) if p["name"] in SWATCHES and p["role"] == "toggle button"}
    # The window itself is the color that there is most of around them.
    xs, ys = [x for x, _ in at.values()], [y for _, y in at.values()]; ground = max(rgb.crop((min(xs) - 40, min(ys) - 30, max(xs) + 40, max(ys) + 30)).getcolors(100000))[1]
    # The edge is a ring two dots wide, at 15 to 17 from the middle. The strongest dot of it counts: where a ring bends, its dots are softened.
    out = {name: max(ratio(px[x + a, y + b], ground) for a in range(-18, 19) for b in range(-18, 19) if 14.5 <= (a * a + b * b) ** .5 <= 17.5) for name, (x, y) in at.items()}
    key("esc"); time.sleep(.8); return out
def scheme(name):
    """T17, other colors: with the desktop's light or dark colors, every color to choose and what is written stands out from the window, and the panel has its own colors as before."""
    was = re.search(r"\* (\S+) \(current", sh("plasma-apply-colorscheme --list-schemes")).group(1)
    try:
        if was != name: sh(f"plasma-apply-colorscheme {name}"); time.sleep(4)
        s = new(); ok(f"{name}: the panel is in its place in its own colors", (s["box"], bool(spot())), ((830, 506, 1264, 728), True)); found = swatches(name.lower()); ok("every color to choose stands out by 3 to 1 or more", {k: v for k, v in found.items() if v < 3}, {}); print(f"      {found}")
        again(); rgb = Image.open(shot(f"{OUT}/p20a-{name}-list.png")).convert("RGB").crop((70, 80, 310, 500)); colors = sorted(rgb.getcolors(200000), reverse=True); ground = colors[0][1]
        # What is written is the color that stands out most, of those that there is more of than a dot here and there.
        strong = max(ratio(color, ground) for count, color in colors if count >= 50); ok("the window follows the desktop, and what is written in it stands out by 4.5 to 1 or more", (lum(ground) < .2, strong >= 4.5), ("Dark" in name, True)); print(f"      its ground {'#%02x%02x%02x' % ground}, and what is written in it stands out by {strong} to 1"); key("esc"); time.sleep(.8)
    finally:
        if was != name: sh(f"plasma-apply-colorscheme {was}"); time.sleep(4)

parts = {"keys": keys_, "lists": lists, "order": order, "order2": order2, "icons": icons_, "reader": reader, "reader2": reader2, "text": text_, "small": small, "contrast": contrast, "motion": motion, "touch": touch, "still": still, "sizes": sizes, "dark": lambda: scheme("BreezeDark"), "light": lambda: scheme("BreezeLight")}
if __name__ == "__main__":
    try: run(parts, sys.argv[1:])
    finally: sh(f"pkill -x pointslate; rm -rf {CONFIG} {PLACE} {FILES}")
