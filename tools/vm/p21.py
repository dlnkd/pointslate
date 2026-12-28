"""The P21 checks: several panels. One is in use, and they can be added, copied, renamed and deleted, up to 12 and never fewer than one
(see drive.py). Usage: p21.py [first|switch|hold|change|delete|limit|editor|conflict|failing]...

"failing" makes PointSlate's file unchangeable for a while. It needs sudo without a password in the VM.
"""
import sys

from p15 import *

FULL = "PointSlate keeps up to 12 slates. To add another one, delete one first. If you want to keep it, export it to a file before that."
LAST = "This is the only slate, and there is always one."
NO_NAME, TAKEN = "A name needs something to read, and only characters that can be shown.", "Another slate has this name."
LISTENING = ["Play / pause, No player", "Next, No player", "Previous, No player"]
BROWSER = ["New tab, Ctrl+T", "Next tab, Ctrl+Tab", "Reopen tab, Ctrl+Shift+T", "Find, Ctrl+F", "Address, Ctrl+L", "Play / pause, No player"]
MARKED = """import gi; gi.require_version('Atspi', '2.0'); from gi.repository import Atspi; Atspi.set_timeout(800, 800)
def walk(o):
    yield o
    for n in range(o.get_child_count()): yield from walk(o.get_child_at_index(n))
desk = Atspi.get_desktop(0)
print('|'.join(o.get_name() for n in range(desk.get_child_count()) if desk.get_child_at_index(n).get_name() == 'pointslate' for o in walk(desk.get_child_at_index(n)) if o.get_role_name() == 'radio button' and o.get_state_set().contains(Atspi.StateType.CHECKED)))"""

SAYS = ("PointSlate keeps up", "This is the only slate", "A name needs", "Another slate has", "Saving didn't work", "That file isn't", "PointSlate couldn't read", "Your desktop's window", "A copy of", "Exporting didn't", "The file was written")
LIST_BUTTONS = ("Add new slate", "Rename", "Duplicate", "Import…", "Export…", "Delete")
def open_(): menu()
def close(): key("alt", "c"); time.sleep(.7)
def window():
    """The window that lists the panels: its panels, the one that is marked, the line that counts them, what it says below, and which of its buttons can be used. None if it isn't open."""
    nodes = tree(); at = [i for i, n in enumerate(nodes) if n[0] in WINDOWS] + [len(nodes)]
    for a, b in zip(at, at[1:]):
        if nodes[a][2] == "Edit slates":
            inside = nodes[a:b]; labels_ = [n[2] for n in inside if n[0] == "label"]; marked = [m for m in sh("echo " + base64.b64encode(MARKED.encode()).decode() + " | base64 -d | python3 -").split("|") if m]
            buttons = {n[2]: n[1] for n in inside if n[0] == "button"}; said = [l for l in labels_ if l.startswith(SAYS)]
            return {"panels": [n[2] for n in inside if n[0] == "radio button"], "marked": marked, "count": next(l for l in labels_ if l.endswith(" slates")), "said": said, "on": sorted(k for k, v in buttons.items() if v and k in LIST_BUTTONS)}
def mark(name, asks=False):
    """Puts a panel in use, with the keyboard: up to the first one, and down to this one. The arrow keys mark the panel they come to, so the ones on the way are in use for a moment, and saved. Where the keyboard is on the panel already and it isn't marked, as after a save that failed, Space marks it. With asks, a question is expected in place of the mark."""
    rows = window()["panels"]; key("alt", "n"); time.sleep(.2); key("shift", "tab"); time.sleep(.3)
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
ALL_ON = ["Add new slate", "Delete", "Duplicate", "Export…", "Import…"]

def first():
    """A first start has the two panels that PointSlate comes with, and saves nothing."""
    s = begin(access=False); ok("a first start: the Browser panel is in use, and nothing is saved", (tiles(), ls()), (BROWSER, []))
    open_(); w = window(); shot(f"{OUT}/p21-1-list.png"); ok("the list: Browser, marked, and Listening", (w["panels"], w["marked"], w["count"], w["said"], w["on"]), (["Browser", "Listening"], ["Browser"], "2 of 12 slates", [], ALL_ON))
    close(); ok("looking saves nothing", (ls(), window()), ([], None))

def switch():
    """Another panel is put in use, and kept."""
    s = begin(); open_(); mark("Listening"); w = window(); shot(f"{OUT}/p21-2-switched.png")
    ok("Listening is marked: it is the panel at once", (w["marked"], tiles(), log("^panels")[-1]), (["Listening"], LISTENING, "panels: another one is in use"))
    ok("and saved, with the other panel as it was", (kept(), sorted(file().keys()), [b["label"] for b in file()["panels"][0]["buttons"]]), ((1, 1, ["Browser", "Listening"]), ["active", "panels", "revision", "version"], [b.split(",")[0] for b in BROWSER])); close(); ok("no key was sent", keys(), [])
    restart(); ok("a new start has the panel that was in use", (tiles(), log("^panels")), (LISTENING, ["panels: revision 1"])); open_(); mark("Browser"); close(); ok("and back", (tiles(), kept()), (BROWSER, (2, 0, ["Browser", "Listening"])))
    open_(); mark("Browser"); n = kept()[0]; key("spc"); time.sleep(.5); ok("Space on the one in use writes nothing", (window()["marked"], kept()[0]), (["Browser"], n)); close()

