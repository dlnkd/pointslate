"""The P21 checks: several panels. One is in use, and they can be added, copied, renamed and deleted, up to 12 and never fewer than one
(see drive.py). Usage: p21.py [first|switch|hold|change|limit|editor|failing]...

"failing" makes PointSlate's file unchangeable for a while. It needs sudo without a password in the VM.
"""
import sys

from p15 import *

LIST = "Panel Browser. Choose a panel"
INTRO = "The marked panel is the one in use. The panel is paused while this window is open, and changes are saved at once."
FULL = "PointSlate keeps up to 12 panels. To add another one, delete one first. If you want to keep it, export it to a file before that."
LAST = "This is the only panel, and there is always one."
NO_NAME, TAKEN = "A name needs something to read, and only characters that can be shown.", "Another panel has this name."
LISTENING = ["Play / pause, No player", "Next, No player", "Previous, No player"]
BROWSER = ["New tab, Ctrl+T", "Next tab, Ctrl+Tab", "Reopen tab, Ctrl+Shift+T", "Find, Ctrl+F", "Address, Ctrl+L", "Play / pause, No player"]
MARKED = """import gi; gi.require_version('Atspi', '2.0'); from gi.repository import Atspi; Atspi.set_timeout(800, 800)
def walk(o):
    yield o
    for n in range(o.get_child_count()): yield from walk(o.get_child_at_index(n))
desk = Atspi.get_desktop(0)
print('|'.join(o.get_name() for n in range(desk.get_child_count()) if desk.get_child_at_index(n).get_name() == 'pointslate' for o in walk(desk.get_child_at_index(n)) if o.get_role_name() == 'radio button' and o.get_state_set().contains(Atspi.StateType.CHECKED)))"""

def open_(name="Browser"): act(f"Panel {name}. Choose a panel"); time.sleep(1.2)
def close(): act("Close"); time.sleep(.7)
def window():
    """The window that lists the panels: its panels, the one that is marked, the line that counts them, what it says below, and which of its buttons can be used. None if it isn't open."""
    nodes = tree(); at = [i for i, n in enumerate(nodes) if n[0] in WINDOWS] + [len(nodes)]
    for a, b in zip(at, at[1:]):
        if nodes[a][2] == "Panels":
            inside = nodes[a:b]; labels_ = [n[2] for n in inside if n[0] == "label"]; marked = [m for m in sh("echo " + base64.b64encode(MARKED.encode()).decode() + " | base64 -d | python3 -").split("|") if m]
            buttons = {n[2]: n[1] for n in inside if n[0] == "button"}; said = [l for l in labels_ if l and l not in buttons and l != INTRO and l != "Name" and not l.endswith(" panels") and l not in [n[2] for n in inside if n[0] == "radio button"]]
            return {"panels": [n[2] for n in inside if n[0] == "radio button"], "marked": marked, "count": next(l for l in labels_ if l.endswith(" panels")), "said": said, "on": sorted(k for k, v in buttons.items() if v)}
def mark(name, asks=False):
    """Puts a panel in use, with the keyboard: up to the first one, and down to this one. The arrow keys mark the panel they come to, so the ones on the way are in use for a moment, and saved. Where the keyboard is on the panel already and it isn't marked, as after a save that failed, Space marks it. With asks, a question is expected in place of the mark."""
    rows = window()["panels"]
    for _ in rows: key("up"); time.sleep(.5)
    for _ in range(rows.index(name)): key("down"); time.sleep(.5)
    time.sleep(.5)
    if not asks and window()["marked"] != [name]: key("spc"); time.sleep(.8)
TYPED = """import gi; gi.require_version('Atspi', '2.0'); from gi.repository import Atspi; Atspi.set_timeout(800, 800)
def walk(o):
    yield o
    for n in range(o.get_child_count()): yield from walk(o.get_child_at_index(n))
desk = Atspi.get_desktop(0)
print('|'.join(Atspi.Text.get_text(o.get_text_iface(), 0, -1) for n in range(desk.get_child_count()) if desk.get_child_at_index(n).get_name() == 'pointslate' for o in walk(desk.get_child_at_index(n)) if o.get_role_name() == 'text' and o.get_text_iface()))"""
def typed():
    """What is in the name field."""
    return sh("echo " + base64.b64encode(TYPED.encode()).decode() + " | base64 -d | python3 -")
