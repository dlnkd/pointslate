"""The P15 checks, with T13: what is saved survives a restart, and a full disk, a failed rename, a newer edit and a file that can't be
read leave the last good panel (see drive.py). Usage: p15.py [restart|disk|conflict|unreadable|unopened|quitting]...

"disk" mounts a small file system over PointSlate's folder and makes its file unchangeable for a while. It needs sudo -n without a password in the VM.
"""
import sys

from p14 import *

FAILED = "With Export draft you can keep the draft as a file. Your last saved slate is unchanged, and this draft is still open."
RESTORED = "This is the slate from before the last save. Save slate keeps it, and Undo brings back the other one."
NOTICE = "Your saved slates can't be read. Edit slates, in the tray icon's menu, can help."

def noticed():
    """Whether the panel said at its start that the saved ones can't be read."""
    return f"message: {NOTICE}" in log("^message")
def ls(): return sorted(sh(f"ls {CONFIG} 2>/dev/null").split())
def digest(name="panels.json"): return sh(f"sha256sum < {CONFIG}/{name}").split()[0]
def file(name="panels.json"): return json.loads(sh(f"cat {CONFIG}/{name}"))
def labels(name="panels.json"): return [b["label"] for b in file(name)["panels"][0]["buttons"]]
def put(data): sh(f"echo {base64.b64encode(json.dumps(data).encode()).decode()} | base64 -d > {CONFIG}/panels.json")
def restart(): sh("pkill -x pointslate; sleep .5"); panel()
def nth(n):
    """The button in the nth place of the draft."""
    return next(x for x in places() if x.startswith(f"Button {n},"))
def change(s, n, name):
    """Opens the editing window, if it isn't open, and gives the button in the nth place a preset."""
    if "Save slate" not in names(): edit(s)
    press(nth(n)); preset(name)
def save(): press("Save slate"); time.sleep(.8)
def done(): save(); close()
def problem(): return [n for n in names() if n.startswith("Saving didn't work:")]
def once(s):
    """A panel that was saved once, with Reload in the third place."""
    change(s, 3, "Reload"); done()

def restart_():
    """T13: a restart after commit. And the save before the last one can be had back."""
    s = begin(access=False); ok("a first start has nothing saved, and saves nothing", (ls(), log("^panels")), ([], ["panels: revision 0"]))
    once(s); ok("Save slate writes the panel", (ls(), file()["revision"], labels()[2], log("^panels")[-1]), (["panels.json"], 1, "Reload", "panels: saved revision 1"))
    restart(); ok("a new start has it", ("Reload, Ctrl+R" in names(), "Reopen tab, Ctrl+Shift+T" in names(), log("^panels")), (True, False, ["panels: revision 1"]))
    change(s, 4, "Bookmark"); done(); ok("a second save keeps the first one as the copy from before", (ls(), file()["revision"], labels()[3], labels("panels.backup.json")[3]), (["panels.backup.json", "panels.json"], 2, "Bookmark", "Find"))
    sh("pkill -9 -x pointslate"); panel(); ok("after a crash too", ("Bookmark, Ctrl+D" in names(), "Reload, Ctrl+R" in names()), (True, True))
    edit(s); ok("a new draft offers the save before the last one", (usable("Restore previous save"), usable("Undo"), usable("Save slate")), ([True], [False], [False])); key("alt", "p"); time.sleep(.4); shot(f"{OUT}/p15-1-restored.png")
    ok("Restore previous save: the draft is the slate from before, and the window says so", (short(places())[3], said(RESTORED), usable("Save slate"), usable("Restore previous save")), ("Find", True, [True], [False]))
    key("alt", "u"); time.sleep(.4); ok("Undo: the panel in use again, and nothing to save", (short(places())[3], usable("Save slate"), usable("Restore previous save")), ("Bookmark", [False], [True]))
    key("alt", "p"); time.sleep(.4); save(); ok("saved: the two have changed places", (file()["revision"], labels()[3], labels("panels.backup.json")[3]), (3, "Find", "Bookmark"))
    restart(); ok("and a new start has the one from before", ("Find, Ctrl+F" in names(), "Bookmark, Ctrl+D" in names(), "Reload, Ctrl+R" in names()), (True, False, True))

