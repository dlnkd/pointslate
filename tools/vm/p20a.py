"""The P20a checks, with T17: editing without the pointer and without dragging, what a screen reader says, large text, small screens,
contrast, motion, touch and the sizes of what is pressed (see drive.py).
Usage: p20a.py [keys|order|reader|text|small|contrast|motion|touch|still|sizes|dark|plain]...

"reader" needs Orca in the VM, and reads what it would say from its log. "touch" adds a touchscreen to the VM.
"text", "small", "motion" and "dark" change settings of the VM's desktop, and put them back. "plain" needs the build without a package.
"""
import sys

import drive
import p10
import p11
import p14
import p17
from p19 import *

CSS = os.path.join(os.path.dirname(__file__), "../../crates/pointslate-app/src/style.css")
SRC = os.path.join(os.path.dirname(__file__), "../../crates/pointslate-app/src")
B, EDGE, HOW = p14.B, p14.EDGE, p14.HOW
PANEL_WINDOW = ["Top left", "Top right", "Bottom left", "Bottom right", "Compact", "Standard", "Large", "Reset placement", "Edit panel…", "Panels…", "Media player…", "Collapse", "Quit PointSlate", "Close"]
SWATCHES, GLYPHS = list(COLORS), ICONS
RATIONALE = ("To press shortcuts for you, PointSlate needs your desktop's permission to use the keyboard. Your desktop will ask you next. It only asks for the keyboard, even if your desktop's question sounds like more. "
             "It doesn't ask to see your screen or what you type. The permission ends when you quit. A shortcut goes to the window that has the keyboard, usually the one you clicked last.")
BROWSER_SAYS = "Its buttons: “New tab” sends Ctrl+T; “Next tab” sends Ctrl+Tab; “Reopen tab” sends Ctrl+Shift+T; “Find” sends Ctrl+F; “Address” sends Ctrl+L; “Play / pause” asks a media player to play or pause."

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
def again(): sh(RUN); time.sleep(1.6)
def new(access=False):
    """The panel as it starts, with nothing saved, and with one keyboard layout: with a second one left over from another check, Alt with a letter doesn't reach a window's buttons."""
    layouts("us"); return begin(access=access)
def tapped(): return log("^tap ")

