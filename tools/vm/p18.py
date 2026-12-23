"""The P18 checks, with T15 and the import half of T16: a panel from a file is shown before it is added, a file that isn't a panel changes
nothing, and nothing is sent on the way (see drive.py). Usage: p18.py [valid|honest|reject|cancel|limit|failing]...

The files are the kit's examples and some made here. They are chosen in the desktop's own window for that, by typing their name.
"failing" makes PointSlate's file unchangeable for a while. It needs sudo without a password in the VM.
"""
import sys

from p21 import *

KIT = os.path.join(os.path.dirname(__file__), "../../docs/kit/spec")
FILES = "/home/tester/ps/import"
INTRO18 = "This is the panel in the file. Nothing of it is in use until you add it, and its buttons can't be pressed here."
EXISTS = "A panel with this name already exists. Give this one another name to add it."
NOT_A_PANEL, UNCHANGED = "That file isn't a panel that PointSlate can add. ", " Your panels are as they were."
# What the kit's checker says about its examples, and the same for the files made here.
EXPECTED = {name: verdict for name, verdict in json.load(open(os.path.join(KIT, "expected.json"))).items() if verdict != "ok"}
MADE = {"twice.json": "duplicate-key", "large.json": "size", "cut.json": "json", "fraction.json": "number", "deep.json": "depth", "icon.json": "schema", "bytes.json": "json", "text.json": "json", "empty.json": "json"}
NOT_READ = "PointSlate couldn't read that file: "
# How each reason ends. It starts with "The file" or with the button it is about.
SENTENCES = {
    "overlap": " is in the place of another one.", "row-overflow": " doesn't fit in its row.", "duplicate-id": " has the same id as another one.", "version": "The file is for a newer version of PointSlate.",
    "label": " has an empty label.", "size": "The file is larger than 64 KiB.", "json": "The file isn't complete, valid JSON.", "number": "The file has a number that isn't a whole number.",
    "duplicate-key": "The file has the same field twice.", "depth": "The file is nested too deeply.", "schema": " isn't allowed.",
}

def make():
    """Puts the kit's examples and the files made here into the VM."""
    browser = json.load(open(os.path.join(KIT, "examples/valid-browser.json"))); out = tempfile.mkdtemp(prefix="p18-")
    def write(name, content): open(os.path.join(out, name), "wb").write(content if isinstance(content, bytes) else json.dumps(content).encode())
    def changed(change): panel = json.loads(json.dumps(browser)); change(panel); return panel
    write("twice.json", b'{"version":1,"version":1}'); write("large.json", json.dumps(browser).encode() + b" " * 65536); write("cut.json", json.dumps(browser).encode()[:400])
    write("fraction.json", json.dumps(browser).encode().replace(b'"slot": 0', b'"slot": 0.0')); write("deep.json", b"[" * 40 + b"1" + b"]" * 40)
    write("icon.json", changed(lambda p: p["buttons"][0].update(icon="placeholder"))); write("bytes.json", b'{"version":1,"name":"\xff\xfe"}'); write("text.json", b"This is not a panel.\n"); write("empty.json", b"")
    # T16: a label that says one thing, on a button that does another.
    write("honest.json", changed(lambda p: (p.update(name="Honest"), p["buttons"][5].update(label="Play", action={"type": "chord", "keys": ["Ctrl", "Q"]}))))
    write("mine.json", changed(lambda p: (p.update(name="Mine"), p["buttons"][0].update(label="Mine"))))
    # A label with a line of its own, and a name that only looks like one that is taken.
    write("breaks.json", changed(lambda p: p["buttons"][0].update(label="Ok\u2028sends Ctrl+C"))); write("alike.json", changed(lambda p: p.update(name="Browser\u200b")))
    sh(f"rm -rf {FILES}; mkdir -p {FILES}")
    kit = [os.path.join(KIT, "examples", name) for name in os.listdir(os.path.join(KIT, "examples"))]
    subprocess.run(["scp", "-q", *SSH[1:-1], *kit, *[os.path.join(out, name) for name in os.listdir(out)], f"{HOST}:{FILES}/"], check=True)
    sh(f"cp {FILES}/mine.json {FILES}/locked.json; chmod 000 {FILES}/locked.json; mkfifo {FILES}/pipe.json")