def name_(words):
    """Types a name into the field."""
    key("alt", "n"); time.sleep(.2); key("ctrl", "a"); key("backspace")
    for ch in words: key("shift", ch.lower()) if ch.isupper() else text(ch)
    time.sleep(.5)
def kept():
    """What the file has: its revision, the place of the panel in use, and the names."""
    data = file(); return data["revision"], data["active"], [p["name"] for p in data["panels"]]
def tiles():
    """The names of the panel's tiles, as a screen reader has them."""
    return [n for n in names() if (n.endswith((", No player", ", Media")) or ", Ctrl+" in n) and not n.startswith("Button ")]
def status(): return [n for r, _, n in tree() if r == "button" and n.startswith(("Ready", "Paused", "Preview only", "Waiting", "Locked"))][0]
def header(): return [n for n in names() if n.startswith("Panel ") and n.endswith(". Choose a panel")]
ALL_ON = ["Add Browser", "Add Listening", "Close", "Delete", "Duplicate", "Export…", "Import…"]

def first():
    """A first start has the two panels that PointSlate comes with, and saves nothing."""
    s = begin(access=False); ok("a first start: the Browser panel is in use, and nothing is saved", (header(), tiles(), ls()), ([LIST], BROWSER, []))
    open_(); w = window(); shot(f"{OUT}/p21-1-list.png")
    ok("its name leads to the list: Browser, marked, and Listening", (w["panels"], w["marked"], w["count"], w["said"], w["on"]), (["Browser", "Listening"], ["Browser"], "2 of 12 panels", [], ALL_ON))
    ok("the panel is paused while the list is open", "Paused while a window of PointSlate is open" in names(), True)
    close(); ok("looking saves nothing", (ls(), window()), ([], None))

def switch():
    """Another panel is put in use, kept, and the panel stays paused until it is armed."""
    s = begin(); ok("before: armed, with the Browser panel", (status(), tiles()), ("Ready. Pause the panel", BROWSER))
    open_(); mark("Listening"); w = window(); shot(f"{OUT}/p21-2-switched.png")
    ok("Listening is marked: it is the panel at once", (w["marked"], header(), tiles(), log("^panels")[-1]), (["Listening"], ["Panel Listening. Choose a panel"], LISTENING, "panels: another one is in use"))
    ok("and saved, with the other panel as it was", (kept(), sorted(file().keys()), [b["label"] for b in file()["panels"][0]["buttons"]]), ((1, 1, ["Browser", "Listening"]), ["active", "panels", "revision", "version"], [b.split(",")[0] for b in BROWSER]))
    close(); ok("after the list, the panel waits to be armed", (status(), keys()), ("Paused. Arm the panel", []))
    restart(); ok("a new start has the panel that was in use", (header(), tiles(), log("^panels")), (["Panel Listening. Choose a panel"], LISTENING, ["panels: revision 1"]))
    open_("Listening"); mark("Browser"); close(); ok("and back", (header(), tiles(), kept()), ([LIST], BROWSER, (2, 0, ["Browser", "Listening"])))
    open_(); key("spc"); time.sleep(.5); key("down"); key("up"); time.sleep(1.2); w = window(); ok("Space on the one in use writes nothing, and there and back again is two saves", (w["marked"], kept()), (["Browser"], (4, 0, ["Browser", "Listening"]))); close()

