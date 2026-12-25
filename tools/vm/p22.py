"""The P22 checks, with T18: what is in the file from the clean runner, a first install by a user who never had a Flatpak program, with and without
the internet, a session without Wayland, its place in the desktop's tray, that nothing about the keyboard changes, and what works without the
internet (see drive.py).
Usage: p22.py [artifact|clean|session|tray|keyboard|offline|cut|restore]...     with PS_RUN="flatpak run com.dlnkd.PointSlate"

Needs the Flatpak installed from the clean runner's file, as ~/PointSlate-test.flatpak in the VM, with the two builds of tools/build-flatpak.sh in
~/ps-clean-out and ~/ps-clean-out2. "clean" makes a user in the VM and removes it again, and downloads the runtime for it: about 750 MB.
"cut" takes the VM off the internet, with this server still reaching it, and "restore" puts it back. Between them the checks of PointSlate itself
can be run: it needs no network for anything. Not the ones that install the file in the plain way, which asks Flathub about the runtime every time:
"clean" and "keyboard" here, and "first" of p08.py. And not "offline", which cuts and restores by itself.
"""
import sys

from p21 import *

FILE = "$HOME/PointSlate-test.flatpak"
USER = "ps-clean"
RIGHTS = "[Context]\nsockets=wayland;\n\n[Session Bus Policy]\norg.mpris.MediaPlayer2.*=talk"
INSIDE = ["/app/bin/pointslate", "/app/lib/libgtk4-layer-shell.so.1.3.0", "/app/manifest.json", "/app/share/applications/com.dlnkd.PointSlate.desktop",
          "/app/share/icons/hicolor/scalable/apps/com.dlnkd.PointSlate.svg"]
ICON = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../packaging/com.dlnkd.PointSlate.svg")
NOTICES = "/app/share/licenses/com.dlnkd.PointSlate"
THIRD = os.path.join(os.path.dirname(__file__), "../../docs/third-party.md")
# The tool that puts the license texts into the package, and the crates' sources on this server, to hold the package against.
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import licenses  # noqa: E402
CRATES = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../target/container/cargo/registry/src")
NO_DISPLAY = "PointSlate can't start here. It needs a Wayland session with KDE Plasma 6. This session has no display that it can use."
NO_BUS = "The desktop's notifications couldn't be reached to say so there."
NO_RUNTIME = "error: runtime/org.gnome.Platform/x86_64/51 not installed"
UNREACHED = "Can't load dependent file https://dl.flathub.org/repo/flathub.flatpakrepo"
NOTHING = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
# Answers Enter to each of Flatpak's questions, as a person would who takes what it offers, and y where it offers nothing and asks again after Enter:
# whether to delete a program's data. Flatpak says no by itself when nobody is at a terminal.
ANSWER = """import os, pty, re, select, sys
pid, fd = pty.fork()
if pid == 0: os.execvp(sys.argv[1], sys.argv[1:])
seen = b''
while True:
    if not select.select([fd], [], [], 900)[0]: break
    try: data = os.read(fd, 4096)
    except OSError: break
    if not data: break
    seen += data; sys.stdout.buffer.write(data); sys.stdout.flush()
    if re.search(rb'\\[y/n\\]:\\s*$', seen): os.write(fd, b'y\\n'); seen = b''
    elif re.search(rb'\\[[Yy]/[Nn]\\]:\\s*$', seen): os.write(fd, b'\\n'); seen = b''
status = os.waitpid(pid, 0)[1]
sys.exit(os.waitstatus_to_exitcode(status) if os.waitstatus_to_exitcode(status) >= 0 else 128 - os.waitstatus_to_exitcode(status))"""
def plain(text): return re.sub(r"\x1b\][^\x07\x1b]*(\x07|\x1b\\)|\x1b\[[0-9;?]*[A-Za-z]|\r", "", text)
def as_new(cmd, wait=300):
    """Runs something as the new user, who has no session, and returns what it said and how it ended."""
    told = plain(sh(f"cd /tmp; sudo -u {USER} -H env -u XDG_RUNTIME_DIR -u DBUS_SESSION_BUS_ADDRESS -u WAYLAND_DISPLAY {cmd} 2>&1; echo exit=$?", env=False, wait=wait)).rsplit("exit=", 1)
    return told[0].strip(), int(told[1])