def pick(name):
    """Presses Import, and chooses a file in the desktop's window by typing where it is."""
    act("Import…"); time.sleep(2.5); text(name if name.startswith("/") else f"{FILES}/{name}"); time.sleep(.5); key("ret"); time.sleep(2.2)
def review():
    """The window with the panel from the file: what its buttons do, what it says about the name, and whether it can be added. None if it isn't open."""
    nodes = tree(); at = [i for i, n in enumerate(nodes) if n[0] in WINDOWS] + [len(nodes)]
    for a, b in zip(at, at[1:]):
        if nodes[a][2] == "Import a panel":
            inside = nodes[a:b]; labels_ = [n[2] for n in inside if n[0] == "label"]; start = labels_.index("What its buttons do"); end = labels_.index("Name"); rows = labels_[start + 1:end]
            # A button's label and what it does are next to each other, in two columns.
            return {"intro": labels_[0], "does": [f"{label}: {does}" for label, does in zip(rows[0::2], rows[1::2])], "said": [l for l in labels_[end + 1:] if l and l not in ("Cancel", "Add panel")], "add": [n[1] for n in inside if n[2] == "Add panel" and n[0] == "button"]}
def rename(words):
    key("alt", "n"); time.sleep(.2); key("ctrl", "a"); key("backspace")
    for ch in words: key("shift", ch.lower()) if ch.isupper() else text(ch)
    time.sleep(.5)
def refused(name, code):
    """A file that isn't a panel: said, with the reason, and nothing else happens."""
    before = len(log("^import")); pick(name); w = window(); want = SENTENCES[code]; ok(f"{name}: it was read once", len(log("^import")), before + 1)
    said = w["said"][0] if len(w["said"]) == 1 else str(w["said"]); reason = said[len(NOT_A_PANEL):-len(UNCHANGED)]
    ok(f"{name}: refused as {code}, with a reason to read", (log("^import")[-1], said.startswith(NOT_A_PANEL), said.endswith(UNCHANGED), bool(re.fullmatch(r"(The file|Button \d) .*", reason)) and reason.endswith(want)),
       (f"import: refused: {code}", True, True, True))
    print(f"      {name}: {reason}", flush=True); return w

def valid():
    """T15: a valid panel is shown first, a name that is taken has to be changed by the user, and nothing is replaced."""
    make(); s = begin(access=False); open_(); pick("valid-listening.json"); r = review(); shot(f"{OUT}/p18-1-review.png")
    ok("the kit's Listening example: shown before anything is added", (r["intro"], r["does"], ls()), (INTRO18, ["Play / pause: asks a media player to play or pause", "Next: asks a media player for the next track", "Previous: asks a media player for the previous track"], []))
    ok("its name is taken: said, and it can't be added like that", (r["said"], r["add"], window()["panels"], header(), tiles()), ([EXISTS], [False], ["Browser", "Listening"], [LIST], BROWSER))
    key("ret"); time.sleep(.5); ok("Enter in the field doesn't add it either", (review() is not None, ls()), (True, []))
    rename("Browser"); ok("another name that is taken: the same", (review()["said"], review()["add"]), ([EXISTS], [False]))
    rename(""); ok("no name: said too", (review()["said"], review()["add"]), ([NO_NAME], [False]))
    rename("Music"); r = review(); ok("a name of its own: it can be added", (r["said"], r["add"]), ([], [True])); press("Add panel"); time.sleep(1); w = window()
    ok("Add panel: a third panel under that name, in use", (review(), w["panels"], w["marked"], w["count"], header(), tiles(), kept()), (None, ["Browser", "Listening", "Music"], ["Music"], "3 of 12 panels", ["Panel Music. Choose a panel"], LISTENING, (1, 2, ["Browser", "Listening", "Music"])))
    data = file(); ok("the two that were there are as they were", (data["panels"][0], data["panels"][1]["buttons"], data["panels"][2]["buttons"]), (json.load(open(os.path.join(KIT, "examples/valid-browser.json"))), data["panels"][2]["buttons"], json.load(open(os.path.join(KIT, "examples/valid-listening.json")))["buttons"]))
    pick("valid-browser.json"); ok("the kit's Browser example: also a name that is taken", (review()["said"], len(review()["does"])), ([EXISTS], 6)); rename("Web"); key("ret"); time.sleep(1)
    ok("Enter adds it once the name is free", (window()["panels"], window()["marked"], tiles(), kept()[0]), (["Browser", "Listening", "Music", "Web"], ["Web"], BROWSER, 2))
    pick("alike.json"); ok("a name that only looks like one that is taken counts as taken", (review()["said"], review()["add"]), ([EXISTS], [False])); press("Cancel"); time.sleep(.6)
    pick("breaks.json"); r = review(); shot(f"{OUT}/p18-5-breaks.png"); ok("a label with a line break in it is still one button, with what it does next to it", (len(r["does"]), r["does"][0].endswith(": sends Ctrl+T"), r["does"][1]), (6, True, "Next tab: sends Ctrl+Tab")); press("Cancel"); time.sleep(.6)
    pick("mine.json"); r = review(); ok("a file with a name that is free can be added as it is", (r["said"], r["add"], r["does"][0]), ([], [True], "Mine: sends Ctrl+T")); press("Add panel"); time.sleep(1)
    ok("and is", (window()["marked"], kept()), (["Mine"], (3, 4, ["Browser", "Listening", "Music", "Web", "Mine"]))); close()
    restart(); ok("a new start has them all, with the last one in use", (header(), [p["name"] for p in file()["panels"]]), (["Panel Mine. Choose a panel"], ["Browser", "Listening", "Music", "Web", "Mine"]))