def keys_():
    """T17, keyboard-only editing: from the panel as it starts to another panel that is saved, renamed, exported and added again from its file, and to a media player chosen, without the pointer and without dragging."""
    sh(f"rm -rf {PLACE}; mkdir -p {PLACE}"); subprocess.run(["scp", "-q", *SSH[1:-1], os.path.join(os.path.dirname(__file__), "fake_player.py"), f"{HOST}:ps/"], check=True); p17.stop()
    new(access=False); move(400, 200); time.sleep(.3)
    # From here on, only keys. The panel is started again as from the desktop's menu: the panel itself never has the keyboard.
    again(); ok("starting PointSlate again opens the panel's window, with the keyboard in it", (frames(), focused()), (["PointSlate", "Panel"], "toggle button|Top left"))
    key("alt", "e"); time.sleep(1.5); ok("Alt+E there: the editor, with the keyboard on the first button of the draft. The other window has gone", (frames(), focused()), (["PointSlate", "Edit panel"], "toggle button|" + B[0]))
    ok("Tab goes on to the third button", to(B[2]), True); key("spc"); time.sleep(.4); ok("Space selects it", ("Button 3" in names(), focused()), (True, "toggle button|" + B[2]))
    preset("Bookmark"); after = focused(); label("again"); ok("an action from the list, with the keyboard back on the list's button afterwards, and a label typed", ("Button 3, again, Ctrl+D" in p14.places(), after), (True, "toggle button|Action"))
    key("alt", "h"); time.sleep(.3); letter(10); ok("Shift and another key for the shortcut, with the keyboard on that list's button afterwards", ("Button 3, again, Ctrl+Shift+K" in p14.places(), said("Sends Ctrl+Shift+K to the window with the keyboard."), focused()), (True, True, "toggle button|Shortcut"))
    ok("Tab to a color, and Space", to("Rose"), True); key("spc"); time.sleep(.3); ok("Tab to an icon, and Space", to("Star"), True); key("spc"); time.sleep(.3)
    ok("both are marked", [p["name"] for p in parts_("Edit panel") if p["marked"] and p["name"] in SWATCHES + GLYPHS], ["Rose", "Star"])
    key("alt", "w"); time.sleep(.5); ok("Wide at the right edge is refused, and says what to do. The keyboard stays where it was", (said(EDGE), focused()), (True, "toggle button|Star"))
    key("alt", "m"); time.sleep(.5); ok("Move: it says how, and the keyboard is on the button that moves", (said(HOW), focused()), (True, "toggle button|Button 3, again, Ctrl+Shift+K"))
    key("left"); key("left"); time.sleep(.3); shot(f"{OUT}/p20a-1-moving.png"); key("ret"); time.sleep(.8)
    ok("left, left, Enter: it swaps with New tab, and the keyboard went with it", (p14.short(p14.places()), focused()), (["again", "Next tab", "New tab", "Find", "Address", "Play / pause"], "toggle button|Button 1, again, Ctrl+Shift+K"))
    ok("Tab to Next tab", to("Button 2, Next tab, Ctrl+Tab"), True); key("spc"); time.sleep(.3); ok("Tab to Remove", to("Remove"), True); key("spc"); time.sleep(.8)
    ok("Space on Remove: the place is empty, and the keyboard is on it, though the button that had it is off now", (p14.short(p14.places()), focused()), (["again", "-", "New tab", "Find", "Address", "Play / pause"], "toggle button|Empty place, row 1, column 2"))
    key("spc"); time.sleep(.4); key("alt", "d"); time.sleep(.9); ok("Space selects the empty place, and Alt+D adds a button there", (p14.places()[1], focused()), ("Button 2, Shortcut, Ctrl+B", "toggle button|Button 2, Shortcut, Ctrl+B"))
    key("alt", "u"); time.sleep(.6); ok("Alt+U takes that back, and the keyboard is still somewhere", (p14.short(p14.places())[1], focused()), ("-", "toggle button|Empty place, row 1, column 2"))
    key("spc"); time.sleep(.4); preset("Copy"); ok("an action for the empty place makes a button of it", p14.places()[1], "Button 2, Copy, Ctrl+C")
    key("alt", "r"); time.sleep(.8); ok("Alt+R from the list of actions, which is off afterwards: the keyboard goes to the place that is empty now", (p14.short(p14.places())[1], focused()), ("-", "toggle button|Empty place, row 1, column 2"))
    ok("Shift+Tab goes back to the first button", to("Button 1, again, Ctrl+Shift+K", back=True), True); key("spc"); time.sleep(.3); key("alt", "w"); time.sleep(.6)
    ok("now it can be wide, and its name says that it is", (p14.short(p14.places()), p14.places()[0]), (["again", "New tab", "Find", "Address", "Play / pause"], "Button 1, again, Ctrl+Shift+K, wide")); shot(f"{OUT}/p20a-2-keys.png")
    key("alt", "m"); time.sleep(.4); key("right"); key("ret"); time.sleep(.8)
    ok("Move, right, Enter: it can't go where New tab is, says why, and the keyboard is still on it", (said(p14.in_the_way("New tab")), p14.short(p14.places()), focused()), (True, ["again", "New tab", "Find", "Address", "Play / pause"], "toggle button|Button 1, again, Ctrl+Shift+K, wide"))
    key("alt", "m"); time.sleep(.4); ok("Tab from the draft with Move on", to("Move"), True); key("esc"); time.sleep(.6)
    ok("Escape ends the move from there too, and doesn't close the editor", (said(HOW), frames(), [p["marked"] for p in parts_("Edit panel") if p["name"] == "Move"]), (False, ["PointSlate", "Edit panel"], [False]))
    key("alt", "m"); time.sleep(.4); ok("Move again, and Tab on to the window's own Cancel", to("Cancel"), True); key("esc"); time.sleep(.6)
    ok("Escape ends the move from there as well, before it closes anything", (said(HOW), frames(), [p["marked"] for p in parts_("Edit panel") if p["name"] == "Move"]), (False, ["PointSlate", "Edit panel"], [False]))
    key("alt", "s"); time.sleep(1.2)
    ok("Alt+S saves, and the editor is gone", (log("^layout")[-1:], frames()), (["layout: 0x2 restore [rose star Ctrl+Shift+K] | 2x1 new [mint plus Ctrl+T] | 3x1 find [slate search Ctrl+F] | 4x1 address [slate globe Ctrl+L] | 5x1 toggle [amber play play_pause]"], ["PointSlate"]))
    # The list of panels.
    again(); key("alt", "p"); time.sleep(1.5); ok("Alt+P in the panel's window: the list, with the keyboard on the panel in use", (frames(), focused()), (["PointSlate", "Panels"], "radio button|Browser"))
    key("down"); time.sleep(.9); one = kept()[1]; key("up"); time.sleep(.9); ok("down and up: the other panel is in use, and then this one again", (one, kept()[1]), (1, 0))
    key("alt", "n"); time.sleep(.3); key("ctrl", "a"); type_("Mien"); key("ret"); time.sleep(.9); ok("a name typed, and Enter", kept()[2], ["Mien", "Listening"])
    key("ctrl", "a"); type_("Mine"); ok("another name, and Tab to Rename", to("Rename"), True); key("spc"); time.sleep(.9)
    ok("Space on Rename: renamed, and the keyboard is on the list, though Rename is off now", (kept()[2], focused()), (["Mine", "Listening"], "radio button|Mine"))
    key("alt", "d"); time.sleep(.9); ok("Alt+D: a copy next to it, which is in use", (kept()[1:], focused() != "nothing"), ((1, ["Mine", "Mine 2", "Listening"]), True))
    key("alt", "e"); time.sleep(1); ok("Alt+E asks, with the keyboard on the answer that keeps it", focused(), "button|Keep it"); key("tab"); key("ret"); time.sleep(1.2)
    ok("Tab and Enter: deleted, and the keyboard is back in the list's window", (kept()[1:], focused() != "nothing", frames()), ((0, ["Mine", "Listening"]), True, ["PointSlate", "Panels"]))
    key("alt", "x"); time.sleep(2.5); key("ctrl", "a"); type_(f"{PLACE}/mine.json"); time.sleep(.5); key("ret"); time.sleep(2.5)
    ok("Alt+X, and a name typed in the desktop's window: the panel in use is in that file", (there(), said(copied("Mine"))), (["mine.json"], True))
    key("alt", "i"); time.sleep(2.5); type_(f"{PLACE}/mine.json"); time.sleep(.5); key("ret"); time.sleep(2.4)
    ok("Alt+I, and the file's name typed: what is in it, with the keyboard in the name, which is taken", (frames(), focused(), review()["add"]), (["PointSlate", "Panels", "Import a panel"], "text|Name", [False]))
    key("ctrl", "a"); type_("Theirs"); time.sleep(.5); key("alt", "a"); time.sleep(1.2); ok("another name, and Alt+A adds it", (kept()[1:], frames()), ((2, ["Mine", "Listening", "Theirs"]), ["PointSlate", "Panels"]))
    key("esc"); time.sleep(.8); ok("Escape closes the list", frames(), ["PointSlate"])
    # A media player for the panel's media buttons.
    p17.player("One"); p17.player("Two"); again(); key("alt", "m"); time.sleep(1.2)
    ok("Alt+M in the panel's window asks which player, with the keyboard on the first one", (p17.chooser()[1:], focused()), ((["One", "Two"], [], [False]), "radio button|One"))
    key("down"); time.sleep(.4); key("alt", "u"); time.sleep(1); ok("down marks the second one, and Alt+U takes it", (frames(), said("Media buttons are for Two.")), (["PointSlate", "Panel"], True))
    key("esc"); time.sleep(.8); ok("Escape closes the panel's window, too", frames(), ["PointSlate"]); p17.stop()
    ok("in all of this, nothing on the panel was pressed", tapped(), [])

def outside():
    """How far the editor's window is from the corner of the screen, for everything in it but the draft: from the mint color to choose, which a picture finds, while a button is selected. Takes that picture.
    For what is in the draft, and on the panel, GTK tells a screen reader places that are 12 pixels too far up and left: it leaves out the padding of the box around them. So the draft has a measure of its own."""
    box = p14.draft_box(); px = Image.open(f"{OUT}/p14.png").convert("RGB").load(); mint = (0x9c, 0xea, 0xcd)
    at = [(x, y) for y in range(box[1], min(H, box[3] + 200)) for x in range(box[2] + 40, min(W, box[2] + 460)) if px[x, y] == mint]
    part = next(p for p in parts_("Edit panel") if p["name"] == "Mint" and p["role"] == "toggle button")
    return (min(x for x, _ in at) + max(x for x, _ in at)) / 2 - (part["x"] + part["w"] / 2), (min(y for _, y in at) + max(y for _, y in at)) / 2 - (part["y"] + part["h"] / 2)
def turns(got, want):
    """Whether one round with Tab is this, wherever it began."""
    return got if not (got and got[0] in want) or got != want[want.index(got[0]):] + want[:want.index(got[0])] else "this round"
