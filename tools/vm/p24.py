"""The P24 checks: what a tester is given is whole and names one build, a new user gets from the folder to an installed PointSlate with
the quick start's own commands, the first minute and the tasks go as the pages say, the build says that it is a test build, and
removing it leaves nothing (see drive.py).
Usage: p24.py [kit|follow|minute|tasks|pictures]...     with PS_RUN="flatpak run com.dlnkd.PointSlate" and PS_KIT=<the folder for testers>

PS_KIT is a folder that tools/kit.py made, on this server. Its build has to be the one that is installed in the VM, as
~/PointSlate-test.flatpak. "follow" makes a user in the VM and removes it again, and downloads the runtime for it.
"tasks" and "pictures" use Firefox in the VM, with a profile of its own and pages from the VM itself.
"""
import hashlib
import sys

import drive
import p13
import p14
import p20a
import p22
from p21 import *

# The tool that makes the folder: what it counts as a place that is still open, and how it writes a page into the folder.
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import kit as kit_tool  # noqa: E402
TREE = {"Consent.md": "tester/Consent.md", "Quick-Start.md": "tester/Quick-Start.md", "Report.md": "tester/Report.md", "Tasks.md": "tester/Tasks.md", "Third-Party.md": "third-party.md"}
DOCS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../docs")

KIT = os.environ.get("PS_KIT", "")
THERE = "/tmp/kit"
PAGES = ["Consent.md", "Quick-Start.md", "Report.md", "Tasks.md", "Third-Party.md"]
APP = "com.dlnkd.PointSlate"
ENTRY = f"$HOME/.local/share/flatpak/exports/share/applications/{APP}.desktop"
PREVIEW = "Ctrl+Shift+T reopens the last closed tab in Firefox. Nothing was sent. To use it, press Enable."
SENT = "Sent Ctrl+Shift+T."
# A page that tells its server when it is loaded, and nothing else: so a tab that comes back shows in that server's log. Each time under another
# address, or the browser would take the answer that it kept from the first time.
PAGE = "<title>{0}</title><body style='font:28px sans-serif;margin:3em'><h1>Page {0}</h1><p>A page for trying PointSlate.</p><script>fetch('/loaded-{0}?' + Date.now())</script>"

def build():
    """The test build in the folder: its file's name, and its SHA-256."""
    files = [name for name in os.listdir(KIT) if name.endswith(".flatpak")]; assert len(files) == 1, files
    return files[0], hashlib.sha256(open(os.path.join(KIT, files[0]), "rb").read()).hexdigest()
def page(name): return open(os.path.join(KIT, name)).read()
def commands(name):
    """The commands that a page tells its reader to type, by the heading they are under: the lines that are set apart with four spaces."""
    found, under = {}, None
    for line in page(name).splitlines():
        if line.startswith("## "): under = line[3:]
        elif line.startswith("    ") and line.strip() and under: found.setdefault(under, []).append(line.strip())
    return found
def quoted(name="Quick-Start.md"):
    """What a page says that Flatpak asks, word for word, by the heading it is under."""
    return {heading: re.findall(r"`([^`\n]*\[[Yy]/[Nn]\]:)`", text) for heading, text in re.findall(r"^## ([^\n]+)\n(.*?)(?=^## |\Z)", page(name), re.M | re.S)}
def put():
    """Puts the folder into the VM, where the new user can read it, as a download would be."""
    sh(f"rm -rf {THERE}"); subprocess.run(["scp", "-q", "-r", *SSH[1:-1], KIT, f"{HOST}:{THERE}"], check=True); sh(f"chmod -R a+rX {THERE}")
def in_folder(command, wait=300): return p22.as_new(f"sh -c 'cd {THERE} && {command}'", wait=wait)
def loaded():
    """Which pages Firefox has loaded, in order, by what they told their server."""
    return [line.split("/loaded-")[1].split("?")[0] for line in sh("grep -a 'GET /loaded-' ps/web.log").splitlines()]