def disk():
    """T13: a full disk and a failed rename."""
    s = begin(access=False); once(s); keep = "/tmp/p15-keep"
    sh(f"rm -rf {keep}; cp -a {CONFIG} {keep} && sudo -n mount -t tmpfs -o size=16k,uid=$(id -u),gid=$(id -g),mode=700 tmpfs {CONFIG} && cp -a {keep}/. {CONFIG}/; cat /dev/zero > {CONFIG}/filler 2>/dev/null")
    try:
        before = digest(); print("      free on the small disk:", sh(f"df --output=avail -B1 {CONFIG} | tail -1"), "bytes")
        change(s, 4, "Bookmark"); save(); said_ = problem(); shot(f"{OUT}/p15-2-full.png")
        ok("full disk: the window says so, the draft stays open, and the file is as it was", (len(said_), "No space left on device" in "".join(said_), "".join(said_).endswith(FAILED), usable("Save slate"), digest()), (1, True, True, [True], before))
        save(); ok("Save again, still full: the same", (len(problem()), digest()), (1, before))
        restart(); ok("a new start has the last good panel", ("Reload, Ctrl+R" in names(), "Find, Ctrl+F" in names(), digest(), log("^panels")), (True, True, before, ["panels: revision 1"]))
        sh(f"rm {CONFIG}/filler"); change(s, 4, "Bookmark"); save(); ok("with room again, saving works", (file()["revision"], labels()[3], problem()), (2, "Bookmark", []))
    finally:
        sh(f"pkill -x pointslate; rm -rf {keep}; cp -a {CONFIG} {keep}; sudo -n umount {CONFIG}; rm -rf {CONFIG}; cp -a {keep} {CONFIG}; rm -rf {keep}")
    panel(); ok("back on the real disk, with what was saved", ("Bookmark, Ctrl+D" in names(), file()["revision"]), (True, 2)); before = digest()
    sh(f"sudo -n chattr +i {CONFIG}/panels.json")
    try:
        change(s, 5, "New window"); save(); said_ = problem(); shot(f"{OUT}/p15-3-rename.png")
        ok("the new file can't take the old one's place: said, draft open, the file and the copy from before as they were, nothing left lying around",
           (len(said_), "".join(said_).endswith(FAILED), usable("Save slate"), digest(), labels("panels.backup.json")[3], ls()), (1, True, [True], before, "Find", ["panels.backup.json", "panels.json"])); print("     ", "".join(said_))
        restart(); ok("a new start has the last good panel", ("Bookmark, Ctrl+D" in names(), "Address, Ctrl+L" in names(), digest()), (True, True, before))
    finally: sh(f"sudo -n chattr -i {CONFIG}/panels.json")
    change(s, 5, "New window"); save(); ok("once it can, saving works, and nothing is left lying around", (file()["revision"], labels()[4], ls()), (3, "New window", ["panels.backup.json", "panels.json"]))

def conflict():
    """T13: a newer edit. Somebody else saved while the editor was open."""
    s = begin(access=False); once(s); change(s, 4, "Bookmark")
    theirs = file(); theirs["revision"] = 5; theirs["panels"][0]["buttons"][0]["label"] = "Theirs"; put(theirs); before = digest()
    save(); shot(f"{OUT}/p15-4-conflict.png"); ok("Save doesn't write, and asks", ("The saved slate has changed" in names(), digest(), "Save slate" in names()), (True, before, True))
    press("Keep editing"); ok("Keep editing: the draft is there, the file as it was", (short(places())[3], digest()), ("Bookmark", before))
    save(); press("Use the saved one"); time.sleep(.6); ok("Use the saved one: the panel is theirs, the draft is gone, nothing was written", ("Theirs, Ctrl+T" in names(), "Bookmark, Ctrl+D" in names(), digest()), (True, False, before))
    restart(); ok("and after a new start", ("Theirs, Ctrl+T" in names(), log("^panels")), (True, ["panels: revision 5"]))
    change(s, 4, "Bookmark"); other = file(); other["revision"] = 9; other["panels"][0]["buttons"][0]["label"] = "Other"; put(other)
    save(); ok("again a newer one", "The saved slate has changed" in names(), True); press("Replace it"); time.sleep(.8)
    ok("Replace it: the draft is saved, and theirs is kept as the copy from before", (file()["revision"], labels()[0], labels()[3], labels("panels.backup.json")[0], file("panels.backup.json")["revision"]), (10, "Theirs", "Bookmark", "Other", 9))
    restart(); ok("and after a new start", ("Bookmark, Ctrl+D" in names(), "Theirs, Ctrl+T" in names()), (True, True))
    # The same number on another file doesn't make it the same file.
    change(s, 5, "New window"); twin = file(); twin["panels"][0]["buttons"][0]["label"] = "Twin"; put(twin); before = digest()
    save(); ok("another file with the same revision number: asked about too, and nothing written", ("The saved slate has changed" in names(), digest()), (True, before)); press("Keep editing"); close(); press("Discard"); time.sleep(.6)