def order():
    """T17, focus order: in every window Tab goes through what can be used in the order it is read, Shift+Tab goes back the same way, and the keyboard starts where it does no harm. The draft shows where it is."""
    subprocess.run(["scp", "-q", *SSH[1:-1], os.path.join(os.path.dirname(__file__), "fake_player.py"), f"{HOST}:ps/"], check=True); p17.stop(); make()
    s = new(access=False); again(); ok("the panel's window: place, the two other windows, media, and what ends it", (focused(), turns(around(), PANEL_WINDOW)), ("toggle button|Top left", "this round"))
    back = [focused().split("|", 1)[1]]
    for _ in PANEL_WINDOW[1:]: key("shift", "tab"); time.sleep(.2); back.append(focused().split("|", 1)[1])
    ok("Shift+Tab goes the other way round", back, PANEL_WINDOW[:1] + PANEL_WINDOW[:0:-1])
    key("alt", "e"); time.sleep(1.5); ok("the editor, with nothing selected: the draft's buttons, and Cancel", turns(around(), B + ["Cancel"]), "this round")
    way = []
    for k in ("right", "down", "left", "up"): key(k); time.sleep(.25); way.append(focused().split("|", 1)[1])
    ok("in the draft the arrow keys go to the button on that side", way, [B[1], B[4], B[3], B[0]])
    key("spc"); time.sleep(.3); to("Rose"); key("spc"); time.sleep(.4)
    whole = B + ["Move", "Wide", "Remove", "Undo", "Label", "Action", "Shift +", "Shortcut"] + SWATCHES + GLYPHS + ["Cancel", "Save panel"]
    ok("with a button selected and changed: the draft, what is done to the button as a whole, its fields from top to bottom, and the window's buttons", turns(around(), whole), "this round")
    to(B[1]); time.sleep(.3); box = p14.draft_box(); x, y = p14.cell(box, 1); px = Image.open(f"{OUT}/p14.png").convert("RGB").load(); ring = (0xb3, 0xd9, 0xfe)
    ok("the draft's button that has the keyboard has a ring around it, and the one before it has none", ([ring in [px[x - 50 - d, y] for d in range(2, 8)], ring in [px[x - 106 - 50 - d, y] for d in range(2, 8)]]), [True, False])
    key("esc"); time.sleep(1); ok("Escape asks about the change, with the keyboard on the answer that keeps it", (focused(), turns(around(), ["Keep editing", "Discard"])), ("button|Keep editing", "this round"))
    key("tab"); key("ret"); time.sleep(1); ok("Discard closes the editor", frames(), ["PointSlate"])
    again(); key("alt", "p"); time.sleep(1.5)
    ok("the list of panels: the list, the name, what is done with a panel, and Close", (focused(), turns(around(), ["Browser", "Name", "Duplicate", "Delete", "Export…", "Add Browser", "Add Listening", "Import…", "Close"])), ("radio button|Browser", "this round"))
    key("alt", "e"); time.sleep(1); ok("its question starts on the answer that keeps the panel", (focused(), turns(around(), ["Keep it", "Delete it"])), ("button|Keep it", "this round")); key("esc"); time.sleep(.8)
    pick("valid-browser.json"); ok("a panel from a file, under a name that is taken: the name, and Cancel", (focused(), turns(around(), ["Name", "Cancel"])), ("text|Name", "this round"))
    rename("Other"); ok("with a name that is free, Add panel comes last", turns(around(), ["Name", "Cancel", "Add panel"]), "this round"); key("esc"); time.sleep(.8); ok("Escape closes it without adding", (frames(), window()["panels"]), (["PointSlate", "Panels"], ["Browser", "Listening"]))
    key("esc"); time.sleep(.8); again(); key("alt", "m"); time.sleep(1.2)
    ok("the media players, with none open: the keyboard starts on Cancel, which is all there is to press", (focused(), around()), ("button|Cancel", ["Cancel"]))
    p17.player("One"); p17.player("Two"); key("shift", "tab"); time.sleep(.3)
    ok("when players open, Shift+Tab gets to them: each of them while none is chosen, and Cancel", (focused(), turns(around(), ["One", "Two", "Cancel"])), ("radio button|Two", "this round")); key("up"); time.sleep(.3); key("esc"); time.sleep(.6); key("alt", "m"); time.sleep(1.2)
    key("down"); time.sleep(.4); ok("with one marked: that one, Cancel, and the button that takes it", turns(around(), ["Two", "Cancel", "Use this player"]), "this round")
    key("esc"); time.sleep(.6); key("esc"); time.sleep(.8); p17.stop(); click(*s["status"]); time.sleep(1.3)
    ok("the window before the desktop's question starts on Not now", (focused(), turns(around(), ["Not now", "Enable shortcuts"])), ("button|Not now", "this round")); key("esc"); time.sleep(.8); ok("and Escape is Not now", (frames(), log("^access")), (["PointSlate"], []))

def orca(on):
    """Starts Orca with a log of what it says, or stops it. Its speech service doesn't end by itself when Orca is stopped, and the next Orca would wait for it."""
    sh('pkill -f "bin/[o]rca"; sleep 1; pkill -9 -x speech-dispatch; pkill -9 -f "^/usr/bin/speech-dispatche[r]"; sleep .5; rm -rf $XDG_RUNTIME_DIR/speech-dispatche?')
    if on: sh('export XDG_SESSION_TYPE=wayland; rm -f /tmp/orca.log; (setsid nohup orca --replace --debug-file /tmp/orca.log > /tmp/orca.out 2>&1 < /dev/null &); sleep 9')
SPEECH = """import re, sys
data = open('/tmp/orca.log', 'rb').read()
for m in re.finditer(r"SPEECH OUTPUT: '(.*?)'\\{'established'|(PRESENTATION MANAGER: Interrupting presentation)", data[int(sys.argv[1]):].decode('utf-8', 'replace'), re.S): print('<cut>' if m.group(2) else ' '.join(m.group(1).split()))
print(len(data))"""
heard_to = 0
def heard(wait=1.3):
    """What Orca has said since the last call, one piece after the other. "<cut>" is where it stopped what it was saying, as it does for a key that is pressed."""
    global heard_to
    time.sleep(wait); out = py(SPEECH, str(heard_to)).splitlines(); heard_to = int(out[-1]); return out[:-1]
def says(name, *wanted, wait=1.3):
    """Passes if Orca said all of these since the last call, and stopped none of them for what came after it: the reading of where the keyboard went, for one."""
    got = heard(wait); missing = [w for w in wanted if not any(w in piece for piece in got)]
    cut = [w for w in wanted if w not in missing and "<cut>" in got[max(n for n, piece in enumerate(got) if w in piece):]]
    # What it said, step by step, for whoever wants to read it.
    open(f"{OUT}/p20a-orca.txt", "a").write(f"{name}\n    {' / '.join(piece for piece in got if piece != '<cut>')}\n")
    ok(name, (missing or cut) and (missing, cut, " / ".join(got)), [])
