"""The P24 checks: somebody who has nothing of Flatpak gets from the file to an installed PointSlate with the commands of docs/install.md,
the first minute of docs/guide.md goes as that page says, a closed tab comes back in a real browser, and removing PointSlate leaves
nothing (see drive.py).
Usage: p24.py [fresh|follow|minute|tasks|pictures]...     with PS_RUN="flatpak run com.dlnkd.PointSlate" and PS_FILE=<the .flatpak file>

PS_FILE is a file from tools/build-flatpak.sh, on this computer, with its .sha256 next to it. It has to be the one that is installed in
the VM, as ~/PointSlate-test.flatpak. "fresh" and "follow" both download the runtime. "fresh" gives Flatpak a new folder for its user
installation, and needs no administrator. "follow" makes a user in the VM and removes it again, and does.
"tasks" and "pictures" use Firefox in the VM, with a profile of its own and pages from the VM itself.
"""
import hashlib
import sys

import drive
import p13
import p14
import p15
import p20a
import p22
from p21 import *

DOCS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../docs")
FILE = os.environ.get("PS_FILE", "")
THERE = "/tmp/pointslate-download"
APP = "com.dlnkd.PointSlate"
ENTRY = f"$HOME/.local/share/flatpak/exports/share/applications/{APP}.desktop"
# A page that tells its server when it is loaded, and nothing else: so a tab that comes back shows in that server's log. Each time under another
# address, or the browser would take the answer that it kept from the first time.
PAGE = "<title>{0}</title><body style='font:28px sans-serif;margin:3em'><h1>Page {0}</h1><p>A page for trying PointSlate.</p><script>fetch('/loaded-{0}?' + Date.now())</script>"

def build():
    """The file's name, and its SHA-256."""
    return os.path.basename(FILE), hashlib.sha256(open(FILE, "rb").read()).hexdigest()
def page(name): return re.sub(r"PointSlate-<version>-<commit>\.flatpak", os.path.basename(FILE), open(os.path.join(DOCS, name)).read())
# What Flatpak asks before it removes PointSlate and its files. docs/install.md says which of the two wants a y.
REMOVING = ["Proceed with these changes to the user installation? [Y/n]:", f"Delete data for {APP}? [y/n]:"]
def commands(name):
    """The commands that a page tells its reader to type, by the heading they are under: the lines that are set apart with four spaces."""
    found, under = {}, None
    for line in page(name).splitlines():
        if line.startswith("## "): under = line[3:]
        elif line.startswith("    ") and line.strip() and under: found.setdefault(under, []).append(line.strip())
    return found
def quoted(name="install.md"):
    """What a page says that Flatpak asks, word for word, by the heading it is under."""
    return {heading: re.findall(r"`([^`\n]*\[[Yy]/[Nn]\]:)`", text) for heading, text in re.findall(r"^## ([^\n]+)\n(.*?)(?=^## |\Z)", page(name), re.M | re.S)}
def put():
    """Puts the file and its sum into a folder in the VM, where another user can read them, as a download would be."""
    sh(f"rm -rf {THERE}; mkdir {THERE}"); subprocess.run(["scp", "-q", *SSH[1:-1], FILE, FILE + ".sha256", f"{HOST}:{THERE}/"], check=True); sh(f"chmod -R a+rX {THERE}")
def in_folder(command, wait=300): return p22.as_new(f"sh -c 'cd {THERE} && {command}'", wait=wait)
def loaded():
    """Which pages Firefox has loaded, in order, by what they told their server."""
    return [line.split("/loaded-")[1].split("?")[0] for line in sh("grep -a 'GET /loaded-' ps/web.log").splitlines()]
def firefox(*pages):
    """Firefox with nothing of anybody's in it, and these pages in tabs. They come from the VM itself."""
    sh("pkill -x receiver; pkill firefox; pkill -f 'http[.]server 8099'; sleep .5; rm -rf ps/web ps/ffprofile; mkdir -p ps/web ps/ffprofile; "
       "printf 'user_pref(\"browser.aboutwelcome.enabled\",false);user_pref(\"datareporting.policy.dataSubmissionEnabled\",false);user_pref(\"termsofuse.bypassNotification\",true);user_pref(\"browser.startup.homepage_override.mstone\",\"ignore\");' > ps/ffprofile/user.js")
    for name in pages: sh(f"echo {base64.b64encode(PAGE.format(name).encode()).decode()} | base64 -d > ps/web/{name}.html")
    drive.start("python3 -m http.server 8099 --bind 127.0.0.1 --directory $HOME/ps/web", "$HOME/ps/web.log")
    drive.start("firefox --no-remote --profile $HOME/ps/ffprofile " + " ".join(f"http://127.0.0.1:8099/{name}.html" for name in pages), "/dev/null"); time.sleep(14)