def hold():
    """Switching while a tile is held cancels it. """
    s = begin(); click(*s["tile"]); time.sleep(.4); ok("before: Address sends Ctrl+L", keys(), CTRL_L); move(*s["tile"]); time.sleep(.2); button(True); time.sleep(.3); open_(); mark("Listening"); button(False); time.sleep(.5)
    ok("a tile is held while another panel is put in use: letting go sends nothing", (keys(), tiles()), ([], LISTENING)); mark("Browser"); close(); click(400, 200); time.sleep(.3); keys(); click(*s["tile"]); time.sleep(.4); click(*s["tile"]); time.sleep(.4); ok("back: two taps are two shortcuts", keys(), CTRL_L * 2)

def change():
    """Add, duplicate and rename."""
    s = begin(access=False); open_(); press("Add new slate"); time.sleep(.8); w = window()
    ok("Add new slate: a third one, with a name of its own, in use, and empty", (w["panels"], w["marked"], w["count"], tiles(), kept()), (["Browser", "Listening", "New slate"], ["New slate"], "3 of 12 slates", [], (1, 2, ["Browser", "Listening", "New slate"])))
    mark("Browser"); n = kept()[0]; press("Duplicate"); time.sleep(.8); w = window(); data = file(); ok("Duplicate: a copy right after its panel, in use, with the same buttons, and one save more", (w["panels"], w["marked"], kept()[:2], data["panels"][1]["buttons"] == data["panels"][0]["buttons"]), (["Browser", "Browser 2", "Listening", "New slate"], ["Browser 2"], (n + 1, 1), True))
    ok("every change keeps the save before it", (ls(), file("panels.backup.json")["revision"]), (["panels.backup.json", "panels.json"], n)); name_("Work"); ok("another name can be typed", "Rename" in window()["on"], True); press("Rename"); time.sleep(.6); w = window(); shot(f"{OUT}/p21-3-renamed.png")
    ok("Rename: the list and the file have it", (w["panels"][1], w["marked"], kept()), ("Work", ["Work"], (n + 2, 1, ["Browser", "Work", "Listening", "New slate"]))); name_("Web"); key("ret"); time.sleep(.8); ok("Enter in the field renames too", (window()["marked"], kept()[0]), (["Web"], n + 3))
    name_("Browser"); w = window(); ok("a name that another panel has: said, and Rename is off", (w["said"], "Rename" in w["on"]), ([TAKEN], False)); key("ret"); time.sleep(.5); w = window(); ok("and Enter does nothing: the name and the reason stay to be mended", (kept()[0], w["said"], "Browser" in typed().split("|")), (n + 3, [TAKEN], True))
    name_(""); w = window(); ok("no name: said, and Rename is off", (w["said"], "Rename" in w["on"]), ([NO_NAME], False)); name_("   "); ok("only spaces: the same", (window()["said"], "Rename" in window()["on"]), ([NO_NAME], False))
    name_("12345678901234567890123456789012345"); key("ret"); time.sleep(.8); ok("more than 32 characters can't be typed, and 32 are a name", (window()["marked"], window()["said"]), (["12345678901234567890123456789012"], [])); name_("Web"); key("ret"); time.sleep(.8); name_(" Web "); ok("its own name, with spaces around it, is no change", ("Rename" in window()["on"], window()["said"]), (False, [])); close()
def delete():
    s = begin(access=False); open_(); press("Duplicate"); time.sleep(.8); before = digest(); press("Delete"); time.sleep(.8); shot(f"{OUT}/p21-4-delete.png"); ok("Delete asks, by name", "Delete the slate “Browser 2”?" in names(), True)
    press("Keep it"); time.sleep(.5); ok("Keep it: nothing changes", (window()["panels"], digest()), (["Browser", "Browser 2", "Listening"], before)); press("Delete"); time.sleep(.8); press("Delete it"); time.sleep(.8); w = window(); ok("Delete it: it is gone, and the one before it is in use", (w["panels"], w["marked"], kept()[1:]), (["Browser", "Listening"], ["Browser"], (0, ["Browser", "Listening"])))
    press("Delete"); time.sleep(.8); press("Delete it"); time.sleep(.8); w = window(); shot(f"{OUT}/p21-5-last.png"); ok("down to one: Delete is off, and the window says why", (w["panels"], w["marked"], w["count"], w["said"], "Delete" in w["on"], tiles()), (["Listening"], ["Listening"], "1 of 12 slates", [LAST], False, LISTENING)); close(); restart(); ok("after a new start too", tiles(), LISTENING)