DENIED = "Keyboard access is off. To use the shortcuts, try again and allow it when your desktop asks. You can still edit and preview this panel."
DAMAGED = "The file with your saved panel is damaged. This is the panel that PointSlate starts with. Save panel puts it in the file's place."
NO_NAME = "A name needs something to read, and only characters that can be shown."
def reader():
    """T17, a screen reader: what Orca says while PointSlate's windows are used with the keyboard. What is only shown, such as why something was refused, has to be said too, and Orca must not stop it for what it says next."""
    global heard_to
    if "orca" not in sh("command -v orca"): ok("Orca is in the VM", False, True); return
    ready(); sh(f"rm -rf {PLACE}; mkdir -p {PLACE}"); s = new(access=False); orca(True); heard_to = 0; open(f"{OUT}/p20a-orca.txt", "w").close()
    try:
        ok("Orca is on", "Screen reader on." in heard(.5), True)
        click(*s["status"]); says("the window before the desktop's question: all it says comes with the button that the keyboard starts on", "Set up shortcuts", "Not now", RATIONALE, wait=2)
        key("tab"); says("and with the button that agrees", "Enable shortcuts", RATIONALE); key("ret"); time.sleep(2.5); heard(.1); key("alt", "d")
        says("the desktop's No: the keyboard is back on the button that asked, and why there is no access comes with it", "Try again", DENIED, wait=2.5)
        key("ret"); got = heard(2.5); ok("Try again: PointSlate says nothing of its own while the desktop asks", [piece for piece in got if "To press shortcuts for you" in piece or "Keyboard access is off" in piece], [])
        key("alt", "d"); says("and after another No, the same again", "Try again", DENIED, wait=2.5); key("esc"); heard()
        again(); says("the panel's window: its name, and where the keyboard is", "Panel", "Corner", "Top left", wait=1.8)
        to("Edit panel…"); says("the way to the editor has a name and says what it is for", "Edit panel…", "Change the buttons of this panel"); key("alt", "e")
        says("the editor: its name, that this is a draft, and the first button with what it does", "Edit panel", "Draft of the panel", B[0], wait=1.8)
        key("tab"); key("tab"); heard(); key("spc"); ok("Space selects, and it says so", "pressed" in heard(), True)
        key("alt", "w"); says("Wide at the right edge, with the keyboard on the draft: why not, and it isn't stopped for the button that is read after it", EDGE, B[2])
        key("alt", "l"); heard(); key("ctrl", "a"); key("backspace"); says("a label that can't be one: why", "A label has 1 to 18 characters, without line breaks or direction marks."); text("x"); heard()
        key("alt", "w"); says("Wide again, from the label: why not", EDGE)
        key("alt", "m"); says("Move: how, and the button that moves", HOW, "Button 3, x, Ctrl+Shift+T"); key("left"); says("each place on the way, and what is there", "Row 1, column 2. “Next tab” is there.")
        key("left"); says("the next one", "Row 1, column 1. “New tab” is there."); key("ret")
        says("Enter: where it went, where the other one is now, and the button in its new place", "Moved to row 1, column 1. “New tab” is in row 1, column 3 now.", "Button 1, x, Ctrl+Shift+T")
        key("alt", "m"); heard(); key("down"); says("down", "Row 2, column 1. “Find” is there."); key("esc"); says("Escape: that it didn't move", "Not moved.")
        key("alt", "m"); heard(); key("ret"); says("Enter where it is: the same", "Not moved.")
        key("tab"); heard(); key("spc"); heard(); key("alt", "w"); says("another button made wide where there is no room: who is in the way", p14.taken("New tab"))
        key("alt", "r"); says("Remove: what was removed", "“Next tab” was removed. Its place is empty now.", "Empty place, row 1, column 2")
        key("shift", "tab"); heard(); key("spc"); heard(); key("alt", "w"); says("now the first one can be wide: so, and where", "It is wide now: row 1, columns 1 and 2."); key("alt", "m"); heard(); key("right")
        says("a wide button on its way: both of its places", "Row 1, columns 2 and 3. “New tab” is there."); key("ret"); says("where it can't go: why", p14.in_the_way("New tab"))
        to("Button 3, New tab, Ctrl+T"); says("a wide button says that it is, when the keyboard passes it", "Button 3, New tab, Ctrl+T") ; key("shift", "tab"); says("the wide one", "Button 1, x, Ctrl+Shift+T, wide")
        key("alt", "w"); says("and one place wide again", "It is one place wide again."); key("tab"); heard(); key("spc"); heard(); key("alt", "d"); says("Add: the new button and what it does", "Button 2 was added: Shortcut, Ctrl+B.")
        key("alt", "u"); says("Undo: that it was taken back", "The last change was taken back.")
        key("esc"); says("Escape with changes: the question is read out, and the answer that keeps them", "Discard your changes? The panel stays as it was.", "Keep editing", wait=1.8); key("tab"); key("ret"); heard()
        again(); heard(); key("alt", "p"); says("the list of panels: its name, and the panel in use", "Panels", "Browser", wait=1.8); key("down"); says("another panel in use", "Listening"); key("up"); heard()
        key("alt", "b"); says("a panel added: which, and that it is in use", "“Browser 2” was added, and is the panel in use now."); key("alt", "n"); key("ctrl", "a"); type_("Listening"); says("a name that is taken: so", "Another panel has this name.")
        key("alt", "e"); says("Delete: the question is read out", "Delete the panel “Browser 2”? Its buttons go with it. The other panels stay as they are.", "Keep it", wait=1.8); key("tab"); key("ret")
        says("deleted: which, and what is in use now", "“Browser 2” was deleted. “Listening” is the panel in use now.", wait=1.8)
        key("alt", "x"); time.sleep(2.5); key("ctrl", "a"); type_(f"{PLACE}/said.json"); time.sleep(.5); key("ret"); says("exported: so", copied("Listening"), wait=3)
        key("alt", "n"); key("ctrl", "a"); key("backspace"); says("no name: so", NO_NAME); text("x"); got = heard(); ok("with a name again, the sentence about the export is shown again, and not said again", (said(copied("Listening")), [piece for piece in got if "A copy of" in piece]), (True, []))
        key("ctrl", "a"); type_("Listening"); heard()
        pick("text.json"); says("a file that isn't a panel: so, and why", "That file isn't a panel that PointSlate can add. The file isn't complete, valid JSON. Your panels are as they were.", wait=1.8)
        pick("valid-browser.json"); says("a panel from a file: its name, and that the name is taken", "Name", "A panel with this name already exists. Give this one another name to add it.", wait=1.8)
        key("ctrl", "a"); key("backspace"); says("in that window: no name, so", NO_NAME); type_("Other"); heard(); to("Add panel"); says("the button that adds it says what each of its buttons really does", "Add panel", BROWSER_SAYS); key("esc"); time.sleep(.6); heard()
        key("alt", "e"); time.sleep(1.2); key("tab"); key("ret"); says("the last panel but one deleted: that, and why this one can't be", "“Listening” was deleted. “Browser” is the panel in use now.", "This is the only panel, and there is always one.", wait=1.8)
        key("esc"); time.sleep(.6); again(); heard(); key("alt", "p"); says("the list opened with one panel: that sentence comes with it", "Panels", "This is the only panel, and there is always one.", wait=1.8); key("esc"); heard()
        again(); heard(); key("alt", "m"); says("no media player: the keyboard starts on Cancel, and the window's line comes with it", "Media player", "Cancel", "No media player is open. Open one, and it will be listed here.", wait=1.8)
        p17.player("One"); says("a player opens: what the window asks now", "Which player are the media buttons for?", wait=1.8); p17.player("Two"); heard(); key("shift", "tab"); says("Shift+Tab goes back to the list, which has them now", "Two")
        key("spc"); heard(); key("alt", "u"); says("taken: what the media buttons are for now", "Media buttons are for Two.", wait=1.8); key("esc"); heard()
        # The saved file is damaged: the editor says why it shows another panel, and that was only on the screen.
        gone = json.dumps({"version": 1, "corner": "bottom-right", "size": "standard", "shown": "panel", "screen": "Virtual-2"})
        sh(f"pkill -x pointslate; sleep .5; rm -rf {CONFIG}; mkdir -p {CONFIG} {STATE}; echo '{{' > {CONFIG}/panels.json; echo '{gone}' > {STATE}/placement.json"); panel(); heard()
        again(); says("the panel's window, opened while the chosen screen isn't connected: so", "Panel", "Virtual-2 isn't connected. The panel goes back to it when it is.", wait=2.2)
        key("alt", "e"); says("a saved file that can't be read: the editor says what it shows in its place", "Edit panel", DAMAGED, wait=2.2); key("esc"); heard()
        # The panel itself. Orca follows the window that has the keyboard, and the panel never has it.
        click(*s["new"]); said_ = [piece for piece in heard(2) if piece != "<cut>"]; print(f"      a tap on the panel, which answered: {(log('^tap ') or ['nothing'])[-1]} Orca said: {' / '.join(said_) or 'nothing'}", flush=True)
    finally:
        orca(False); p17.stop(); sh(f"pkill -x pointslate; rm -f {CONFIG}/panels.json {STATE}/placement.json")