def there():
    """Waits until the panel is on the screen. That takes under a second by itself, and longer while the desktop is busy with something else that starts."""
    for _ in range(25):
        if "Reopen tab, Ctrl+Shift+T" in names(): break
        time.sleep(1)
    time.sleep(1)
def up(): panel(); there()
def no_firefox(): sh("pkill firefox; pkill -f 'http[.]server 8099'; sleep .5; rm -rf ps/ffprofile ps/web")

def fresh():
    """Somebody who has nothing of Flatpak: a new, empty folder for the user installation, and the commands of docs/install.md, as they are written there."""
    name, digest = build(); told = commands("install.md"); home = "/var/tmp/pointslate-fresh"
    inside = lambda command, wait=1500: p22.plain(sh(f"cd {THERE} && FLATPAK_USER_DIR={home} {command} 2>&1; echo exit=$?", wait=wait))
    try:
        put(); p22.answering(); sh(f"rm -rf {home}; mkdir {home}")
        ok("nothing of Flatpak is there for this user: no app, no runtime, no Flathub", inside("flatpak list --user --columns=application").splitlines() + inside("flatpak remotes --user").splitlines(), ["exit=0", "exit=0"])
        ok("the README's command to check the file says that it is whole", inside("sha256sum -c PointSlate-*.flatpak.sha256").splitlines(), [f"{name}: OK", "exit=0"])
        said = inside("python3 /tmp/answer.py " + told["Install"][1])
        ok("the page's command to install: Flatpak asks the three things that the page lists, in that order, and Enter says yes to each", (said.splitlines()[-1], p22.questions(said)), ("exit=0", quoted()["Install"]))
        ok("before its list, Flatpak shows what PointSlate may do", ("wayland" in said, "org.mpris.MediaPlayer2.*" in said, "org.kde.StatusNotifierWatcher" in said, "network" in said), (True, True, True, False))
        listed = inside("flatpak list --user --columns=application"); ok("PointSlate and its runtime are installed", (APP in listed, "org.gnome.Platform" in listed), (True, True))
        said = inside(f"flatpak run --user {APP} --version"); ok("it starts, and names the commit that the file's name ends with", name[:-len(".flatpak")].endswith(re.search(r"\(([0-9a-f]{7})", said)[1]), True)
    finally: sh(f"rm -rf {home} {THERE} /tmp/answer.py")

def follow():
    """A new user, who has never used Flatpak, with the folder and the quick start: the commands are typed as the page has them, and what Flatpak asks is what the page says it asks."""
    name, digest = build(); told = commands("install.md"); remove = told["Remove"][0].replace("--user", "--user --delete-data")
    ok("the page's commands: one to check the file, one to install, one to start, one to remove", (told["Install"], "`flatpak run com.dlnkd.PointSlate`" in page("install.md"), told["Remove"]),
       ([f"sha256sum {name}", f"flatpak install --user {name}"], True, [f"flatpak uninstall --user {APP}"]))
    try:
        put(); p22.answering(); ok("a new user, in no group but its own, who has never used Flatpak", p22.new_user(), (p22.USER, ""))
        said, ended = in_folder(told["Install"][0]); ok("the page's command to check the file prints the sum that the page names", (said.split()[:1], ended), ([digest], 0))
        said, ended = in_folder("python3 /tmp/answer.py " + told["Install"][1], wait=1500); asked = p22.questions(said)
        # What the page says that Flatpak asks, word for word: under "Install" three things.
        ok("the page's command to install: Flatpak asks the three things that the page lists, in that order, and Enter says yes to each", (ended, asked, len(asked)), (0, quoted()["Install"], 3))
        ok("before its list, Flatpak shows what PointSlate may do, as the page says: wayland, and dbus access to media players", ("wayland" in said, "dbus access" in said, "org.mpris.MediaPlayer2.*" in said), (True, True, True))
        ok("PointSlate is installed for that user, with nothing asked that needs an administrator", (APP in p22.as_new("flatpak list --user --app")[0], bool(re.search(r"password|polkit|authenticat", said, re.I))), (True, False))
        sh(f"sudo -u {p22.USER} mkdir -p /home/{p22.USER}/.var/app/{APP}/config/pointslate"); said, ended = in_folder("timeout 120 python3 /tmp/answer.py " + remove)
        # This user has no session to run PointSlate in, so the folder that PointSlate would keep its files in is made here by hand. With what PointSlate really saved, the tasks' part removes it.
        ok("the page's command to remove it: Flatpak asks the two things that the page lists, Enter and y answer them, and PointSlate and the folder for its files are gone",
           (p22.questions(said), p22.as_new("flatpak list --user --app")[0], sh(f"sudo ls /home/{p22.USER}/.var/app 2>/dev/null")), (REMOVING, "", ""))
    finally:
        sh(f"sudo pkill -9 -u {p22.USER}; sleep 1; sudo userdel -r {p22.USER} 2> /dev/null; rm -rf {THERE} /tmp/answer.py")
    ok("the user is gone again", sh(f"id {p22.USER} > /dev/null 2>&1; echo $?"), "1")