def online(): return sh("curl -s -m 5 -o /dev/null https://dl.flathub.org/repo/flathub.flatpakrepo && echo yes || echo no")
def apps(): return sh("flatpak list --user --app --columns=application")
def answering(): sh(f"echo {base64.b64encode(ANSWER.encode()).decode()} | base64 -d > /tmp/answer.py; chmod 644 /tmp/answer.py")
def questions(told): return [asked.strip() for asked in re.findall(r"([^\n]*\[[Yy]/[Nn]\]:)", told)]
def new_user():
    """Makes the user anew. It is in no group but its own, and has never used Flatpak: nothing of it is in its home."""
    sh(f"sudo pkill -9 -u {USER} 2> /dev/null; sudo userdel -r {USER} 2> /dev/null; sudo useradd -m {USER}")
    return sh(f"id -nG {USER}"), sh(f"sudo sh -c 'ls -d /home/{USER}/.local/share/flatpak /home/{USER}/.var 2> /dev/null'")
def received(): return int(sh("awk '{ all += $1 } END { print all }' /sys/class/net/e*/statistics/rx_bytes"))
def cut():
    """Takes the VM off the internet: nothing leaves it but what goes to this server's own network, which the checks come in by. What tries is told at once that there is no way, as with a cable pulled: not left to wait. Names are still looked up, by this server.
    That network is the one libvirt gives its VMs unless told otherwise. A VM on another one would lose this server too, until it is started again."""
    sh("sudo nft delete table inet psoff 2> /dev/null; sudo nft add table inet psoff && sudo nft 'add chain inet psoff out { type filter hook output priority 0; }' && "
       "sudo nft add rule inet psoff out oifname != lo ip daddr != 192.168.122.0/24 reject with icmp type net-unreachable && sudo nft add rule inet psoff out oifname != lo meta nfproto ipv6 reject")
    ok("the VM is off the internet, and still answers this server", online(), "no")
def restore():
    sh("sudo nft delete table inet psoff"); ok("the VM has the internet again", online(), "yes")

