"""The P19 checks, with the export half of T16: a panel is written to a file of the user's choice, with what the format has and nothing
else, and comes back from there as it went (see drive.py). Usage: p19.py [examples|edited|state|replace|cancel|locked|full|draft]...

Every exported file is fetched from the VM and handed to the kit's own checker and to PointSlate's own reader here, on another computer
than the one that wrote it. The reader is the small program that ./check.sh builds for tools/compare_checkers.py, so run that first.
"full" mounts a small file system, and "draft" makes PointSlate's file unchangeable for a while. They need sudo without a password in the VM.
"""
import sys

import p15
from p18 import *

sys.path.insert(0, KIT)
from check_examples import validate  # noqa: E402

PLACE = "/home/tester/ps/export"
PANEL, BUTTON = {"version", "name", "grid", "buttons"}, {"id", "slot", "span", "label", "icon", "color", "action"}
NOTHING = " Nothing was written: a file of that name is as it was. PointSlate's own panels are as they were."
NOT_WRITTEN = "Exporting didn't work: you aren't allowed to write there." + NOTHING
NO_ROOM = "Exporting didn't work: there is no room left there." + NOTHING
NO_CHOOSER = "Your desktop's window for choosing a file didn't work. Nothing was written."
DRAFT = "A copy of this draft is in the file you chose. The draft itself is still not saved."
FLAT = "flatpak" in RUN
BROWSER_DOES = ["New tab: sends Ctrl+T", "Next tab: sends Ctrl+Tab", "Reopen tab: sends Ctrl+Shift+T", "Find: sends Ctrl+F", "Address: sends Ctrl+L", "Play / pause: asks a media player to play or pause"]
LISTENING_DOES = ["Play / pause: asks a media player to play or pause", "Next: asks a media player for the next track", "Previous: asks a media player for the previous track"]

def copied(name): return f"A copy of “{name}” is in the file you chose. PointSlate's own panels are as they were."
def kit(name): return open(os.path.join(KIT, "examples", name), "rb").read()
def type_(words):
    for ch in words: key("shift", ch.lower()) if ch.isupper() else text(ch)
def export(name=None, button="Export…", answer=True):
    """Presses Export, and gives the desktop's window a name for the file, or takes the one that it offers."""
    act(button); time.sleep(2.5)
    if name: key("ctrl", "a"); type_(f"{PLACE}/{name}"); time.sleep(.5)
    if answer: key("ret"); time.sleep(2.5)
def fetch(name):
    """An exported file, as it is, from the VM."""
    out = tempfile.mkdtemp(prefix="p19-"); subprocess.run(["scp", "-q", *SSH[1:-1], f"{HOST}:{PLACE}/{name}", out], check=True); return open(os.path.join(out, name), "rb").read()
def there(): return sorted(sh(f"ls {PLACE}").split())
def sum_(name):
    """What a file is, in short. "missing" if there is none."""
    return sh(f"[ -f {PLACE}/{name} ] && sha256sum < {PLACE}/{name} || echo missing").split()[0]
def choose(name):
    """Presses Import, and chooses an exported file by typing where it is."""
    act("Import…"); time.sleep(2.5); type_(f"{PLACE}/{name}"); time.sleep(.5); key("ret"); time.sleep(2.2)
def reader(raw):
    """What PointSlate's own reader says about a file, on this computer and not on the one that wrote it: "ok" and the panel as it writes it again, or why it isn't one."""
    build = os.environ.get("PS_BUILD") or os.path.join(os.path.dirname(__file__), "../../target/release")
    out = subprocess.run([os.path.join(build, "examples/verdict")], input=len(raw).to_bytes(4, "big") + raw, capture_output=True, check=True).stdout.decode().strip()
    return ("ok", json.loads(bytes.fromhex(out[3:]))) if out.startswith("ok:") else (out, None)
def good(name, raw, example=None):
    """What every exported file has to be: a panel for the kit's checker and for PointSlate's reader, both on another computer than the one that wrote it, with the format's fields and no others, and nothing of that computer or that session."""
    data = json.loads(raw); ok(f"{name}: PointSlate's reader on this computer takes it, as the same panel", reader(raw), ("ok", data)); found = [word for word in ("/home", "tester", "fedora", "revision", "active", "corner", "screen", "player", "/run/") if word in raw.decode()]
    ok(f"{name}: the kit's checker takes it, it has the format's fields and no others, and nothing about this computer or this session",
       (validate(raw), set(data), {frozenset(b) for b in data["buttons"]}, [b["slot"] for b in data["buttons"]] == sorted(b["slot"] for b in data["buttons"]), found, len(raw) <= 65536), ("ok", PANEL, {frozenset(BUTTON)}, True, [], True))
    if example: ok(f"{name}: it is the kit's example, value for value", data, json.loads(kit(example)))
    return data