def hold():
    """Switching while a tile is held cancels it."""
    s = begin(); click(*s["tile"]); time.sleep(.4); ok("before: Address sends Ctrl+L", keys(), CTRL_L)
    move(*s["tile"]); time.sleep(.2); button(True); time.sleep(.3); open_(); mark("Listening"); button(False); time.sleep(.5)
    ok("a tile is held while another panel is put in use: letting go sends nothing", (keys(), header()), ([], ["Panel Listening. Choose a panel"]))
    mark("Browser"); close(); click(400, 200); click(*s["status"]); time.sleep(.4); click(*s["tile"]); time.sleep(.4); click(*s["tile"]); time.sleep(.4)
    ok("back, and armed again: two taps are two shortcuts", keys(), CTRL_L * 2)

def change():
    """Add, duplicate, rename and delete."""
    def one(name, got, want):
        """A change that is one save more."""
        nonlocal saves
        ok(name, (got, kept()[0]), (want, saves + 1)); saves = kept()[0]
    s = begin(access=False); saves = 0; open_(); press("Add Browser"); time.sleep(.8); w = window()
    one("Add Browser: a third panel, with a name of its own, in use", (w["panels"], w["marked"], w["count"], header(), tiles(), kept()[1:]), (["Browser", "Listening", "Browser 2"], ["Browser 2"], "3 of 12 panels", ["Panel Browser 2. Choose a panel"], BROWSER, (2, ["Browser", "Listening", "Browser 2"])))
    press("Add Listening"); time.sleep(.8); one("Add Listening: the same", (window()["marked"], tiles(), kept()[1:]), (["Listening 2"], LISTENING, (3, ["Browser", "Listening", "Browser 2", "Listening 2"])))
    mark("Browser"); saves = kept()[0]; press("Duplicate"); time.sleep(.8); w = window(); data = file()
    one("Duplicate: a copy right after its panel, in use", (w["panels"], w["marked"], kept()[1]), (["Browser", "Browser 3", "Listening", "Browser 2", "Listening 2"], ["Browser 3"], 1))
    ok("with the same buttons", data["panels"][1]["buttons"], data["panels"][0]["buttons"])
    ok("every change keeps the save before it", (ls(), file("panels.backup.json")["revision"]), (["panels.backup.json", "panels.json"], saves - 1))
    # Names.
    name_("Work"); ok("another name can be typed", "Rename" in window()["on"], True); key("alt", "r"); time.sleep(.8); w = window(); shot(f"{OUT}/p21-3-renamed.png")
    one("Rename: the list, the panel and the file have it", (w["panels"][1], w["marked"], header(), kept()[1:]), ("Work", ["Work"], ["Panel Work. Choose a panel"], (1, ["Browser", "Work", "Listening", "Browser 2", "Listening 2"])))
    name_("Web"); key("ret"); time.sleep(.8); one("Enter in the field renames too", window()["marked"], ["Web"])
    name_("Browser"); w = window(); ok("a name that another panel has: said, and Rename is off", (w["said"], "Rename" in w["on"]), ([TAKEN], False)); key("ret"); time.sleep(.5); w = window()
    ok("and Enter does nothing: the name and the reason stay to be mended", (kept()[0], w["said"], typed()), (saves, [TAKEN], "Browser"))
    name_(""); w = window(); ok("no name: said, and Rename is off", (w["said"], "Rename" in w["on"]), ([NO_NAME], False))
    name_("   "); ok("only spaces: the same", (window()["said"], "Rename" in window()["on"]), ([NO_NAME], False))
    name_("12345678901234567890123456789012345"); key("ret"); time.sleep(.8); one("more than 32 characters can't be typed, and 32 are a name", (window()["marked"], window()["said"]), (["12345678901234567890123456789012"], []))
    name_("Web"); key("ret"); time.sleep(.8); saves = kept()[0]; name_(" Web "); ok("its own name, with spaces around it, is no change", ("Rename" in window()["on"], window()["said"]), (False, []))
    # Deleting.
    before = digest(); press("Delete"); time.sleep(.8); shot(f"{OUT}/p21-4-delete.png"); ok("Delete asks, by name", "Delete the panel \u201cWeb\u201d?" in names(), True)
    press("Keep it"); time.sleep(.5); ok("Keep it: nothing changes", (window()["panels"], digest()), (["Browser", "Web", "Listening", "Browser 2", "Listening 2"], before))
    press("Delete"); time.sleep(.8); press("Delete it"); time.sleep(.8); w = window()
    one("Delete it: it is gone, and the one before it is in use", (w["panels"], w["marked"], header(), kept()[1:]), (["Browser", "Listening", "Browser 2", "Listening 2"], ["Browser"], [LIST], (0, ["Browser", "Listening", "Browser 2", "Listening 2"])))
    for n in range(3): press("Delete"); time.sleep(.8); press("Delete it"); time.sleep(.8)
    w = window(); shot(f"{OUT}/p21-5-last.png")
    ok("down to one: Delete is off, and the window says why", (w["panels"], w["marked"], w["count"], w["said"], w["on"]), (["Listening 2"], ["Listening 2"], "1 of 12 panels", [LAST], ["Add Browser", "Add Listening", "Close", "Duplicate", "Export…", "Import…"]))
    ok("the last one is the panel", (header(), tiles(), kept()[1:]), (["Panel Listening 2. Choose a panel"], LISTENING, (0, ["Listening 2"])))
    close(); restart(); ok("after a new start too", (header(), tiles()), (["Panel Listening 2. Choose a panel"], LISTENING))