BOTTOM = {"Panel": ["Collapse", "Quit PointSlate", "Close"], "Edit panel": ["Cancel", "Save panel"], "Panels": ["Close"], "Set up shortcuts": ["Not now", "Enable shortcuts"], "Media player": ["Cancel", "Use this player"], "Import a panel": ["Cancel", "Add panel"]}
TITLE = 26
def fits(window, screen):
    """Whether a window is on the screen whole: no larger than the room above the taskbar and below its own title, with the buttons at its bottom inside it. Returns that, and its size."""
    ps = parts_(window); frame = next((p for p in ps if p["role"] in WINDOWS and p["name"] == window), None)
    if not frame: return False, "not open"
    low = [p for p in ps if p["role"] == "button" and p["name"] in BOTTOM[window]]
    inside = all(0 <= p["x"] and p["x"] + p["w"] <= frame["w"] and 0 <= p["y"] and p["y"] + p["h"] <= frame["h"] for p in low)
    return frame["w"] <= screen[0] and frame["h"] <= screen[1] - TASKBAR - TITLE and inside and sorted(p["name"] for p in low) == sorted(BOTTOM[window]), (frame["w"], frame["h"])
def each():
    """Opens PointSlate's ordinary windows one after the other, without the pointer, and closes each after it was looked at."""
    again(); yield "Panel"
    key("alt", "m"); time.sleep(1.2); yield "Media player"
    key("esc"); time.sleep(.6); key("alt", "p"); time.sleep(1.5); yield "Panels"
    pick("valid-browser.json"); yield "Import a panel"
    key("esc"); time.sleep(.6); key("esc"); time.sleep(.8); again(); key("alt", "e"); time.sleep(1.5); act(B[0]); time.sleep(.4); yield "Edit panel"
    key("esc"); time.sleep(.8); act("Preview only. Enable shortcuts"); time.sleep(1.3); yield "Set up shortcuts"
    key("esc"); time.sleep(.8)
def ready():
    subprocess.run(["scp", "-q", *SSH[1:-1], os.path.join(os.path.dirname(__file__), "fake_player.py"), f"{HOST}:ps/"], check=True); p17.stop(); make()
def text_():
    """T17, increased type size: the windows follow the desktop's text size and stay on the screen whole. The panel doesn't: its text has sizes of its own, and Large is the larger one."""
    ready(); was = sh("gsettings get org.gnome.desktop.interface text-scaling-factor")
    try:
        s = new(access=False); place = s["box"]; plain = Image.open(f"{OUT}/box.png").convert("RGB").crop(place).tobytes()
        ok("at the desktop's normal text size, PointSlate says so in its log", log("^settings")[-1:], ["settings: text at 100%, animations on"])
        for factor in (1.5, 2):
            sh(f"gsettings set org.gnome.desktop.interface text-scaling-factor {factor}"); time.sleep(1); s = new(access=False)
            ok(f"text at {factor:.0%}: the setting arrives", log("^settings")[-1:], [f"settings: text at {factor * 100:.0f}%, animations on"])
            now = Image.open(f"{OUT}/box.png").convert("RGB").crop(place).tobytes(); shot(f"{OUT}/p20a-text-{factor * 100:.0f}-panel.png")
            ok(f"text at {factor:.0%}: the panel is where it was and looks the same, dot for dot", (s["box"], sum(a != b for a, b in zip(now, plain))), (place, 0))
            p17.player("One"); p17.player("Two")
            for window in each():
                good, size = fits(window, (W, H)); shot(f"{OUT}/p20a-text-{factor * 100:.0f}-{window.split()[0].lower()}.png"); ok(f"text at {factor:.0%}: “{window}” is on the screen whole, with its buttons ({size[0]} × {size[1]})", good, True)
            p17.stop()
    finally:
        sh(f"gsettings set org.gnome.desktop.interface text-scaling-factor {was}"); p17.stop()