def minute():
    """The first minute of docs/guide.md, step by step: installed with the command of docs/install.md, started from the menu, the permission, the first shortcut, and a new start."""
    name, digest = build(); told = commands("install.md"); put(); layouts("us")
    sh(f"pkill -x pointslate; pkill -x receiver; pkill firefox; flatpak uninstall --user -y --delete-data {APP} > /dev/null 2>&1; rm -rf $HOME/.var/app/{APP}")
    said = sh(f"cd {THERE} && " + told["Install"][1].replace("install --user", "install --user -y") + " 2>&1; echo exit=$?")
    ok("installed from the file with the page's command, with nothing kept from before", (said.splitlines()[-1], p22.apps(), sh(f"ls $HOME/.var/app/{APP} 2>/dev/null")), ("exit=0", APP, ""))
    ok("the desktop's menu has it by its name, or as a test build if the file says that it is one. Asked, it names its commit, as the file's name ends",
       (sh(f"grep '^Name=' {ENTRY}"), name[:-len(".flatpak")].endswith(sh(f"flatpak run {APP} --version").split()[-1].strip("()")[:7])), ("Name=PointSlate" + " (test build)" * name.startswith("PointSlate-test-"), True))
    drive.start("$HOME/ps/receiver", "$HOME/ps/receiver.log"); time.sleep(2.5); p13.count = 0
    knows = "flatpak/exports" in sh("systemctl --user show-environment | grep ^XDG_DATA_DIRS=")
    if not knows: print("      skipped: the menu. This session began before Flatpak was installed, and the menu learns of its programs at the next login, as the page says", flush=True); drive.start(f"flatpak run {APP}", "/dev/null"); time.sleep(3)
    for _ in range(2 if knows else 0):
        # The key that opens the desktop's menu doesn't always open it at the first press here. A person presses it again.
        key("meta_l"); time.sleep(2); text("pointslate"); time.sleep(2.5); shot(f"{OUT}/p24-1-menu.png"); key("ret"); time.sleep(3)
        if sh("pgrep -x -c pointslate") == "1": break
        key("esc"); time.sleep(.5); key("ctrl", "a"); key("backspace"); time.sleep(.5)
    ok("typed into the desktop's menu, its name starts it" if knows else "the page's command starts it", sh("pgrep -x -c pointslate"), "1"); there()
    click(400, 200); keys(); s = where(); click(*s["new"]); time.sleep(1.3); shot(f"{OUT}/p24-2-setup.png"); ok("steps 1 and 2: the slate has its six buttons. New tab sends nothing yet, and a window explains the permission", (tiles(), "Enable shortcuts" in names(), "Not now" in names(), keys()), (BROWSER, True, True, []))
    key("tab"); key("ret"); time.sleep(2.5); asks = portal("request"); shot(f"{OUT}/p24-2-question.png"); key("alt", "a"); time.sleep(1.8); ok("Enable shortcuts there brings the desktop's question", asks, 1)
    click(400, 200); keys(); click(*s["reopen"]); time.sleep(.5); ok("steps 3 and 4: the window is clicked, and Reopen tab presses Ctrl+Shift+T in it", keys(), CTRL_SHIFT_T)
    quit_app(s); panel(); click(400, 200); keys(); click(*s["reopen"]); time.sleep(1.2)
    ok("after Quit and a new start the desktop is asked anew, as the page says: the first press sends nothing", ("Enable shortcuts" in names(), keys(), portal("session")), (True, [], 0)); key("esc"); time.sleep(.6)
    sh(f"rm -rf {THERE}")