def begin19(access=False):
    sh(f"rm -rf {PLACE}; mkdir -p {PLACE}"); return begin(access=access)

def examples():
    """Both of the kit's examples go out to a file and come back as they went."""
    s = begin19(); open_(); export("browser.json"); w = window(); shot(f"{OUT}/p19-1-exported.png")
    ok("Export: said, and nothing of PointSlate's is changed or written", (w["said"], w["panels"], w["marked"], ls(), there(), log("^export")), ([copied("Browser")], ["Browser", "Listening"], ["Browser"], [], ["browser.json"], ["export: a panel with 6 buttons, 1461 bytes"]))
    good("browser.json", fetch("browser.json"), "valid-browser.json")
    mark("Listening"); export(); w = window()
    if "Listening.json" not in there(): print("      the desktop's window put it elsewhere:", sh("find /home/tester -name Listening.json -mmin -2 2> /dev/null"), flush=True)
    ok("the other panel, under the name that the desktop's window is offered: the panel's own", (w["said"], there(), log("^export")[-1]), ([copied("Listening")], ["Listening.json", "browser.json"], "export: a panel with 3 buttons, 774 bytes"))
    good("Listening.json", fetch("Listening.json"), "valid-listening.json"); close()
    # Back in, into a PointSlate that has never seen them.
    s = begin(access=False); open_(); choose("browser.json"); r = review()
    ok("the exported Browser panel, imported: every button does what it did", (r["does"], r["said"]), (BROWSER_DOES, [EXISTS])); rename("round"); press("Add panel"); time.sleep(1)
    choose("Listening.json"); r = review(); ok("and the Listening panel", (r["does"], r["said"]), (LISTENING_DOES, [EXISTS])); rename("trip"); press("Add panel"); time.sleep(1); data = file()
    ok("added, they have the buttons of the kit's examples", ([p["name"] for p in data["panels"]], data["panels"][2]["buttons"], data["panels"][3]["buttons"]), (["Browser", "Listening", "round", "trip"], json.loads(kit("valid-browser.json"))["buttons"], json.loads(kit("valid-listening.json"))["buttons"]))
    # And out again: the same files, but for the names that they were given here.
    mark("round"); name_("Browser 9"); key("ret"); time.sleep(.8); export("again.json"); back = good("again.json", fetch("again.json")); named = back["name"]; back["name"] = "Browser"
    ok("out once more under the name it has here, it is the same panel", (named, back), ("Browser 9", json.loads(kit("valid-browser.json")))); close()

def edited():
    """A panel of the user's own: the file has the buttons in the order of their places, however they were made."""
    s = begin19(); edit(s); press(nth(3)); preset("Reload"); press(nth(2)); key("alt", "r"); time.sleep(.4); press("Empty place, row 1, column 2"); key("alt", "d"); time.sleep(.6); save()
    kept_ = file()["panels"][0]["buttons"]; ok("saved: the new button is the last one that was made, in the second place", ([b["slot"] for b in kept_], kept_[-1]["label"], kept_[1]["label"]), ([0, 2, 3, 4, 5, 1], "Shortcut", "Reload"))
    open_(); export("edited.json"); raw = fetch("edited.json"); data = good("edited.json", raw)
    ok("exported: the buttons are in the order of their places, each as it is in PointSlate", ([b["label"] for b in data["buttons"]], sorted(kept_, key=lambda b: b["slot"])), (["New tab", "Shortcut", "Reload", "Find", "Address", "Play / pause"], data["buttons"]))
    export("twice.json"); ok("the same panel is the same file, byte for byte", sum_("twice.json"), sum_("edited.json"))
    choose("edited.json"); r = review(); ok("imported again, the review says what each button does", r["does"], ["New tab: sends Ctrl+T", "Shortcut: sends Ctrl+B", "Reload: sends Ctrl+R", "Find: sends Ctrl+F", "Address: sends Ctrl+L", "Play / pause: asks a media player to play or pause"])
    rename("mine"); press("Add panel"); time.sleep(1); ok("and the panel that comes of it has the same buttons", file()["panels"][2]["buttons"], data["buttons"]); close()