def small():
    """T17 on a small screen: at a display scale of 200% there is room for 640 by 400. Every window is on it whole, what doesn't fit above its buttons scrolls, and the keyboard brings into sight what it goes to."""
    ready()
    try:
        new(access=False); p17.player("One"); p17.player("Two"); p11.kscreen(f"output.{p11.ONE}.scale.2"); time.sleep(1)
        for window in each():
            good, size = fits(window, (640, 400)); shot(f"{OUT}/p20a-small-{window.split()[0].lower()}.png"); ok(f"640 × 400: “{window}” is on the screen whole, with its buttons ({size[0]} × {size[1]})", good, True)
        again(); time.sleep(.5)
        def seen_(name): ps = parts_("Panel"); p = next(p for p in ps if p["name"] == name); low = min(q["y"] for q in ps if q["name"] in BOTTOM["Panel"]); return 0 <= p["y"] and p["y"] + p["h"] <= low
        before = seen_("Media player…"); there_ = to("Media player…"); time.sleep(.5); shot(f"{OUT}/p20a-small-scrolled.png")
        ok("in the panel's window, a button that was out of sight comes into sight when Tab gets to it", (before, there_, seen_("Media player…")), (False, True, True)); key("esc"); time.sleep(.8)
    finally:
        p11.one_screen(); p17.stop()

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
    """T17, contrast, and status without color: every text on the panel stands out from what it is on by 4.5 to 1 or more, every line that says something by 3 to 1, and the panel's states differ in words and shapes, not only in color."""
    css = rules(); col = lambda selector, what: re.search(r"#[0-9a-fA-F]{6}", css[selector][what]).group(0); slate = col(".slate", "background"); white = col(".slate", "color"); dark = col(".tile", "color")
    texts = {"the panel's own text": (white, slate), "its buttons": (col(".slate button", "color"), col(".slate button", "background")), "a button under the pointer": (white, col(".slate button:hover", "background")),
             "a button being pressed": (white, col(".slate button:active", "background")), "the name under the pointer": (white, col(".slate button.name:hover", "background")), "the line at the bottom": (col(".note", "color"), slate),
             "a tile that can't act": (col(".tile.blocked", "color"), col(".tile.blocked", "background")), "the word Draft": (white, col(".slate .badge", "background")),
             "a slate tile": (col(".tile.color-slate", "color"), col(".tile.color-slate", "background")), "a slate tile, paused": (col(".tile.color-slate.off", "color"), col(".tile.color-slate.off", "background"))}
    for name in ("mint", "sky", "lilac", "amber", "rose"): texts[f"a {name} tile"] = (dark, col(f".tile.color-{name}", "background")); texts[f"a {name} tile, paused"] = (dark, col(f".tile.color-{name}.off", "background"))
    lines = {"the dashes around a tile that can't act": col(".tile.blocked", "outline"), "the ring around a pressed tile": col(".tile.pressed", "outline"), "the ring around the draft's button that has the keyboard": col(".slate button.pick:focus-visible", "outline"),
             "the dashes around an empty place of the draft": col(".slate button.pick .free", "outline"), "the ring around the selected one": col(".slate button.pick:checked .tile", "outline"), "the dashes around the place a button would move to": col(".slate button.pick.target .tile", "outline")}
    ok("the ring in one of the panel's own buttons that has the keyboard, where it is an ordinary window: 3 to 1 or more against the button", ratio(col(".slate button:focus-visible", "outline"), col(".slate button", "background")) >= 3, True)
    low = {name: ratio(*pair) for name, pair in texts.items()}; ok("every text on the panel: 4.5 to 1 or more", {name: r for name, r in low.items() if r < 4.5}, {})
    edges = {name: ratio(color, slate) for name, color in lines.items()}; ok("every line that says something: 3 to 1 or more against the panel", {name: r for name, r in edges.items() if r < 3}, {})
    print(f"      texts, lowest first: {', '.join(f'{name} {r}' for name, r in sorted(low.items(), key=lambda kv: kv[1])[:4])}\n      lines: {', '.join(f'{name} {r}' for name, r in sorted(edges.items(), key=lambda kv: kv[1]))}")
    print(f"      not a text and not such a line: the edge of a slate tile or of the panel's own buttons against the panel, {ratio(col('.tile.color-slate', 'background'), slate)} to 1, by the kit's palette. What they are is in their words.")
    # Without color: the same pictures in grey, cut to light and dark. The status button differs between modes in what is on it, and a tile that can't act has dashes around it.
    s = new(access=False); l, t, r, b = s["box"]
    def status_(name):
        grey = Image.open(shot(f"{OUT}/p20a-status-{name}.png")).convert("L"); grey.crop((l - 8, t - 8, r + 8, b + 8)).save(f"{OUT}/p20a-grey-{name}.png")
        return [v > 128 for v in grey.crop((r - 242, t + 12, r - 86, t + 60)).tobytes()], p10.read()["status"][0], p10.read()["note"]
    preview = status_("preview"); request("allow"); click(400, 200); time.sleep(.4); paused = status_("paused"); click(*s["status"]); time.sleep(.4); move(400, 200); time.sleep(.3); armed = status_("ready")
    differ = lambda a, b: sum(x != y for x, y in zip(a[0], b[0])) > 100
    ok("in grey, the status button is another picture in each mode", (differ(preview, paused), differ(paused, armed), differ(preview, armed)), (True, True, True))
    ok("and it has other words in each, like the line at the bottom", ([m[1] for m in (preview, paused, armed)], len({m[2] for m in (preview, paused, armed)})), (["Preview only. Enable shortcuts", "Paused. Arm the panel", "Ready. Pause the panel"], 3))
    grey = Image.open(f"{OUT}/p20a-status-ready.png").convert("L"); px = grey.load()
    def dashes(tile): x, y = s[tile]; row = [px[v, y - 45] > 100 for v in range(x - 50, x + 50)]; return sum(a != b for a, b in zip(row, row[1:]))
    ok("in grey, the tile that has no player has dashes around it and says why, and a tile that can act has neither", (dashes("play") >= 6, dashes("new"), p10.read()["tiles"][5], p10.read()["tiles"][0]), (True, 0, "Play / pause, No player", "New tab, Ctrl+T"))
    print("      the desktop's own setting for more contrast, as apps are told: " + sh("gdbus call --session --dest org.freedesktop.portal.Desktop --object-path /org/freedesktop/portal/desktop --method org.freedesktop.portal.Settings.ReadOne org.freedesktop.appearance contrast"))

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
        sh("kwriteconfig6 --file kdeglobals --group KDE --key AnimationDurationFactor --notify 0"); time.sleep(3); new(access=False)
        ok("with the desktop's animations switched off, GTK's are off in PointSlate", log("^settings")[-1:], ["settings: text at 100%, animations off"])
        print("      what the desktop tells apps then: " + sh("gdbus call --session --dest org.freedesktop.portal.Desktop --object-path /org/freedesktop/portal/desktop --method org.freedesktop.portal.Settings.ReadOne org.freedesktop.appearance reduced-motion"))
    finally:
        back = "kwriteconfig6 --file kdeglobals --group KDE --key AnimationDurationFactor --notify " + (was or "--delete"); sh(back); time.sleep(3)
        # From the desktop's setting to what GTK programs are told is the desktop's own way, and it misses a change now and then: once in about ten runs here, it left
        # them told "off" for good. Then the setting is written out once, as the desktop's own settings window writes it, and put back again.
        for _ in range(3):
            if "true" in told(): break
            sh("kwriteconfig6 --file kdeglobals --group KDE --key AnimationDurationFactor --notify 1"); time.sleep(3); sh(back); time.sleep(3)
    new(access=False); ok("and on again when the desktop's are: the desktop tells programs so, and PointSlate has it from there", (told(), log("^settings")[-1:]), ("(<true>,)", ["settings: text at 100%, animations on"]))