def firefox(*pages):
    """Firefox with nothing of anybody's in it, as the tasks say, and these pages in tabs. They come from the VM itself."""
    sh("pkill -x receiver; pkill firefox; pkill -f 'http[.]server 8099'; sleep .5; rm -rf ps/web ps/ffprofile; mkdir -p ps/web ps/ffprofile; "
       "printf 'user_pref(\"browser.aboutwelcome.enabled\",false);user_pref(\"datareporting.policy.dataSubmissionEnabled\",false);user_pref(\"termsofuse.bypassNotification\",true);user_pref(\"browser.startup.homepage_override.mstone\",\"ignore\");' > ps/ffprofile/user.js")
    for name in pages: sh(f"echo {base64.b64encode(PAGE.format(name).encode()).decode()} | base64 -d > ps/web/{name}.html")
    drive.start("python3 -m http.server 8099 --bind 127.0.0.1 --directory $HOME/ps/web", "$HOME/ps/web.log")
    drive.start("firefox --no-remote --profile $HOME/ps/ffprofile " + " ".join(f"http://127.0.0.1:8099/{name}.html" for name in pages), "/dev/null"); time.sleep(14)
def there():
    """Waits until the panel is on the screen. That takes under a second by itself, and longer while the desktop is busy with something else that starts."""
    for _ in range(25):
        if "Preview only. Enable shortcuts" in names(): break
        time.sleep(1)
    time.sleep(1)
def up(): panel(); there()
def no_firefox(): sh("pkill firefox; pkill -f 'http[.]server 8099'; sleep .5; rm -rf ps/ffprofile ps/web")

def kit():
    """What a tester is given: the build, its sum, and five pages that name this build and no other, and lead to each other."""
    name, digest = build(); stem = name[:-len(".flatpak")]
    open_ = [place for p in PAGES[:4] for place in kit_tool.OPEN.findall(page(p))]
    ok("the folder's five pages are the ones in the repository as it is now, byte for byte, but for the one link that the folder needs otherwise",
       [p for p in PAGES if page(p) != kit_tool.for_folder(open(os.path.join(DOCS, TREE[p])).read())], [])
    ok("in the folder: the test build, its sum, and the five pages. And a file that says the folder isn't ready, exactly while a page still has a place for dlnkd to fill in",
       sorted(os.listdir(KIT)), sorted([name, name + ".sha256"] + PAGES + (["NOT-READY.txt"] if open_ else [])))
    ok("the file is called a test build, and its sum is the one next to it and the one that the quick start says it has to print",
       (name.startswith("PointSlate-test-"), open(os.path.join(KIT, name + ".sha256")).read().split(), f"It has to print `{digest}`" in page("Quick-Start.md")), (True, [digest, name], True))
    ok("it is the file that the other checks install in the VM, and the program that is installed there is of the commit that the file's name ends with",
       (sh("sha256sum < $HOME/PointSlate-test.flatpak").split()[0], stem.endswith(sh(f"flatpak run {APP} --version").split()[-1].strip("()")[:7])), (digest, True))
    # Every mention of a test build, with or without the file's ending, and whatever follows it.
    named = {p: sorted({m[:m.index(".flatpak")] if ".flatpak" in m else m.rstrip(".") for m in re.findall(r"PointSlate-test-[0-9A-Za-z._-]+", page(p))}) for p in PAGES}
    ok("every page for testers that names a test build names this one, and the four that a tester reads all do", (named, sorted(set(re.findall(r"\b[0-9a-f]{64}\b", "".join(page(p) for p in PAGES))))),
       ({p: ([] if p == "Third-Party.md" else [stem]) for p in PAGES}, [digest]))
    links = {p: sorted({target.split("#")[0] for target in re.findall(r"\]\(([^)]+)\)", page(p)) if not target.startswith("http")}) for p in PAGES}
    ok("every link in them leads to a page in the folder", [(p, target) for p, targets in links.items() for target in targets if not os.path.isfile(os.path.join(KIT, target))], [])
    ok("each of the four that a tester reads says at its top that it is for this test build", [p for p in ("Consent.md", "Quick-Start.md", "Report.md", "Tasks.md") if f"test build `{name}`" not in "\n".join(page(p).splitlines()[:4])], [])
    ok("the quick start has what the task asks of a setup guide: what is needed, how to install, the known issues, a newer build, and how to remove it",
       [heading for heading in ("What you need", "Check the file", "Install and start", "The first minute", "Known issues", "A newer test build", "Remove it") if f"## {heading}" not in page("Quick-Start.md")], [])
    ok("nothing in them is about this server, its user or the VM", sorted(set(re.findall(r"/home/\w+|tester@|192\.168\.\d+\.\d+|~/claude|pointslate-builds", "".join(page(p) for p in PAGES)))), [])
    print(f"      still for dlnkd to decide or fill in, in square brackets: {len(open_)} places. Until then the folder is for trying, not for handing out", flush=True)