def artifact():
    """The file from the clean runner: what is in it, what it may do, and that a second build made the same program."""
    own = sh("sha256sum < " + FILE).split()[0]; ok("the file that was installed is the one that the clean runner made", (len(own), own in sh("cat $HOME/ps-clean-out/*.sha256").split()), (64, True))
    programs = [sh(f"ostree --repo=$HOME/{out}/repo cat app/com.dlnkd.PointSlate/x86_64/stable /files/bin/pointslate | sha256sum").split()[0] for out in ("ps-clean-out", "ps-clean-out2")]
    ok("a second build on another clean runner made the same program, byte for byte", programs[0] == programs[1] and len(programs[0]) == 64 and programs[0] != NOTHING, True); print(f"      the file {own}, the program in it {programs[0]}", flush=True)
    ok("the installed program is that one", sh("flatpak run --command=sha256sum com.dlnkd.PointSlate /app/bin/pointslate").split()[0], programs[0])
    says = sh("flatpak run com.dlnkd.PointSlate --version 2>&1; echo exit=$?").splitlines(); named = (re.search(r"PointSlate-(\S+)\.flatpak", next((line for line in sh("cat $HOME/ps-clean-out/*.sha256").splitlines() if line.startswith(own)), "")) or [None, "?"])[1]
    version = re.fullmatch(r"pointslate (\d+\.\d+\.\d+) \(([0-9A-Za-z._-]+)\)", says[0])
    ok("asked which build it is, the program says its version and its commit, and the file's name ends with that version and the first seven characters of the commit",
       (says[-1], bool(version), bool(version) and named.endswith(f"{version[1]}-{version[2][:7]}")), ("exit=0", True, True)); print(f"      {says[0]}, in PointSlate-{named}.flatpak", flush=True)
    ok("its permissions: a window on the screen and a word with media players, and no others", sh("flatpak info --user --show-permissions com.dlnkd.PointSlate"), RIGHTS)
    inside = sh("flatpak run --command=sh com.dlnkd.PointSlate -c 'find /app -type f -not -name .ref'").split(); texts = [path for path in inside if path.startswith(NOTICES + "/")]
    ok("in it: the program, the layer shell, the entry for the desktop's menu with its icon, Flatpak's record of the build, and license texts. Nothing for testing", sorted(path for path in inside if path not in texts), sorted(INSIDE))
    ok("the icon is the repository's drawing, byte for byte, the menu's entry names it, and the desktop finds it under that name",
       (sh(f"flatpak run --command=cat com.dlnkd.PointSlate {INSIDE[-1]}"), sh("grep '^Icon=' $HOME/.local/share/flatpak/exports/share/applications/com.dlnkd.PointSlate.desktop"), sh("kiconfinder6 com.dlnkd.PointSlate 2>&1").endswith("/com.dlnkd.PointSlate.svg")),
       (open(ICON).read().strip(), "Icon=com.dlnkd.PointSlate", True))
    listed = [f"{row[1].strip()}-{row[2].strip()}" for row in (line.split("|") for line in open(THIRD)) if len(row) > 4 and row[4].strip() == "in the program"]
    ok("a license text for every part that is in the package or in the program, as docs/third-party.md lists them: each crate, the layer shell, Rust's standard library, and PointSlate itself",
       (sorted({path[len(NOTICES) + 1:].split("/")[0] for path in texts}), len(listed) > 60), (sorted(listed + ["gtk4-layer-shell", "rust-standard-library", "pointslate"]), True)); print(f"      {len(texts)} texts for {len(listed) + 3} parts", flush=True)
    ok("PointSlate's own license is among them: the MIT text of the repository, byte for byte", sh(f"flatpak run --command=cat com.dlnkd.PointSlate {NOTICES}/pointslate/LICENSE"), open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../LICENSE")).read().strip())
    # Not only a folder for each: the very files that the tool takes from the crates here. Each crate's own text, what else it carries, and what its protocol files say.
    got = {path[len(NOTICES) + 1:] for path in texts}; ours = {path for path in got if not path.startswith(("gtk4-layer-shell/", "rust-standard-library/", "pointslate/"))}
    wanted = set(licenses.files([os.path.join(CRATES, folder) for folder in os.listdir(CRATES)], licenses.crates()))
    ok("for the crates, the texts are file for file the ones that tools/licenses.py takes from their sources: also those further down in a crate, and what its protocol files say about themselves. Rust's page of notices is there with the texts that it names",
       (sorted(ours ^ wanted)[:6], len(wanted) > 100, "rust-standard-library/COPYRIGHT-library.html" in got, sum(path.startswith("rust-standard-library/licenses/") for path in got) >= 10), ([], True, True, True))
    ok("it is installed once, as the stable branch for x86-64, on the GNOME runtime 51", (sh("flatpak list --user --app --columns=application,branch"), dict(re.findall(r"^\s*(Arch|Branch|Runtime):\s*(\S+)", sh("flatpak info --user com.dlnkd.PointSlate"), re.M))),
       ("com.dlnkd.PointSlate\tstable", {"Arch": "x86_64", "Branch": "stable", "Runtime": "org.gnome.Platform/x86_64/51"}))
    ok("in its sandbox there is no network but the computer's own loopback", [line.split(":")[0].strip() for line in sh("flatpak run --command=cat com.dlnkd.PointSlate /proc/net/dev").splitlines()[2:]], ["lo"])
    shown = sh("find $HOME/.local/share/flatpak/exports -iname '*pointslate*' -not -path '*/appstream/*' | sed 's|.*/exports/||' | sort").split()
    ok("the desktop gets its entry for the menu, the icon, and Flatpak's own command that starts it. Nothing else: nothing that starts with the session, and no service",
       (shown, sh("ls $HOME/.config/autostart 2>/dev/null | grep -i -c pointslate")), (["bin/com.dlnkd.PointSlate", "share/applications/com.dlnkd.PointSlate.desktop", "share/icons/hicolor/scalable/apps/com.dlnkd.PointSlate.svg"], "0"))
    print("      " + sh("flatpak info --user com.dlnkd.PointSlate | grep -i 'installed'; ls -l " + FILE + " | awk '{print $5, \"bytes to download\"}'").replace("\n", "; "), flush=True)

def clean_():
    """T18, a first install: a user who has never used Flatpak, and has no way to become administrator. Without the internet, Flatpak says what it couldn't reach. With it, PointSlate is there after three times Enter."""
    try:
        sh(f"cp {FILE} /tmp/PointSlate.flatpak; chmod 644 /tmp/PointSlate.flatpak"); answering()
        ok("a new user, in no group but its own, who has never used Flatpak", new_user(), (USER, ""))
        cut(); told, ended = as_new("timeout 200 python3 /tmp/answer.py flatpak install --user /tmp/PointSlate.flatpak")
        ok("without the internet, the install ends with what it couldn't reach, and nothing is half there", (ended, UNREACHED in told, as_new("flatpak list --user")[0]), (1, True, ""))
        print("      without the internet, Flatpak says: " + " / ".join(line.strip() for line in told.splitlines() if line.strip())[-400:], flush=True)
        # The runtime is missing, and Flatpak is told not to look for it: what the page about installing has for a computer that has the runtime.
        ended = as_new("timeout 120 flatpak install --user -y --no-deps /tmp/PointSlate.flatpak")[1]
        ok("installed without its runtime, which --no-deps allows, it doesn't start, and Flatpak names the runtime that is missing", (ended, as_new("flatpak run com.dlnkd.PointSlate")), (0, (NO_RUNTIME, 1))); restore()
        # That user has used Flatpak now. The install that counts is the first thing another new user does with it.
        ok("another new user, for the install with the internet", new_user(), (USER, ""))
        before = received(); told, ended = as_new("python3 /tmp/answer.py flatpak install --user /tmp/PointSlate.flatpak", wait=1500); came = received() - before; asked = questions(told)
        ok("with it: Flatpak asks three things, Enter is yes each time, and PointSlate is installed with its runtime", (ended, len(asked), "com.dlnkd.PointSlate" in as_new("flatpak list --user --app")[0], "org.gnome.Platform" in as_new("flatpak list --user --runtime")[0]), (0, 3, True, True))
        for question in asked: print("      Flatpak asks: " + question, flush=True)
        ok("nothing asked for a password, and the user is still in no other group", (bool(re.search(r"password|polkit|authenticat", told, re.I)), sh(f"id -nG {USER}")), (False, USER))
        print("      what it took: " + " / ".join(" ".join(line.split()) for line in told.splitlines() if re.search(r"^\s*\d+\.\s+\S+.*(MB|kB|GB|bytes)", line))[:900], flush=True)
        print(f"      what came over the VM's network for it: {came / 1e6:.0f} MB. On that user's disk: " + sh(f"sudo du -sh /home/{USER}/.local/share/flatpak | cut -f1") + ", and each part by Flatpak's own count: "
              + " / ".join(" ".join(line.split()) for line in as_new("flatpak list --user --columns=application,branch,size")[0].splitlines()), flush=True)
        ok("for that user it has the same permissions", as_new("flatpak info --user --show-permissions com.dlnkd.PointSlate")[0], RIGHTS)
        ok("started where that user has no session at all, it says why it can't start, and that it couldn't say so in a notification either, and ends with an error", as_new("flatpak run com.dlnkd.PointSlate"), (NO_DISPLAY + "\n" + NO_BUS, 1))
        told, ended = as_new("flatpak uninstall --user -y --delete-data com.dlnkd.PointSlate")
        ok("removed again, with its data: nothing of it is left for that user", (as_new("flatpak list --user --app")[0], sh(f"sudo ls /home/{USER}/.var/app 2>/dev/null")), ("", ""))
        # This user has no session, and so no session bus: Flatpak can't ask it to forget what PointSlate was allowed, and says so.
        if ended: print("      Flatpak ended that with: " + " / ".join(line.strip() for line in told.splitlines() if line.strip())[-300:], flush=True)
    finally:
        sh(f"sudo nft delete table inet psoff 2> /dev/null; sudo pkill -9 -u {USER}; sleep 1; sudo userdel -r {USER} 2> /dev/null; rm -f /tmp/PointSlate.flatpak /tmp/answer.py")
    ok("the user is gone again, and the VM has the internet", (sh(f"id {USER} > /dev/null 2>&1; echo $?"), online()), ("1", "yes"))

def session():
    """T18, an unsupported session: without Wayland, PointSlate can't show a window. It says why in a notification of the desktop, each time, and ends. A copy that is running is shown in its place."""
    bare = "timeout 20 flatpak run --nosocket=wayland com.dlnkd.PointSlate"
    def listen(seconds): sh(f"(timeout {seconds} dbus-monitor --session \"member='AddNotification'\" > /tmp/p22-notify.log 2>&1 &); sleep 1")
    def heard_():
        """What went over the bus about notifications, and who asked for one. The first line that such a listener gets is its own name: without it, nothing was listening."""
        told = sh("cat /tmp/p22-notify.log; rm -f /tmp/p22-notify.log"); assert "NameAcquired" in told, told
        return told, re.findall(r'interface=org\.freedesktop\.portal\.Notification; member=AddNotification\s+string "([^"]+)"', told)
    sh("pkill -x pointslate; pkill -x receiver; sleep .5"); move(400, 300); time.sleep(.3); listen(14)
    told = sh(f"{bare}; echo exit=$?"); time.sleep(1.5); again_ = sh(f"{bare}; echo exit=$?"); time.sleep(1.2); shot(f"{OUT}/p22-1-session.png"); time.sleep(1); heard, asked = heard_()
    ok("it ends with an error, and says why where it was started, both times", (sorted(told.splitlines()), sorted(again_.splitlines())), (sorted([NO_DISPLAY, "exit=1"]),) * 2)
    ok("the desktop is asked to show the same as a notification from PointSlate, a new one each time", (len(asked), len(set(asked)), heard.count("PointSlate can't start here") >= 2, "It needs a Wayland session with KDE Plasma 6. This session has no display that it can use." in heard, "com.dlnkd.PointSlate" in heard), (2, 2, True, True, True))
    # Neither takes the other for a PointSlate that is running, which it would then ask to show itself, and end well with nothing said.
    both = sh(f"{bare} > /tmp/p22-other.log 2>&1 & {bare}; echo exit=$?; wait $!; echo exit=$?; cat /tmp/p22-other.log; rm -f /tmp/p22-other.log")
    ok("two starts at the same moment: each says it, and each ends with the error", sorted(both.splitlines()), sorted([NO_DISPLAY, NO_DISPLAY, "exit=1", "exit=1"]))
    ok("and nothing of it keeps running", sh("pgrep -x -c pointslate"), "0")
    ok("asked for its options, it lists them, also here", (lambda told: (told.splitlines()[-1], "--help" in told, NO_DISPLAY in told))(sh(f"{bare} --help; echo exit=$?")), ("exit=0", True, False))
    # The notifications are where the panel will be, and stay for some seconds.
    time.sleep(8)
    # While a copy runs, a start that has no display isn't an error: the copy is asked to show itself, as with every second start.
    begin(access=False); listen(8); told = sh(f"{bare}; echo exit=$?"); time.sleep(1.5)
    ok("with PointSlate running, the same start shows that copy's window, says nothing, and ends well", (told, [n[2] for n in tree() if n[0] in WINDOWS], heard_()[1], sh("pgrep -x -c pointslate")), ("exit=0", ["PointSlate", "Panel"], [], "1"))
    key("esc"); time.sleep(.6)
    # A copy that has stopped answering still has PointSlate's name on the bus, and a start would wait for it for as long as the bus lets it.
    listen(14); sh("pkill -STOP -x pointslate"); began = time.time(); told = sh(f"{bare}; echo exit=$?"); took = time.time() - began; sh("pkill -CONT -x pointslate"); time.sleep(1.5)
    ok("with a copy that doesn't answer: after three seconds it says why it can't start here, also in a notification, and ends with the error", (sorted(told.splitlines()), 3 <= took < 10, len(heard_()[1])), (sorted([NO_DISPLAY, "exit=1"]), True, 1))
    print(f"      that took {took:.1f} s", flush=True)
    ok("and that copy is as it was, once it answers again", ([n[2] for n in tree() if n[0] in WINDOWS], sh("pgrep -x -c pointslate")), (["PointSlate"], "1"))

def in_tray():
    """The middle of PointSlate's icon in the right half of Plasma's bar, by the icon's darkest color, which is the panel's. Nothing if it isn't there."""
    px = Image.open(shot(f"{OUT}/p22-tray.png")).convert("RGB").load(); at = [(x, y) for y in range(H - 46, H) for x in range(W // 2, W) if px[x, y] == SLATE]
    return at and ((min(x for x, _ in at) + max(x for x, _ in at)) // 2, (min(y for _, y in at) + max(y for _, y in at)) // 2)
def tray():
    """Plasma's tray lists a Flatpak program that runs without a window, under the program's icon: a click there starts it once more, and the menu
    there has Quit. For Plasma the panel is no window, so PointSlate is listed whenever only its panel is there. That was so before it had an icon:
    the place in the tray was empty then. Plasma's Quit asks the program in a way that PointSlate has no answer to, and then ends it as
    "flatpak kill" does."""
    listed = lambda: "com.dlnkd.PointSlate" in sh("busctl --user get-property org.freedesktop.background.Monitor /org/freedesktop/background/monitor org.freedesktop.background.Monitor BackgroundApps")
    def shown(want):
        """Where the icon is in the tray, once it is there or not, as wanted: Plasma takes some seconds for it."""
        for _ in range(20):
            at = in_tray()
            if bool(at) == want: break
            time.sleep(1)
        return at
    sh("pkill -x pointslate; pkill -x receiver"); ok("PointSlate isn't running: nothing of it is in Plasma's tray", (bool(shown(False)), listed()), (False, False))
    s = begin(); at = shown(True); shot(f"{OUT}/p22-2-tray.png")
    ok("it runs, with only its panel: Plasma lists it as a program without a window, and shows its icon in the tray", (bool(at), listed()), (True, True))
    click(*at, which="right"); time.sleep(1.2); shot(f"{OUT}/p22-3-tray-menu.png"); key("down"); key("ret"); time.sleep(1.5)
    ok("Quit in that icon's menu, with the panel in use: PointSlate is gone, and the permission with it", (sh("pgrep -x -c pointslate"), portal("session")), ("0", 0))
    # The menu closes when Return goes down, so this check's own Return comes up over the window that has the keyboard then.
    click(400, 200); text("a"); time.sleep(.4); ok("no key is left held, and none went astray: a letter arrives as itself", [k for k in keys() if k != "up Return"], chord("a"))
    ok("the icon leaves the tray", (bool(shown(False)), listed()), (False, False))
    panel(); at = shown(True); ok("started again, the panel is where it was, as a preview, and the icon is back", (box(), "Preview · Enable" in names(), bool(at)), (s["box"], True, True))
    click(*at); time.sleep(1.5); ok("a click on the icon does what a second start does: the window for the panel opens", [n[2] for n in tree() if n[0] in WINDOWS], ["PointSlate", "Panel"])
    # With a window of its own, PointSlate isn't in that list. After the window, Plasma lists it again when it next looks, which is when some window changes.
    key("esc"); time.sleep(.8); ok("closed again, the panel is as before", ([n[2] for n in tree() if n[0] in WINDOWS], "Preview · Enable" in names()), (["PointSlate"], True))
    sh("pkill -x pointslate; pkill -x receiver")

def keyboard():
    """T18, no change to the default keyboard: the desktop's layouts and its on-screen keyboard are the same after a first install, the first shortcuts and quitting."""
    layouts("us"); answering()
    def state(): return sh("kreadconfig6 --file kxkbrc --group Layout --key LayoutList; kreadconfig6 --file kxkbrc --group Layout --key VariantList; kreadconfig6 --file kxkbrc --group Layout --key Use; "
                           "kreadconfig6 --file kwinrc --group Wayland --key InputMethod; kreadconfig6 --file kwinrc --group Wayland --key VirtualKeyboardEnabled; busctl --user call org.kde.keyboard /Layouts org.kde.KeyboardLayouts getLayoutsList; md5sum < $HOME/.config/kxkbrc")
    try:
        gone = sh("pkill -x pointslate; flatpak uninstall --user -y --delete-data com.dlnkd.PointSlate > /dev/null 2>&1; echo $?; ls -d $HOME/.var/app/com.dlnkd.PointSlate 2>/dev/null")
        ok("removed with its data, as the page about installing says: nothing of it is left", (gone, apps()), ("0", "")); before = state()
        asked = questions(plain(sh(f"python3 /tmp/answer.py flatpak install --user {FILE} 2>&1")))
        ok("installed anew, with nothing kept from before. With Flathub and the runtime there already, Flatpak asks one thing", (apps(), sh("ls $HOME/.var/app/com.dlnkd.PointSlate 2>/dev/null"), asked), ("com.dlnkd.PointSlate", "", ["Proceed with these changes to the user installation? [Y/n]:"]))
        s = begin(); click(*s["new"]); time.sleep(.5); sent = keys(); quit_app(s); time.sleep(.5)
        ok("the first shortcut goes out, and PointSlate is gone after Quit", (sent, sh("pgrep -x -c pointslate")), (chord("Control_L", "t"), "0"))
        ok("the keyboard's layouts and settings are as they were while PointSlate wasn't installed", state(), before)
    finally:
        sh("rm -f /tmp/answer.py")
        # Whatever happened: the checks after this one need PointSlate.
        if "com.dlnkd.PointSlate" not in apps(): sh(f"flatpak install --user -y {FILE} > /dev/null 2>&1")

def offline():
    """T18, without the internet: with the runtime there already, the same file installs again, once Flatpak is told not to look for the runtime. PointSlate then starts, answers a tap, and another panel is put in use."""
    layouts("us")
    try:
        sh("pkill -x pointslate; flatpak uninstall --user -y com.dlnkd.PointSlate > /dev/null 2>&1"); cut()
        told = sh(f"timeout 120 flatpak install --user -y {FILE} 2>&1; echo exit=$?")
        ok("the plain command ends with what it couldn't reach, and installs nothing", (told.splitlines()[-1], UNREACHED in told, apps()), ("exit=1", True, ""))
        told = sh(f"timeout 120 flatpak install --user -y --no-deps {FILE} 2>&1; echo exit=$?")
        ok("with --no-deps, as the page about installing says, it is installed", (told.splitlines()[-1], apps()), ("exit=0", "com.dlnkd.PointSlate"))
        s = begin(access=False); click(*s["new"]); time.sleep(.5); ok("it starts and answers a tap", "Ctrl+T opens a new tab in Firefox. Nothing was sent. To use it, press Enable." in names(), True)
        open_(); mark("Listening"); close(); click(*s["new"]); time.sleep(.6)
        ok("another panel is put in use, and answers", (header(), tiles(), "This would ask a media player to play or pause. Nothing was sent. To use it, press Enable." in names(), kept()), (["Panel Listening. Choose a panel"], LISTENING, True, (1, 1, ["Browser", "Listening"])))
        restart(); ok("and it is the panel after a new start", (header(), tiles()), (["Panel Listening. Choose a panel"], LISTENING))
    finally:
        sh("sudo nft delete table inet psoff 2> /dev/null")
        # Whatever happened: the checks after this one need PointSlate.
        if "com.dlnkd.PointSlate" not in apps(): sh(f"flatpak install --user -y {FILE} > /dev/null 2>&1")
    ok("the VM has the internet again", online(), "yes")

parts = {"artifact": artifact, "clean": clean_, "session": session, "tray": tray, "keyboard": keyboard, "offline": offline, "cut": cut, "restore": restore}
if __name__ == "__main__":
    # All but "cut" and "restore" is about the Flatpak, and would say nothing about it with another build started in its place.
    if "flatpak" not in RUN and not (sys.argv[1:] and set(sys.argv[1:]) <= {"cut", "restore"}): raise SystemExit(__doc__)
    run(parts, sys.argv[1:])