def touch():
    """T17, touch: a button of the draft is selected, moved, colored, made wide and removed with one finger, tap by tap. Nothing is dragged, and the pointer isn't used."""
    plug(); s = new(access=False); tap(s["edit"]); time.sleep(1.5); box = p14.draft_box(); first = next(p for p in parts_("Edit panel") if p["name"] == B[0])
    draft = p14.cell(box, 0)[0] - (first["x"] + first["w"] / 2), p14.cell(box, 0)[1] - (first["y"] + first["h"] / 2); rest = [draft]
    def on(name, role="toggle button"):
        p = next(p for p in parts_("Edit panel") if p["name"] == name and p["role"] == role); dx, dy = draft if name.startswith(("Button ", "Empty place")) else rest[0]
        tap((round(p["x"] + p["w"] / 2 + dx), round(p["y"] + p["h"] / 2 + dy))); time.sleep(.7); return p["w"], p["h"]
    ok("a finger on the panel's Edit button opens the editor", frames(), ["PointSlate", "Edit panel"])
    on(B[2]); ok("a tap on a button of the draft selects it", "Button 3" in names(), True); rest[0] = outside()
    on("Rose"); ok("a tap on a color, which is 34 across", [p["name"] for p in parts_("Edit panel") if p["marked"] and p["name"] in SWATCHES], ["Rose"]); on("Move"); ok("a tap on Move says how", said(HOW), True)
    on(B[0]); ok("and a tap on a place puts it there: it swaps with New tab", p14.short(p14.places()), ["Reopen tab", "Next tab", "New tab", "Find", "Address", "Play / pause"])
    on("Wide", "check box"); ok("Wide is refused where there is no room, and says why", said(p14.taken("Next tab")), True)
    on("Button 2, Next tab, Ctrl+Tab"); on("Remove", "button"); ok("a tap on another button and on Remove takes it away", p14.short(p14.places())[1], "-")
    on("Button 1, Reopen tab, Ctrl+Shift+T"); on("Wide", "check box"); wide = p14.short(p14.places()); on("Undo", "button"); back = p14.short(p14.places()); on("Wide", "check box")
    ok("Wide, Undo and Wide again", (wide, back), (["Reopen tab", "New tab", "Find", "Address", "Play / pause"], ["Reopen tab", "-", "New tab", "Find", "Address", "Play / pause"])); shot(f"{OUT}/p20a-3-touch.png")
    on("Save panel", "button"); time.sleep(.6)
    ok("Save panel", (log("^layout")[-1:], frames()), (["layout: 0x2 restore [rose restore Ctrl+Shift+T] | 2x1 new [mint plus Ctrl+T] | 3x1 find [slate search Ctrl+F] | 4x1 address [slate globe Ctrl+L] | 5x1 toggle [amber play play_pause]"], ["PointSlate"]))
    tap(s["find"]); time.sleep(.7); ok("and the panel itself answers a finger", [line.split(":")[0] for line in tapped()], ["tap 1 by=Touch"])

def still():
    """T17, the live surface remains non-focusing: nothing on the panel takes the keyboard, whatever is pressed on it, and keys never get to it."""
    s = new(access=True); ps = parts_("PointSlate")
    ok("armed: nothing on the panel can have the keyboard, and nothing has it", ([p["name"] for p in ps if p["focusable"]], focused(), len(ps) > 10), ([], "nothing", True))
    losses = recv()["losses"]; keys(); click(*s["new"]); time.sleep(.6); click(*s["tile"]); time.sleep(.6)
    ok("taps go out as shortcuts, to the window that has the keyboard", keys(), chord("Control_L", "t") + CTRL_L)
    click(*s["status"]); time.sleep(.4); click(*s["status"]); time.sleep(.4); key("x"); time.sleep(.3)
    ok("after taps on tiles and on the panel's own buttons, a key goes to that window, which never lost the keyboard", (keys(), recv()["losses"] - losses), (["down x", "up x"], 0))
    for k in ("tab", "spc", "ret", "esc"): key(k)
    time.sleep(.4); ok("Tab, Space, Enter and Escape go there too, and do nothing to the panel", (len(keys()), p10.read()["status"][0], frames()), (8, "Ready. Pause the panel", ["PointSlate"]))
    again(); opened = (frames(), p10.read()["status"][0]); key("esc"); time.sleep(.8); keys(); key("y"); time.sleep(.3)
    ok("one of PointSlate's windows takes the keyboard, and pauses the panel. Closed with Escape, the keyboard is back where it was, and the panel waits to be armed",
       (opened, frames(), keys(), p10.read()["status"][0]), ((["PointSlate", "Panel"], "Paused while a window of PointSlate is open"), ["PointSlate"], ["down y", "up y"], "Paused. Arm the panel"))

def sizes():
    """T17, target sizes: everything that is pressed on the panel is at least 48 by 48 in each of its sizes. In the windows, what PointSlate draws itself has its sizes, and the rest is as large as the desktop's theme makes it."""
    ready(); s = new(access=False)
    for size in ("compact", "standard", "large"):
        p11.choose(size.capitalize()); ps = [p for p in parts_("PointSlate") if p["role"] == "button"]
        ok(f"{size}: all ten things to press on the panel are at least 48 by 48", ([(p["name"], p["w"], p["h"]) for p in ps if p["w"] < 48 or p["h"] < 48], len(ps)), ([], 10))
        print(f"      {size}: " + ", ".join(f"{p['name'].split(',')[0].split('.')[0]} {p['w']} × {p['h']}" for p in ps[:5]) + ", …", flush=True)
    p11.choose("Standard"); p17.player("One"); p17.player("Two"); found = {}
    def kind(p):
        if p["role"] == "toggle button" and p["name"] in SWATCHES: return "a color"
        if p["role"] == "toggle button" and p["name"] in GLYPHS: return "an icon"
        if p["role"] == "toggle button" and p["name"].startswith(("Button ", "Empty place")): return "a button of the draft"
        return {"radio button": "a row of a list", "check box": "a check box", "text": "a text field", "combo box": "a list to open", "toggle button": "a button", "button": "a button"}[p["role"]]
    for window in each():
        for p in parts_(window):
            if p["role"] not in WINDOWS and p["focusable"]: found.setdefault(kind(p), []).append((p["w"], p["h"]))
    least = {k: (min(w for w, _ in v), min(h for _, h in v)) for k, v in found.items()}; p17.stop()
    def frame(): time.sleep(.6); f = next(p for p in parts_("Edit panel") if p["role"] in WINDOWS); return f["w"], f["h"]
    again(); key("alt", "e"); time.sleep(1.5); kept_ = [frame()]; act(B[2]); kept_.append(frame()); key("alt", "w"); kept_.append(frame()); key("alt", "r"); kept_.append(frame()); act("Empty place, row 1, column 3"); kept_.append(frame())
    key("alt", "d"); kept_.append(frame()); key("alt", "l"); key("ctrl", "a"); text("wwwwwwwwwwwwwwwwww"); kept_.append(frame()); preset("Play / pause"); kept_.append(frame()); key("esc"); time.sleep(.8); key("tab"); key("ret"); time.sleep(.8)
    ok(f"the editor's window keeps its size, {kept_[0][0]} by {kept_[0][1]}, with nothing selected, a button, a refusal, an empty place, a new button, a long label and a media button", len(set(kept_)), 1)
    print("      in the windows, the smallest of each kind: " + ", ".join(f"{k} {w} × {h}" for k, (w, h) in sorted(least.items())), flush=True)
    ok("what PointSlate draws itself: the draft's buttons 100 by 72, colors 30 and icons 34 or more, and rows of a list 32 high or more", (least["a button of the draft"], min(least["a color"]) >= 30, min(least["an icon"]) >= 34, least["a row of a list"][1] >= 32), ((100, 72), True, True, True))
    ok("nothing that takes the keyboard is smaller than 24 by 24", {k: v for k, v in least.items() if min(v) < 24}, {})