def follow():
    """A new user, who has never used Flatpak, with the folder and the quick start: the commands are typed as the page has them, and what Flatpak asks is what the page says it asks."""
    name, digest = build(); told = commands("Quick-Start.md"); quick = page("Quick-Start.md")
    ok("the page's commands: one to check the file, one to install, one to start, one to remove", (told.get("Check the file"), told.get("Install and start"), "`flatpak run com.dlnkd.PointSlate`" in quick, told.get("Remove it")),
       ([f"sha256sum {name}"], [f"flatpak install --user {name}"], True, [f"flatpak uninstall --user --delete-data {APP}"]))
    try:
        put(); p22.answering(); ok("a new user, in no group but its own, who has never used Flatpak", p22.new_user(), (p22.USER, ""))
        said, ended = in_folder(told["Check the file"][0]); ok("the page's command to check the file prints the sum that the page names", (said.split()[:1], ended), ([digest], 0))
        said, ended = in_folder("python3 /tmp/answer.py " + told["Install and start"][0], wait=1500); asked = p22.questions(said)
        # What the page says that Flatpak asks, word for word: under "Install and start" three things, under "Remove it" two.
        ok("the page's command to install: Flatpak asks the three things that the page lists, in that order, and Enter says yes to each", (ended, asked, len(asked)), (0, quoted()["Install and start"], 3))
        ok("before its list, Flatpak shows what PointSlate may do, as the page says: wayland, and dbus access to media players", ("wayland" in said, "dbus access" in said, "org.mpris.MediaPlayer2.*" in said), (True, True, True))
        ok("PointSlate is installed for that user, with nothing asked that needs an administrator", (APP in p22.as_new("flatpak list --user --app")[0], bool(re.search(r"password|polkit|authenticat", said, re.I))), (True, False))
        sh(f"sudo -u {p22.USER} mkdir -p /home/{p22.USER}/.var/app/{APP}/config/pointslate"); said, ended = in_folder("timeout 120 python3 /tmp/answer.py " + told["Remove it"][0])
        # This user has no session to run PointSlate in, so the folder that PointSlate would keep its files in is made here by hand. With what PointSlate really saved, the tasks' part removes it.
        ok("the page's command to remove it: Flatpak asks the two things that the page lists, Enter and y answer them, and PointSlate and the folder for its files are gone",
           (p22.questions(said), p22.as_new("flatpak list --user --app")[0], sh(f"sudo ls /home/{p22.USER}/.var/app 2>/dev/null")), (quoted()["Remove it"], "", ""))
    finally:
        sh(f"sudo pkill -9 -u {p22.USER}; sleep 1; sudo userdel -r {p22.USER} 2> /dev/null; rm -rf {THERE} /tmp/answer.py")
    ok("the user is gone again", sh(f"id {p22.USER} > /dev/null 2>&1; echo $?"), "1")