def unreadable():
    """T13: a truncated main file, and one from a newer version. Never overwritten unasked, and kept when it is replaced."""
    cases = {"cut off": (f"truncate -s 300 {CONFIG}/panels.json", "is damaged"),
             "from a newer version": (f"""sed -i '0,/"version": *1/s//"version": 99/' {CONFIG}/panels.json""", "was written by a newer version of PointSlate")}
    for n, (case, (damage, why)) in enumerate(cases.items()):
        s = begin(access=False); once(s); change(s, 4, "Bookmark"); done(); sh("pkill -x pointslate; sleep .5"); sh(damage); broken = digest(); panel(); shot(f"{OUT}/p15-5-unreadable-{n}.png")
        ok(f"{case}: a start shows the save before it, says so, and leaves the file alone", ("Reload, Ctrl+R" in names(), "Bookmark, Ctrl+D" in names(), noticed(), digest(), log("^panels")),
           (True, False, True, broken, ["panels: revision 1, in place of a file that can't be read"]))
        edit(s); shot(f"{OUT}/p15-6-explained-{n}.png"); want = f"The file with your saved slate {why}. This is the one from before the last save. Save slate puts it in the file's place."
        ok("the window says what is wrong and what can be done, and Save is on", (said(want), usable("Save slate")), (True, [True])); key("alt", "c"); time.sleep(.6)
        ok("looking and closing writes nothing", ("Save slate" in names(), digest()), (False, broken))
        edit(s); save(); shot(f"{OUT}/p15-7-question-{n}.png"); ok("Save slate asks first", ("The saved slate can't be read" in names(), digest()), (True, broken)); press("Keep editing"); ok("Keep editing: nothing written", digest(), broken)
        save(); press("Save anyway"); time.sleep(.8)
        ok("Save anyway: the panel is saved, and the unreadable file is kept under another name", (ls(), digest("panels.unreadable-1.json"), labels()[2:4], labels("panels.backup.json")[2:4]),
           (["panels.backup.json", "panels.json", "panels.unreadable-1.json"], broken, ["Reload", "Find"], ["Reload", "Find"]))
        restart(); ok("a new start is fine again", ("Reload, Ctrl+R" in names(), noticed(), log("^panels")), (True, False, ["panels: revision 2"]))
    s = begin(access=False); once(s); sh("pkill -x pointslate; sleep .5"); sh(f"truncate -s 300 {CONFIG}/panels.json"); broken = digest(); panel()
    ok("cut off, and there is no save before it: the panel that PointSlate starts with", ("Reopen tab, Ctrl+Shift+T" in names(), noticed(), digest()), (True, True, broken))
    edit(s); ok("and the window says so", said("The file with your saved slate is damaged. This is the slate that PointSlate starts with. Save slate puts it in the file's place."), True); key("alt", "c"); time.sleep(.5)
    ok("still nothing written", (ls(), digest()), (["panels.json"], broken))
def unopened():
    """A file that the system doesn't let PointSlate open."""
    s = begin(access=False); once(s); change(s, 4, "Bookmark"); done(); sh("pkill -x pointslate; sleep .5"); sh(f"chmod 000 {CONFIG}/panels.json"); panel()
    try:
        ok("a file that can't be opened: the save before it, and the panel says so", ("Reload, Ctrl+R" in names(), "Bookmark, Ctrl+D" in names(), noticed()), (True, False, True))
        edit(s); ok("the window says so", said("The file with your saved slate can't be opened. This is the one from before the last save. Save slate puts it in the file's place."), True)
        save(); ok("Save slate asks first", "The saved slate can't be read" in names(), True); press("Save anyway"); time.sleep(.8)
        ok("Save anyway: saved, and the file that can't be opened has another name now", (ls(), labels()[2:4], sh(f"stat -c %a {CONFIG}/panels.unreadable-1.json")), (["panels.backup.json", "panels.json", "panels.unreadable-1.json"], ["Reload", "Find"], "0"))
    finally: sh(f"chmod 600 {CONFIG}/panels.unreadable-1.json {CONFIG}/panels.json 2>/dev/null")
    ok("and it is the file from before, whole", [b["label"] for b in file("panels.unreadable-1.json")["panels"][0]["buttons"]][2:4], ["Reload", "Bookmark"])

def quitting():
    """Quit asks before a changed draft is lost."""
    s = begin(access=False); change(s, 3, "Reload"); press("Quit PointSlate"); time.sleep(.8); shot(f"{OUT}/p15-8-quit.png")
    ok("Quit with a changed draft asks", ("Quit without saving?" in names(), sh("pgrep -x -c pointslate")), (True, "1")); press("Keep editing")
    ok("Keep editing: still there, with the draft", (short(places())[2], sh("pgrep -x -c pointslate")), ("Reload", "1"))
    press("Quit PointSlate"); time.sleep(.6); ok("Quit again asks again", "Quit without saving?" in names(), True); press("Quit without saving"); time.sleep(1)
    ok("Quit: PointSlate ends, and nothing was saved", (sh("pgrep -x pointslate"), ls()), ("", []))
    panel(); menu(); press("Quit PointSlate"); time.sleep(1); ok("with nothing changed, Quit doesn't ask", sh("pgrep -x pointslate"), "")

parts = {"restart": restart_, "disk": disk, "conflict": conflict, "unreadable": unreadable, "unopened": unopened, "quitting": quitting}
__all__ = exports(parts)
if __name__ == "__main__":
    try: run(parts, sys.argv[1:])
    finally: one_screen()