def state():
    """Nothing of this session or this computer is in the file: the same panel is the same file whatever else has changed."""
    s = begin19(access=True); click(*s["tile"]); time.sleep(.4); ok("before: armed, and Address sends Ctrl+L", keys(), CTRL_L)
    open_(); ok("while the list is open the panel is paused", status(), "Paused while a window of PointSlate is open"); export("first.json"); close(); before = sum_("first.json")
    ok("the export is there, and afterwards the panel waits to be armed", (before != "missing", status()), (True, "Paused. Arm the panel")); click(*s["tile"]); time.sleep(.4); ok("a tap sends nothing before that", keys(), [])
    # Another panel in use and back, another corner and size, and armed again.
    open_(); mark("Listening"); mark("Browser"); close(); choose_("Top left", "Compact"); act("Paused. Arm the panel"); time.sleep(.4)
    ok("the session has changed: the panel is small, in another corner, armed, and the file of panels was written twice", (saved()["corner"], saved()["size"], status(), kept()[0]), ("top-left", "compact", "Ready. Pause the panel", 2))
    open_(); export("second.json"); close(); ok("the same panel is the same file", sum_("second.json"), before)
    good("second.json", fetch("second.json"), "valid-browser.json"); ok("no key was sent by any of it", keys(), [])

def replace():
    """A file that is there is only replaced when the user says so, in the desktop's window."""
    s = begin19(); open_(); export("same.json"); first = sum_("same.json"); mark("Listening")
    export("same.json", answer=False); key("ret"); time.sleep(1.5); shot(f"{OUT}/p19-2-replace.png")
    ok("the name of a file that is there: the desktop asks, and nothing is written meanwhile", (sum_("same.json"), len(log("^export"))), (first, 1))
    key("ret"); time.sleep(1); key("esc"); time.sleep(1.2); w = window()
    ok("its answer that changes nothing, and then leaving: the file is as it was, and PointSlate says nothing new", (sum_("same.json"), len(log("^export")), w["said"], w["marked"]), (first, 1, [], ["Listening"]))
    export("same.json", answer=False); key("ret"); time.sleep(1.5); key("alt", "o"); time.sleep(2.5); w = window()
    ok("Overwrite: the file is the other panel now", (sum_("same.json") != first, w["said"], log("^export")[-1]), (True, [copied("Listening")], "export: a panel with 3 buttons, 774 bytes"))
    good("same.json", fetch("same.json"), "valid-listening.json"); close()

def cancel():
    """Leaving the desktop's window without a place for the file changes nothing."""
    s = begin19(); open_(); act("Export…"); time.sleep(2.5); key("esc"); time.sleep(1.2); w = window()
    ok("closed without a name: no file, nothing said, nothing logged", (there(), w["said"], log("^export"), ls()), ([], [], [], [])); close()
    ok("and the panel is as it was", (status(), tiles()), ("Preview only. Enable shortcuts", BROWSER))

def locked():
    """A place where nothing can be written: no file comes of it, and nothing of PointSlate's changes."""
    s = begin19(); sh(f"mkdir {PLACE}/shut; chmod 555 {PLACE}/shut"); open_(); before = len(log("^export")); export("shut/x.json"); shot(f"{OUT}/p19-3-locked.png"); told = len(log("^export")) - before
    w = window(); said = w["said"] if w else None; print("      a folder that can't be written to:", said if told else "the desktop's window didn't hand it over", flush=True)
    # Without a package PointSlate gets the place as it is and has to say so itself. In the Flatpak the desktop hands places over, and may give up first.
    ok("a folder that can't be written to: no file, nothing left behind, and the list says why", (sh(f"ls -A {PLACE}/shut"), said in ([NOT_WRITTEN], [NO_CHOOSER]) if FLAT else said == [NOT_WRITTEN], ls()), ("", True, []))
    if not told:
        for _ in range(3): key("esc"); time.sleep(.8)
    export("after.json"); ok("the next one works", (window()["said"], there()), ([copied("Browser")], ["after.json", "shut"])); close(); sh(f"chmod 755 {PLACE}/shut")