def limit():
    """Twelve panels: the limit is explained, and every panel is as it was."""
    s = begin(access=False); once(s); open_()
    for n in range(10): press("Duplicate"); time.sleep(.6)
    w = window(); shot(f"{OUT}/p21-6-full.png"); data = file(); ok("twelve panels: no more can be added, and the window says why and what to do", (len(set(w["panels"])), w["count"], w["said"], w["on"]), (12, "12 of 12 slates", [FULL], ["Delete", "Export…"]))
    name_(""); said_ = window()["said"]; name_("x"); ok("the reason is back after a word about the name", (said_, window()["said"]), ([NO_NAME], [FULL])); edited = [p for p in data["panels"] if p["buttons"][2]["label"] == "Reload"]; ok("all of them are in the file as they were made", (len(edited), len({json.dumps(p["buttons"]) for p in edited})), (11, 1))
    name_("Twelfth"); key("ret"); time.sleep(.8); ok("renaming still works", window()["marked"], ["Twelfth"]); close(); restart(); open_(); ok("a new start has all twelve", (window()["panels"], window()["said"]), ([p["name"] for p in file()["panels"]], [FULL]))
    press("Delete"); time.sleep(.8); press("Delete it"); time.sleep(.8); w = window(); ok("one less: there is room again", (w["count"], w["said"], w["on"]), ("11 of 12 slates", [], ALL_ON)); press("Add new slate"); time.sleep(.8); ok("and the twelfth can be another one", window()["count"], "12 of 12 slates"); close()

def editor():
    """A draft is of the panel in use, and leaves the others alone."""
    s = begin(access=False); open_(); mark("Listening"); first_ = next(n for n in names() if n.startswith("Button 3,") or n.startswith("Button 4,")); press("Button 3, Next, Media" if "Button 3, Next, Media" in names() else first_); label("skip"); save(); data = file()
    ok("Save slate changes the panel in use only", ("skip" in [b["label"] for b in data["panels"][1]["buttons"]], [b["label"] for b in data["panels"][0]["buttons"]]), (True, [b.split(",")[0] for b in BROWSER])); ok("the save before is that of this panel", usable("Restore previous save"), [True])
    key("alt", "p"); time.sleep(.4); ok("and brings its button back", any("Next, Media" in n for n in names()), True); close(); press("Discard"); time.sleep(.5); open_(); mark("Browser"); ok("for another panel there is none: it wasn't changed", usable("Restore previous save"), [False])
    mark("Listening"); ok("going to another panel and back doesn't cost the save before", (usable("Restore previous save"), "Next" in [b["label"] for b in file("panels.backup.json")["panels"][1]["buttons"]]), ([True], True)); close()

def conflict():
    """A file that changed behind PointSlate's back is asked about."""
    s = begin(access=False); open_(); mark("Listening"); mark("Browser"); theirs = file(); theirs["revision"] = 7; theirs["panels"][0]["name"] = "Theirs"; put(theirs); before = digest()
    press("Duplicate"); time.sleep(.6); shot(f"{OUT}/p21-8-conflict.png"); ok("another file is there now: nothing is written, and a question", ("The saved slate has changed" in names(), digest()), (True, before)); press("Cancel"); time.sleep(.6); ok("Cancel: all as before", (window()["marked"], window()["panels"], digest()), (["Browser"], ["Browser", "Listening"], before))
    press("Duplicate"); time.sleep(.6); press("Use the saved one"); time.sleep(.8); ok("Use the saved one: the list is theirs", (window()["panels"], window()["marked"], digest()), (["Theirs", "Listening"], ["Theirs"], before))
    other = file(); other["revision"] = 9; other["panels"][1]["name"] = "Other"; put(other); press("Duplicate"); time.sleep(.6); press("Replace it"); time.sleep(.8); ok("Replace it: the change is saved over it, and theirs is the copy from before", (kept(), file("panels.backup.json")["revision"], [p["name"] for p in file("panels.backup.json")["panels"]]), ((10, 1, ["Theirs", "Theirs 2", "Listening"]), 9, ["Theirs", "Other"])); close()
def failing():
    """A change that can't be saved isn't made."""
    s = begin(access=False); open_(); mark("Listening"); before = digest(); sh(f"sudo -n chattr +i {CONFIG}/panels.json")
    try:
        press("Duplicate"); time.sleep(.8); w = window(); shot(f"{OUT}/p21-7-failed.png"); ok("the file can't be replaced: said, and nothing was made", (len(w["said"]), w["said"][0].startswith("Saving didn't work: "), w["said"][0].endswith(" Your slates are as they were."), w["panels"], digest(), ls()), (1, True, True, ["Browser", "Listening"], before, ["panels.json"])); print("     ", w["said"][0])
    finally: sh(f"sudo -n chattr -i {CONFIG}/panels.json")
    press("Duplicate"); time.sleep(.8); ok("once it can, the change is made", (len(window()["panels"]), window()["said"]), (3, [])); close()

parts = {"first": first, "switch": switch, "hold": hold, "change": change, "delete": delete, "limit": limit, "editor": editor, "conflict": conflict, "failing": failing}
__all__ = exports(parts)
if __name__ == "__main__":
    try: run(parts, sys.argv[1:])
    finally: sh(f"sudo -n chattr -i {CONFIG}/panels.json 2>/dev/null; pkill -x pointslate; rm -rf {CONFIG}"); one_screen()