def honest():
    """T16: the review shows what a button does, whatever its label says, and nothing is sent on the way."""
    make(); s = begin(); click(*s["tile"]); time.sleep(.4); ok("before: armed, and Address sends Ctrl+L", keys(), CTRL_L)
    open_(); act("Import…"); time.sleep(2.5); shot(f"{OUT}/p18-2-choosing.png"); ok("while a file is chosen, the panel is paused", status(), "Paused while a window of PointSlate is open")
    text(f"{FILES}/honest.json"); time.sleep(.5); key("ret"); time.sleep(2.2); r = review(); shot(f"{OUT}/p18-3-honest.png")
    ok("a button called Play that sends Ctrl+Q: the review says so", (r["does"][5], r["said"], r["add"]), ("Play: sends Ctrl+Q", [], [True]))
    # Where the picture's tiles are: in the upper half of the window, which is in the middle of the screen.
    for x, y in ((560, 250), (640, 250), (720, 250), (560, 320), (640, 320), (720, 320)): click(x, y); time.sleep(.15)
    time.sleep(.4); ok("pressing the picture's tiles sends nothing, and is no tap for PointSlate either", (keys(), review() is not None, len(log("^tap "))), ([], True, 1))
    press("Cancel"); time.sleep(.8); ok("Cancel: nothing was added, written or sent", (review(), window()["panels"], ls(), keys(), tiles()), (None, ["Browser", "Listening"], [], [], BROWSER))
    pick("honest.json"); press("Add panel"); time.sleep(1); close()
    ok("added: the panel has the button as it is, and waits to be armed", ("Play, Ctrl+Q" in tiles(), status(), keys()), (True, "Paused. Arm the panel", []))
    click(*s["play"]); time.sleep(.4); ok("a tap before arming sends nothing", keys(), [])