def limit():
    """Twelve panels: the limit is explained, and every panel is as it was."""
    s = begin(access=False); once(s); open_()
    # Copies of the edited panel first: each copy is in use, and is copied next.
    for n in range(5): press("Duplicate"); time.sleep(.7)
    for n in range(5): press("Add Listening"); time.sleep(.7)
    w = window(); shot(f"{OUT}/p21-6-full.png"); data = file()
    ok("twelve panels: no more can be added, and the window says why and what to do", (len(w["panels"]), w["count"], w["said"], w["on"]), (12, "12 of 12 panels", [FULL], ["Close", "Delete", "Export…"]))
    name_(""); said = window()["said"]; name_("x"); ok("the reason is back after a word about the name", (said, window()["said"]), ([NO_NAME], [FULL])); name_(w["marked"][0])
    ok("each has a name of its own", len(set(w["panels"])), 12)
    edited = [p for p in data["panels"] if p["buttons"][2]["label"] == "Reload"]; others = [p for p in data["panels"] if p["buttons"][0]["label"] == "Play / pause"]
    ok("all of them are in the file as they were made: the edited panel and its copies, and the Listening ones", (len(edited), len(others), len({json.dumps(p["buttons"]) for p in edited}), len({json.dumps(p["buttons"]) for p in others})), (6, 6, 1, 1))
    mark(w["panels"][11]); name_("Twelfth"); key("ret"); time.sleep(.8); ok("renaming and putting in use still work", (window()["marked"], kept()[1]), (["Twelfth"], 11))
    close(); restart(); open_("Twelfth"); ok("a new start has all twelve", (window()["panels"], window()["said"]), ([p["name"] for p in file()["panels"]], [FULL]))
    press("Delete"); time.sleep(.8); press("Delete it"); time.sleep(.8); w = window(); ok("one less: there is room again", (w["count"], w["said"], w["on"]), ("11 of 12 panels", [], ALL_ON))
    press("Add Browser"); time.sleep(.8); ok("and the twelfth can be another one", (window()["count"], tiles()), ("12 of 12 panels", BROWSER)); close()