def minute():
    """The quick start's first minute, step by step, from the folder: installed with the page's command, started from the menu under its label, preview, the permission, the first shortcut, and a new start."""
    name, digest = build(); told = commands("Quick-Start.md"); put(); layouts("us")
    sh(f"pkill -x pointslate; pkill -x receiver; pkill firefox; flatpak uninstall --user -y --delete-data {APP} > /dev/null 2>&1; rm -rf $HOME/.var/app/{APP}")
    said = sh(f"cd {THERE} && " + told["Install and start"][0].replace("install --user", "install --user -y") + " 2>&1; echo exit=$?")
    ok("installed from the folder with the page's command, with nothing kept from before", (said.splitlines()[-1], p22.apps(), sh(f"ls $HOME/.var/app/{APP} 2>/dev/null")), ("exit=0", APP, ""))
    ok("it says that it is a test build where a person meets it: in the desktop's menu, and in its file's name. Asked, it names its commit, as the file's name ends",
       (sh(f"grep '^Name=' {ENTRY}"), name.startswith("PointSlate-test-"), name[:-len(".flatpak")].endswith(sh(f"flatpak run {APP} --version").split()[-1].strip("()")[:7])), ("Name=PointSlate (test build)", True, True))
    drive.start("$HOME/ps/receiver", "$HOME/ps/receiver.log"); time.sleep(2.5); p13.count = 0
    for _ in range(2):
        # The key that opens the desktop's menu doesn't always open it at the first press here. A person presses it again.
        key("meta_l"); time.sleep(2); text("pointslate"); time.sleep(2.5); shot(f"{OUT}/p24-1-menu.png"); key("ret"); time.sleep(3)
        if sh("pgrep -x -c pointslate") == "1": break
        key("esc"); time.sleep(.5); key("ctrl", "a"); key("backspace"); time.sleep(.5)
    ok("typed into the desktop's menu, its name starts it", sh("pgrep -x -c pointslate"), "1"); there()
    click(400, 200); keys(); s = where(); click(*s["reopen"]); time.sleep(.5)
    ok("step 1: the panel starts as a preview. A button says what it would do, and nothing is sent", (PREVIEW in names(), "Preview only. Enable shortcuts" in names(), keys()), (True, True, []))
    click(*s["status"]); time.sleep(1.2); explained = [n for n in names() if n.startswith("To press shortcuts for you")]; key("tab"); key("ret"); time.sleep(2.5); asks = portal("request"); shot(f"{OUT}/p24-2-question.png"); key("alt", "a"); time.sleep(1.8)
    ok("step 2: Preview · Enable opens a window that explains the permission, and Enable shortcuts there brings the desktop's question", (len(explained), asks), (1, 1))
    click(400, 200); click(*s["reopen"]); time.sleep(.5); before = keys(); click(*s["status"]); time.sleep(.3)
    ok("step 3: allowed, the panel is paused and sends nothing. Paused · Arm makes it Ready", (before, "Ready. Pause the panel" in names()), ([], True))
    click(*s["reopen"]); time.sleep(.5); ok("step 4: Reopen tab presses Ctrl+Shift+T in the window that has the keyboard, and the panel says that it sent it", (keys(), SENT in names()), (CTRL_SHIFT_T, True))
    click(*s["status"]); time.sleep(.3); click(*s["reopen"]); time.sleep(.5); ok("Ready pauses the panel again, and then nothing is sent", ("Paused. Arm the panel" in names(), keys()), (True, []))
    quit_app(s); panel(); click(400, 200); click(*s["reopen"]); time.sleep(.5)
    ok("after Quit and a new start the panel is a preview again, as the page says", (PREVIEW in names(), keys(), portal("session")), (True, [], 0))
    sh(f"rm -rf {THERE}")