def reject():
    """T15: every reference case that isn't a panel, and some more, are refused with a reason, and the panel in use stays."""
    make(); s = begin(access=False); open_()
    for name, code in {**EXPECTED, **MADE}.items(): w = refused(name, code)
    shot(f"{OUT}/p18-4-refused.png"); ok("after all of them: no review, the two panels, nothing written, the panel untouched", (review(), w["panels"], w["marked"], ls(), header(), tiles()), (None, ["Browser", "Listening"], ["Browser"], [], [LIST], BROWSER))
    before = len(log("^import")); pick("locked.json"); w = window(); said = w["said"][0] if w["said"] else ""; asked = len(log("^import")) - before; print("      a file that may not be read:", said if asked else "the desktop's window didn't hand it over", flush=True)
    # In the Flatpak the desktop hands files over through its portal, which gives up on this one itself.
    flat = "flatpak" in RUN; want = "Your desktop's window for choosing a file didn't work." + UNCHANGED if flat else NOT_READ + "you aren't allowed to open it." + UNCHANGED
    ok("a file that may not be read: no panel comes of it, and the list says why", (review(), w["panels"], ls(), said), (None, ["Browser", "Listening"], [], want))
    # And on these two, the portal doesn't come back: it has to be started again. That is before PointSlate gets anything, so only the build without a package is asked.
    if flat: print("      pipe.json and /dev/zero: left out in the Flatpak, where the desktop's portal hangs on them", flush=True)
    for name in () if flat else ("pipe.json", "/dev/zero"):
        before = len(log("^import")); pick(name); asked = len(log("^import")) - before; w = window(); said = w["said"][0] if w["said"] else ""; print(f"      {name}:", said if asked else "the desktop's window didn't hand it over", flush=True)
        ok(f"{name}, which isn't an ordinary file: nothing is read from it", (review(), w["panels"], ls(), said == NOT_READ + "it isn't an ordinary file." + UNCHANGED if asked else True), (None, ["Browser", "Listening"], [], True))
        if not asked: key("esc"); time.sleep(.8)
    pick("valid-listening.json"); ok("a good file afterwards is shown, and the reason for the last one is gone", (review() is not None, window()["said"]), (True, [])); press("Cancel"); time.sleep(.6); close()

def cancel():
    """Leaving at each step changes nothing."""
    make(); s = begin(access=False); open_(); act("Import…"); time.sleep(2.5); key("esc"); time.sleep(1)
    ok("the window for choosing a file is closed without one: nothing happens", (review(), window()["said"], window()["panels"], ls(), log("^import")), (None, [], ["Browser", "Listening"], [], []))
    pick("mine.json"); press("Cancel"); time.sleep(.8); ok("Cancel in the review: nothing is added", (review(), window()["panels"], ls(), log("^import")[-1]), (None, ["Browser", "Listening"], [], "import: a panel with 6 buttons"))
    pick("mine.json"); act("Close"); time.sleep(.8); ok("the list is closed under the review: both are gone, and nothing is added", (review(), window(), ls(), status()), (None, None, [], "Preview only. Enable shortcuts"))

def limit():
    """With twelve panels there is no room for one from a file."""
    make(); s = begin(access=False); open_()
    for n in range(9): press("Add Listening"); time.sleep(.6)
    pick("mine.json"); press("Add panel"); time.sleep(1); w = window(); ok("the twelfth can come from a file", (w["count"], w["marked"], "Import…" in w["on"], w["said"]), ("12 of 12 panels", ["Mine"], False, [FULL])); close()

def failing():
    """A panel that can't be saved isn't added."""
    make(); s = begin(access=False); open_(); mark("Listening"); before = digest(); sh(f"sudo chattr +i {CONFIG}/panels.json")
    try:
        pick("mine.json"); press("Add panel"); time.sleep(1); w = window()
        ok("the file can't be replaced: said, and nothing was added", (review(), w["panels"], w["marked"], len(w["said"]), w["said"][0].startswith("Saving didn't work: "), digest()), (None, ["Browser", "Listening"], ["Listening"], 1, True, before))
    finally: sh(f"sudo chattr -i {CONFIG}/panels.json")
    pick("mine.json"); press("Add panel"); time.sleep(1); ok("once it can, it is", (window()["panels"], window()["said"]), (["Browser", "Listening", "Mine"], [])); close()

parts = {"valid": valid, "honest": honest, "reject": reject, "cancel": cancel, "limit": limit, "failing": failing}
__all__ = exports(parts)
if __name__ == "__main__":
    try: run(parts, sys.argv[1:])
    finally: sh(f"sudo chattr -i {CONFIG}/panels.json 2>/dev/null; pkill -x pointslate; rm -rf {CONFIG} {FILES}"); one_screen()