def editor():
    """The editor works on the panel in use, and leaves the others alone."""
    # By name, and not by where it is: on a screen where the list could reach the panel, the panel is behind the other windows while the list is open.
    s = begin(access=False); open_(); mark("Listening"); act("Edit this panel"); time.sleep(1.2); all_ = names()
    ok("Edit with the list open: the list makes room for the editor", (window(), "Save slate" in all_, "Button 1, Play / pause, Media, wide" in all_), (None, True, True))
    press("Button 3, Next, Media"); label("skip"); save(); data = file()
    ok("Save slate changes the panel in use only", ([b["label"] for b in data["panels"][1]["buttons"]], [b["label"] for b in data["panels"][0]["buttons"]], kept()), (["Play / pause", "skip", "Previous"], [b.split(",")[0] for b in BROWSER], (2, 1, ["Browser", "Listening"])))
    edit(s); ok("the save before is that of this panel", usable("Restore previous save"), [True]); key("alt", "p"); time.sleep(.4); ok("and brings its button back", "Button 3, Next, Media" in names(), True); act("Cancel"); time.sleep(.5); press("Discard"); time.sleep(.5)
    open_("Listening"); mark("Browser"); close(); edit(s); ok("for another panel there is none: it wasn't changed", usable("Restore previous save"), [False]); act("Cancel"); time.sleep(.5)
    open_(); mark("Listening"); close(); edit(s); ok("going to another panel and back doesn't cost the save before", (usable("Restore previous save"), [b["label"] for b in file("panels.backup.json")["panels"][1]["buttons"]]), ([True], ["Play / pause", "Next", "Previous"])); act("Cancel"); time.sleep(.5)
    edit(s); ok("while the editor is open, there is no way to the list", ([n for n in names() if n.endswith(". Choose a panel")], window(), "Save slate" in names()), ([], None, True)); act("Cancel"); time.sleep(.5)

def failing():
    """A change that can't be saved isn't made, and a file that changed behind PointSlate's back is asked about."""
    s = begin(access=False); open_(); mark("Listening"); before = digest(); sh(f"sudo chattr +i {CONFIG}/panels.json")
    try:
        mark("Browser", asks=True); w = window(); shot(f"{OUT}/p21-7-failed.png")
        ok("the file can't be replaced: said, and the panel in use is the one from before", (len(w["said"]), w["said"][0].startswith("Saving didn't work: "), w["said"][0].endswith(" Your panels are as they were."), w["marked"], header(), digest()), (1, True, True, ["Listening"], ["Panel Listening. Choose a panel"], before)); print("     ", w["said"][0])
        press("Add Browser"); time.sleep(.8); w = window(); ok("adding one: the same", (w["panels"], len(w["said"]), digest(), ls()), (["Browser", "Listening"], 1, before, ["panels.json"]))
    finally: sh(f"sudo chattr -i {CONFIG}/panels.json")
    mark("Browser"); ok("once it can, the change is made", (window()["marked"], window()["said"], kept()), (["Browser"], [], (2, 0, ["Browser", "Listening"])))
    theirs = file(); theirs["revision"] = 7; theirs["panels"][0]["name"] = "Theirs"; put(theirs); before = digest()
    mark("Listening", asks=True); shot(f"{OUT}/p21-8-conflict.png"); ok("another file is there now: nothing is written, and a question", ("The saved panel has changed" in names(), digest()), (True, before))
    press("Cancel"); time.sleep(.6); ok("Cancel: all as before, and the mark is back on the panel in use", (window()["marked"], window()["panels"], digest()), (["Browser"], ["Browser", "Listening"], before))
    mark("Listening", asks=True); press("Use the saved one"); time.sleep(.8); ok("Use the saved one: the list and the panel are theirs", (window()["panels"], window()["marked"], header(), digest()), (["Theirs", "Listening"], ["Theirs"], ["Panel Theirs. Choose a panel"], before))
    other = file(); other["revision"] = 9; other["panels"][1]["name"] = "Other"; put(other); mark("Listening", asks=True); press("Replace it"); time.sleep(.8)
    ok("Replace it: the change is saved over it, and theirs is the copy from before", (kept(), file("panels.backup.json")["revision"], [p["name"] for p in file("panels.backup.json")["panels"]]), ((10, 1, ["Theirs", "Listening"]), 9, ["Theirs", "Other"]))
    close()

parts = {"first": first, "switch": switch, "hold": hold, "change": change, "limit": limit, "editor": editor, "failing": failing}
__all__ = exports(parts)
if __name__ == "__main__":
    try: run(parts, sys.argv[1:])
    finally: sh(f"sudo chattr -i {CONFIG}/panels.json 2>/dev/null; pkill -x pointslate; rm -rf {CONFIG}"); one_screen()