def swatches(name):
    """How much each color to choose in the editor stands out from the window around it: its edge, or itself if that is more. Opens the editor and closes it."""
    again(); key("alt", "e"); time.sleep(1.5); act(B[0]); time.sleep(.4); dx, dy = outside(); rgb = Image.open(shot(f"{OUT}/p20a-{name}-editor.png")).convert("RGB"); px = rgb.load()
    at = {p["name"]: (round(p["x"] + p["w"] / 2 + dx), round(p["y"] + p["h"] / 2 + dy)) for p in parts_("Edit panel") if p["name"] in SWATCHES and p["role"] == "toggle button"}
    # The window itself is the color that there is most of around them.
    xs, ys = [x for x, _ in at.values()], [y for _, y in at.values()]; ground = max(rgb.crop((min(xs) - 40, min(ys) - 30, max(xs) + 40, max(ys) + 30)).getcolors(100000))[1]
    # The edge is a ring two dots wide, at 15 to 17 from the middle. The strongest dot of it counts: where a ring bends, its dots are softened.
    out = {name: max(ratio(px[x + a, y + b], ground) for a in range(-18, 19) for b in range(-18, 19) if 14.5 <= (a * a + b * b) ** .5 <= 17.5) for name, (x, y) in at.items()}
    key("esc"); time.sleep(.8); return out
def dark():
    """T17, other colors: with the desktop's dark colors the windows are dark, and the panel has its own colors as before. In both, every color to choose stands out from the window."""
    was = re.search(r"\* (\S+) \(current", sh("plasma-apply-colorscheme --list-schemes")).group(1)
    try:
        new(access=False); light = swatches("light"); ok("in a light window, every color to choose stands out by 3 to 1 or more", {k: v for k, v in light.items() if v < 3}, {}); print(f"      {light}")
        sh("plasma-apply-colorscheme BreezeDark"); time.sleep(4); s = new(access=False); ok("with the desktop's dark colors, the panel is in its place in its own colors", near(seen(f"{OUT}/box.png", 600), s["box"]), True)
        night = swatches("dark"); ok("in a dark window, too", {k: v for k, v in night.items() if v < 3}, {}); print(f"      {night}")
        again(); key("alt", "p"); time.sleep(1.5); rgb = Image.open(shot(f"{OUT}/p20a-dark-panels.png")).convert("RGB"); mid = rgb.crop((460, 230, 820, 520)); colors = sorted(mid.getcolors(200000), reverse=True); ground = colors[0][1]
        # What is written is the color that stands out most, of those that there is more of than a dot here and there.
        strong = max(ratio(color, ground) for count, color in colors if count >= 50)
        ok("the list's window is dark, and what is written in it stands out by 4.5 to 1 or more", (lum(ground) < .2, strong >= 4.5), (True, True)); print(f"      its ground {'#%02x%02x%02x' % ground}, and what is written in it stands out by {strong} to 1")
        key("esc"); time.sleep(.8)
    finally:
        sh(f"plasma-apply-colorscheme {was}"); time.sleep(4)

def plain():
    """T17 where the panel can't float and is an ordinary window, for preview only: that window has the keyboard, and the panel's own buttons are the way to the other windows with it. Here that is X11, through Xwayland."""
    if "flatpak" in RUN: print("      skipped: this needs the plain build"); return
    one_screen(); layouts("us"); sh(f"pkill -x pointslate; pkill -x receiver; sleep .5; rm -rf {STATE} {CONFIG}"); move(400, 200)
    x11 = "env GDK_BACKEND=x11 $(systemctl --user show-environment | grep -E '^(DISPLAY|XAUTHORITY)=') $HOME/ps/pointslate"; drive.start(x11, "$HOME/ps/panel.log"); time.sleep(4)
    own = ["Panel settings", "Panel Browser. Choose a panel", "Preview only. Shortcuts can't be used here", "Edit this panel"]
    ok("an ordinary window, with the keyboard on the first of the panel's own buttons, and Tab goes through the four of them", (frames(), focused(), turns(around(), own)), (["PointSlate · Preview only"], "button|Panel settings", "this round"))
    ok("Tab to Edit", to("Edit this panel"), True); key("spc"); time.sleep(1.5); shot(f"{OUT}/p20a-4-plain.png")
    ok("Space opens the editor, with the keyboard in it", (frames(), focused()), (["PointSlate · Preview only", "Edit panel"], "toggle button|" + B[0]))
    key("esc"); time.sleep(1); ok("Escape closes it, and the keyboard is back on the panel's window: on its grip, which was all of it while the editor was open", (frames(), focused()), (["PointSlate · Preview only"], "button|Panel settings"))
    ok("Shift+Tab to the panel's name", to("Panel Browser. Choose a panel", back=True), True); key("spc"); time.sleep(1.5)
    ok("Space opens the list of panels", (frames(), focused()), (["PointSlate · Preview only", "Panels"], "radio button|Browser")); key("esc"); time.sleep(.8); sh("pkill -x pointslate")

parts = {"keys": keys_, "order": order, "reader": reader, "text": text_, "small": small, "contrast": contrast, "motion": motion, "touch": touch, "still": still, "sizes": sizes, "dark": dark, "plain": plain}
if __name__ == "__main__": run(parts, sys.argv[1:])