def full():
    """A disk without room: nothing is left behind, and a file that was there is as it was."""
    s = begin19(); small = f"{PLACE}/small"; open_(); export("old.json"); mark("Listening")
    sh(f"mkdir {small} && sudo mount -t tmpfs -o size=16k,uid=$(id -u),gid=$(id -g),mode=700 tmpfs {small} && cp {PLACE}/old.json {small}/old.json; cat /dev/zero > {small}/filler 2> /dev/null")
    try:
        before = sh(f"sha256sum < {small}/old.json").split()[0]; print("      free on the small disk:", sh(f"df --output=avail -B1 {small} | tail -1"), "bytes", flush=True)
        export("small/new.json"); w = window(); shot(f"{OUT}/p19-5-full.png"); print("     ", w["said"], flush=True)
        ok("a new file where there is no room: said, and nothing is left behind", (w["said"] == [NO_ROOM] or (FLAT and len(w["said"]) == 1 and w["said"][0].startswith("Exporting didn't work: ") and w["said"][0].endswith(NOTHING)), sorted(sh(f"ls -A {small}").split())), (True, ["filler", "old.json"]))
        export("small/old.json", answer=False); key("ret"); time.sleep(1.5); key("alt", "o"); time.sleep(2.5); w = window()
        ok("over a file that is there, with the desktop's question answered with Overwrite: the file is as it was, byte for byte", (sh(f"sha256sum < {small}/old.json").split()[0], sorted(sh(f"ls -A {small}").split()), len(w["said"]), w["said"][0].endswith(NOTHING)), (before, ["filler", "old.json"], 1, True))
        sh(f"rm {small}/filler"); export("small/old.json", answer=False); key("ret"); time.sleep(1.5); key("alt", "o"); time.sleep(2.5)
        ok("with room, it is replaced", (sh(f"sha256sum < {small}/old.json").split()[0] != before, window()["said"], sorted(sh(f"ls -A {small}").split())), (True, [copied("Listening")], ["old.json"]))
    finally: sh(f"sudo umount {small}"); close()

def draft():
    """A draft that can't be saved can be kept as a file."""
    s = begin19(); once(s); p15.change(s, 4, "Bookmark"); ok("while saving works there is no Export draft", usable("Export draft…"), []); before = digest(); sh(f"sudo chattr +i {CONFIG}/panels.json")
    try:
        save(); ok("saving fails: said, and now the draft can be exported", (len(problem()), usable("Export draft…"), digest()), (1, [True], before)); shot(f"{OUT}/p19-4-draft.png")
        ok("and the sentence about it names the button", "With Export draft you can keep the draft as a file." in problem()[0], True)
        export("draft.json", button="Export draft…"); raw = fetch("draft.json"); data = good("draft.json", raw)
        ok("the file has the draft, with the change that couldn't be saved, and the editor says that the draft is still not saved", ([b["label"] for b in data["buttons"]][2:4], DRAFT in names(), copied("Browser") in names(), "Save panel" in names(), digest()), (["Reload", "Bookmark"], True, False, True, before))
    finally: sh(f"sudo chattr -i {CONFIG}/panels.json")
    save(); ok("once the file can be written, the draft is saved as usual", (file()["revision"], labels()[3], "Save panel" in names()), (2, "Bookmark", False))
    open_(); choose("draft.json"); ok("and the exported draft is a panel that can be imported", (review()["does"][3], review()["said"]), ("Bookmark: sends Ctrl+D", [EXISTS])); press("Cancel"); time.sleep(.6); close()

def choose_(*buttons):
    """Opens the panel's own window by starting PointSlate again, presses these, and closes it."""
    sh(RUN); time.sleep(1.2)
    for b in buttons: act(b)
    act("Close"); time.sleep(.8)

parts = {"examples": examples, "edited": edited, "state": state, "replace": replace, "cancel": cancel, "locked": locked, "full": full, "draft": draft}
__all__ = exports(parts)
if __name__ == "__main__":
    try: run(parts, sys.argv[1:])
    finally: sh(f"sudo chattr -i {CONFIG}/panels.json 2>/dev/null; pkill -x pointslate; sudo umount {PLACE}/small 2>/dev/null; chmod -R u+w {PLACE} 2>/dev/null; rm -rf {CONFIG} {PLACE}"); one_screen()