def tasks():
    """The tasks for testers, 3 and 4, as their page words them: a closed tab comes back in a real browser, and a button that was moved and changed is still so after Quit and a new start."""
    layouts("us"); sh(f"pkill -x pointslate; pkill -x receiver; pkill firefox; rm -rf {STATE} {CONFIG}"); told = commands("Tasks.md").get("Before you start", [])
    # The tasks' own command for a browser with nothing of the tester's in it, as it is written there.
    own = sh("ls -A $HOME/.mozilla/firefox 2>/dev/null"); drive.start(told[0] if told else "false", "/dev/null"); time.sleep(12); running = sh("pgrep -a firefox | grep -o -- '--profile [^ ]*' | sort -u")
    ok("the tasks' command starts a browser with a profile of its own, which was empty, and leaves the tester's own alone", (told, bool(re.fullmatch(r"--profile /tmp/tmp\.\w+", running)), sh("ls -A $HOME/.mozilla/firefox 2>/dev/null")), (['firefox --no-remote --profile "$(mktemp -d)"'], True, own))
    sh("pkill firefox; sleep 1; " + (f"rm -rf {running.split()[-1]}" if re.fullmatch(r"--profile /tmp/tmp\.\w+", running) else "true"))
    # The same, with pages from the VM in three tabs, and without the questions that this browser asks at a first start.
    firefox("one", "two", "three")
    try:
        up(); s = where(); first = loaded(); ok("a browser with nothing of anybody's in it, and three tabs", sorted(first), ["one", "three", "two"])
        click(500, 420); time.sleep(.5); key("ctrl", "w"); time.sleep(1.2)
        request("allow"); click(500, 420); time.sleep(.4); click(*s["status"]); time.sleep(.3); click(*s["reopen"]); time.sleep(2.5); again = loaded()[len(first):]; shot(f"{OUT}/p24-3-reopened.png")
        ok("task 3: a tab is closed. Enable, the desktop's question, back to the browser, Arm, and Reopen tab: the tab that was closed is loaded again, and no other", (len(again), set(again) <= set(first), SENT in names()), (1, True, True))
    finally: no_firefox()
    # Task 4, with the panel as task 3 left it.
    drive.start("$HOME/ps/receiver", "$HOME/ps/receiver.log"); time.sleep(2.5); p13.count = 0; p14.edit(s); box = p14.draft_box(); click(*p14.cell(box, 3)); time.sleep(.3); p14.press("Move"); click(*p14.cell(box, 0)); time.sleep(.7)
    p14.press(p14.the("Find")); p14.label("search"); act("Rose"); time.sleep(.3); p14.press("Save panel"); time.sleep(.8); quit_app(s); gone = sh("pgrep -x -c pointslate"); panel(); shot(f"{OUT}/p24-4-kept.png")
    # Where each button is: in the file by its place, and on the panel by where a screen reader is told that it is.
    kept_ = {b["label"]: (b["slot"], b["color"]) for b in file()["panels"][0]["buttons"]}; at = {t["name"]: (t["y"], t["x"]) for t in p20a.parts_("PointSlate") if t["name"] in tiles()}
    ok("task 4: a button is moved, and gets another label and color. Saved, and after Quit and a new start the change is there: in the file, and on the panel, where the button is first and the one that it changed places with is fourth",
       (gone, kept_.get("search"), kept_.get("New tab"), sorted(at, key=at.get)[0], sorted(at, key=at.get)[3]), ("0", (0, "rose"), (3, "mint"), "search, Ctrl+F", "New tab, Ctrl+T"))
    # The quick start's command to remove it, as it is written, with PointSlate ended first and with what it saved in task 4 still there.
    quit_app(s); ended = sh("pgrep -x -c pointslate"); had = ls(); p22.answering(); said = p22.plain(sh("timeout 120 python3 /tmp/answer.py " + commands("Quick-Start.md")["Remove it"][0] + " 2>&1; echo exit=$?"))
    left = (p22.apps(), sh(f"ls -d $HOME/.var/app/{APP} 2>/dev/null")); sh("rm -f /tmp/answer.py; flatpak install --user -y $HOME/PointSlate-test.flatpak > /dev/null 2>&1")
    ok("the quick start's command to remove it, in a session, with PointSlate ended: Flatpak asks the two things that the page lists, it ends well, and PointSlate and the panels that it saved are gone",
       (ended, had, p22.questions(said), said.splitlines()[-1], left), ("0", ["panels.json"], quoted()["Remove it"], "exit=0", ("", "")))

def pictures():
    """Two pictures of this build for the draft of the project page: the panel over a browser, and the editor."""
    layouts("us"); sh(f"pkill -x pointslate; rm -rf {STATE} {CONFIG}"); firefox("one", "two", "three")
    try:
        up(); s = where(); move(700, 300); time.sleep(.5); shot(f"{OUT}/p24-site-panel.png")
        ok("the panel over a browser with a page in it, for the project page", (sorted(loaded()), s["box"][2] - s["box"][0] > 400, "Preview only. Enable shortcuts" in names()), (["one", "three", "two"], True, True))
    finally: no_firefox()
    p14.edit(s); p14.press(p14.B[2]); move(700, 120); time.sleep(.5); shot(f"{OUT}/p24-site-editor.png"); box = p14.draft_box()
    ok("and the editor with a button selected", (box[2] - box[0] > 300, "Save panel" in names(), "Sends Ctrl+Shift+T to the window with the keyboard." in names()), (True, True, True)); key("alt", "c"); time.sleep(.6)

parts = {"kit": kit, "follow": follow, "minute": minute, "tasks": tasks, "pictures": pictures}
__all__ = exports(parts)
if __name__ == "__main__":
    if "flatpak" not in RUN or not os.path.isdir(KIT): raise SystemExit(__doc__)
    try: run(parts, sys.argv[1:])
    finally: sh(f"pkill -x pointslate; pkill firefox; pkill -f 'http[.]server 8099'; rm -rf {CONFIG} {STATE} {THERE} ps/web ps/ffprofile /tmp/answer.py; flatpak info --user {APP} > /dev/null 2>&1 || flatpak install --user -y $HOME/PointSlate-test.flatpak > /dev/null 2>&1"); one_screen()