def tasks():
    """Two things that anybody does first: a closed tab comes back in a real browser, and a button that was moved and changed is still so after Quit and a new start."""
    layouts("us"); sh(f"pkill -x pointslate; pkill -x receiver; pkill firefox; rm -rf {STATE} {CONFIG}")
    firefox("one", "two", "three")
    try:
        up(); s = where(); first = loaded(); ok("a browser with nothing of anybody's in it, and three tabs", sorted(first), ["one", "three", "two"])
        click(500, 420); time.sleep(.5); key("ctrl", "w"); time.sleep(1.2)
        request("allow"); click(500, 420); time.sleep(.4); click(*s["reopen"]); time.sleep(2.5); again = loaded()[len(first):]; shot(f"{OUT}/p24-3-reopened.png")
        ok("a tab is closed. Enable shortcuts, the desktop's question, back to the browser, and Reopen tab: the tab that was closed is loaded again, and no other", (len(again), set(again) <= set(first)), (1, True))
    finally: no_firefox()
    # With the panel as that left it.
    drive.start("$HOME/ps/receiver", "$HOME/ps/receiver.log"); time.sleep(2.5); p13.count = 0; menu(); box = p14.draft_box(); click(*p14.cell(box, 3)); time.sleep(.3); p14.act_move(); click(*p14.cell(box, 0)); time.sleep(.7)
    p14.press(p14.the("Find")); p14.label("search"); act("Rose"); time.sleep(.3); p14.press("Save slate"); time.sleep(.8); quit_app(s); gone = sh("pgrep -x -c pointslate"); panel(); shot(f"{OUT}/p24-4-kept.png")
    # Where each button is: in the file by its place, and on the panel by where a screen reader is told that it is.
    kept_ = {b["label"]: (b["slot"], b["color"]) for b in file()["panels"][0]["buttons"]}; at = {t["name"]: (t["y"], t["x"]) for t in p20a.parts_("PointSlate") if t["name"] in tiles()}
    ok("a button is moved, and gets another label and color. Saved, and after Quit and a new start the change is there: in the file, and on the panel, where the button is first and the one that it changed places with is fourth",
       (gone, kept_.get("search"), kept_.get("New tab"), sorted(at, key=at.get)[0], sorted(at, key=at.get)[3]), ("0", (0, "rose"), (3, "mint"), "search, Ctrl+F", "New tab, Ctrl+T"))
    # The page's command to remove it, with what it saved, with PointSlate ended first and with what it saved above still there.
    quit_app(s); ended = sh("pgrep -x -c pointslate"); had = ls(); p22.answering(); said = p22.plain(sh("timeout 120 python3 /tmp/answer.py " + commands("install.md")["Remove"][0].replace("--user", "--user --delete-data") + " 2>&1; echo exit=$?"))
    left = (p22.apps(), sh(f"ls -d $HOME/.var/app/{APP} 2>/dev/null")); sh("rm -f /tmp/answer.py; flatpak install --user -y $HOME/PointSlate-test.flatpak > /dev/null 2>&1")
    ok("the page's command to remove it with its files, in a session, with PointSlate ended: Flatpak asks the two things that the page lists, it ends well, and PointSlate and the panels that it saved are gone",
       (ended, had, p22.questions(said), said.splitlines()[-1], left), ("0", ["panels.json"], REMOVING, "exit=0", ("", "")))

def pictures():
    """Two pictures of this build for the draft of the project page: the panel over a browser, and the editor."""
    layouts("us"); sh(f"pkill -x pointslate; rm -rf {STATE} {CONFIG}"); firefox("one", "two", "three")
    try:
        up(); s = where(); move(700, 300); time.sleep(.5); shot(f"{OUT}/p24-site-panel.png")
        ok("the panel over a browser with a page in it, for the project page", (sorted(loaded()), s["box"][2] - s["box"][0] > 400), (["one", "three", "two"], True))
    finally: no_firefox()
    menu(); p14.press(p14.B[2]); move(700, 120); time.sleep(.5); shot(f"{OUT}/p24-site-editor.png"); box = p14.draft_box()
    ok("and the editor with a button selected", (box[2] - box[0] > 300, "Save slate" in names(), "Button 3" in names()), (True, True, True)); key("alt", "c"); time.sleep(.6)

parts = {"fresh": fresh, "follow": follow, "minute": minute, "tasks": tasks, "pictures": pictures}
__all__ = exports(parts)
if __name__ == "__main__":
    if "flatpak" not in RUN or not os.path.isfile(FILE): raise SystemExit(__doc__)
    try: run(parts, sys.argv[1:])
    finally: sh(f"pkill -x pointslate; pkill firefox; pkill -f 'http[.]server 8099'; rm -rf {CONFIG} {STATE} {THERE} ps/web ps/ffprofile /tmp/answer.py; flatpak info --user {APP} > /dev/null 2>&1 || flatpak install --user -y $HOME/PointSlate-test.flatpak > /dev/null 2>&1"); one_screen()
