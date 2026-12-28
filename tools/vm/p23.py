"""The P23 checks, with T19: a customized PointSlate is updated in place and put back to the build before, what it keeps is put back where
nothing was kept, and a file in a newer form is left as it is by whichever build finds it (see drive.py).
Usage: p23.py [first|update|newer|twice|offline]...     with PS_RUN="flatpak run com.dlnkd.PointSlate"

Needs two files in the VM. The build under test, made by tools/build-flatpak.sh, as ~/PointSlate-test.flatpak and installed.
And an earlier build with the same windows, which PS_OLD names: without it, ~/ps-update/PointSlate-test-0.1.0-466d0b6.flatpak.
From the design before it, "first" puts in place what such a build had saved.
Exported files are handed to PointSlate's own reader on this server, which ./check.sh builds: run that first.
"offline" takes the VM off the internet for a while, as p22.py does. Every part leaves the build under test installed, and says so.
"""
import sys

import p11
import p15
import p20a
import p22
from p19 import *

APP = "com.dlnkd.PointSlate"
OLD = os.environ.get("PS_OLD", "$HOME/ps-update/PointSlate-test-0.1.0-466d0b6.flatpak")
NEW = "$HOME/PointSlate-test.flatpak"
KEPT, ASIDE = "$HOME/ps/kept", "$HOME/ps/aside"
WORK = ["New tab, Ctrl+T", "Next tab, Ctrl+Tab", "Reload, Ctrl+R", "Bookmark, Ctrl+D", "Address, Ctrl+L", "Play / pause, No player"]
WORK_DOES = ["New tab: sends Ctrl+T", "Next tab: sends Ctrl+Tab", "Reload: sends Ctrl+R", "Bookmark: sends Ctrl+D", "Address: sends Ctrl+L", "Play / pause: asks a media player to play or pause"]
NEWER_FILE = "That file isn't a slate that PointSlate can add. The file is for a newer version of PointSlate. Your slates are as they were."
CANT_READ = "The saved slate can't be read"
# What is known of the build under test, once it was asked: its program, and what it says to --version.
new = {}

def put(file, more=""):
    """Installs a file as a person does, over what is there. Returns how that ended, and what Flatpak said."""
    told = sh(f"flatpak install --user -y {more} {file} 2>&1; echo exit=$?"); return told.splitlines()[-1], p22.plain(told)
def said_(told): return " / ".join(" ".join(line.split()) for line in told.splitlines()[:-1] if line.strip())[-500:]
def program(): return sh(f"flatpak run --command=sha256sum {APP} /app/bin/pointslate").split()[0]
def version():
    """What the installed build answers when asked which one it is, and how that ends. The file of P22 doesn't know the question yet, and ends with an error."""
    return sh(f"flatpak run {APP} --version 2>&1; echo exit=$?").splitlines()
def builds(says):
    """What a copy of that build writes about itself when it starts: what it answers to --version, without its own name. That is the version with the commit in brackets, or the commit alone for a build from before 0.1.0. The file of P22 writes nothing."""
    return [f"build: {says[0].split(' ', 1)[1]}"] if says[-1] == "exit=0" else []
def running(): return log("^build")
def held():
    """Everything that PointSlate keeps: what is in its two folders, each file's sum, what the file of panels has, and where the panel is."""
    return sh(f"ls -A {CONFIG} {STATE}; cd {CONFIG} && sha256sum *; cd {STATE} && sha256sum *"), kept(), p11.saved()
def shown():
    """What the PointSlate that runs shows of it: the buttons of the panel in use, and where it is and how large."""
    return tiles(), p11.spot()[:3]
def end():
    """Ends PointSlate as a person does: its own window, and Quit there. Says so if that didn't end it."""
    sh(RUN); time.sleep(1.2); key("alt", "q"); time.sleep(1.5); left = sh("pgrep -x -c pointslate")
    if left != "0": ok("Quit in PointSlate's own window ends it", left, "0"); sh("pkill -x pointslate; sleep .5")
def at(button):
    """Where a button of the panel is on the screen, wherever the panel is: a screen reader is told its place in the panel, in the panel's own size, and the panel says where it is."""
    (x, y), _, scale = p11.spot()[:3]; n = tiles().index(button); by = scale / 100
    return round(x + by * (81 + 136 * (n % 3))), round(y + by * (62 + 98 * (n // 3)))
def part(story):
    """Every part starts with the build under test installed and not running, and with the file of an earlier build at hand. Whatever happens in it, it ends so, for the checks after it."""
    def whole():
        layouts("us"); sh("pkill -x pointslate; sleep .5")
        if not new: new.update(program=program(), says=version())
        ok("the build under test is installed, and says which version and commit it is. The file of an earlier build is at hand", (bool(re.fullmatch(r"pointslate \d+\.\d+\.\d+ \([0-9A-Za-z._-]+\)", new["says"][0])), new["says"][-1], sh(f"ls {OLD} > /dev/null 2>&1; echo $?")), (True, "exit=0", "0"))
        try: story()
        finally:
            sh(f"sudo nft delete table inet psoff 2> /dev/null; pkill -x pointslate; sleep .5; rm -rf {KEPT} {ASIDE}-* /tmp/answer.py")
            if program() != new["program"]: sh(f"flatpak install --user -y {NEW} > /dev/null 2>&1")
            ok("afterwards the build under test is installed again, once", (program(), version(), sh(f"flatpak list --user --app --columns=application,branch")), (new["program"], new["says"], f"{APP}\tstable"))
    whole.__doc__, whole.__name__ = story.__doc__, story.__name__; return whole

@part
def first():
    """What a build from before the design with slates had saved is taken over: its panels, its corner and its size. It is written in the new form only when something changes."""
    s = begin19(access=False); p15.once(s); end(); data = file(); data["version"] = 1
    for one in data["panels"]:
        one["buttons"] = [{k: v for k, v in b.items() if k in BUTTON} for b in one["buttons"]]
        for k in set(one) - {"id", "name", "grid", "buttons"}: del one[k]
    p15.put(data); sh(f"""mkdir -p {STATE}; echo '{json.dumps({"version": 1, "corner": "top-left", "size": "large", "shown": "panel", "screen": None})}' > {STATE}/placement.json"""); was = p15.digest(); panel(); (x, y), _, scale = p11.spot()[:3]; shot(f"{OUT}/p23-0-first.png")
    ok("the panel is there with its buttons, near its corner and larger than usual, and nothing says that a file can't be read", (tiles()[2], x < 100, y < 100, scale > 100, p15.noticed(), p15.digest() == was), ("Reload, Ctrl+R", True, True, True, False, True))
    p15.change(s, 4, "Bookmark"); p15.done(); after = file(); ok("a change is saved, with everything else kept", (after["version"] > 1, [p["name"] for p in after["panels"]], labels_()[2:4]), (True, ["Browser", "Listening"], ["Reload", "Bookmark"]))
def labels_(): return p15.labels()

@part
def update():
    """T19: a customized PointSlate is updated in place and then put back to the build before. Its panels, the one in use and the panel's place stay through both. The copy of a panel that was exported before is added where nothing was kept, and so is a copy of the whole folder."""
    sh(f"flatpak uninstall --user -y --delete-data {APP} > /dev/null 2>&1; rm -rf $HOME/.var/app/{APP} {KEPT} {ASIDE}-*"); result, told = put(OLD); old, old_says = program(), version(); s = begin19(access=False)
    ok("the build from before, installed anew with nothing kept: another program, of another commit", (result, p22.apps(), old != new["program"], old_says != new["says"], running()), ("exit=0", APP, True, True, builds(old_says)))
    print("      the build from before answers: " + " / ".join(old_says), flush=True)
    # Made its own with that build: a button changed, a second panel from it with another change, that one in use and exported, and the panel large in another corner.
    p15.once(s); open_(); press("Duplicate"); time.sleep(.8); name_("Work"); key("ret"); time.sleep(.8)
    p15.change(s, 4, "Bookmark"); p15.save(); export("work.json"); told = window()["said"]; close(); end(); p11.place(20, 300, 130); work = good("work.json", fetch("work.json"))
    before, look = held(), shown(); shot(f"{OUT}/p23-1-before.png")
    ok("made its own with that build: a panel of its own in use, with two buttons changed, larger and in another place. A copy of that panel is in a file",
       (before[1], look, told, work["name"], [b["label"] for b in work["buttons"]]), ((4, 1, ["Browser", "Work", "Listening"]), (WORK, ((20, 300), (564, 289), 130)), [copied("Work")], "Work", [w.split(",")[0] for w in WORK]))
    # The update, as the page about it says: the new file is installed over the old one, here while PointSlate runs.
    result, told = put(NEW); print("      Flatpak says: " + said_(told), flush=True)
    ok("the new file is installed over the old one, with PointSlate running: the installed program is the new one, once", (result, sh(f"flatpak list --user --app --columns=application,branch"), program(), version()), ("exit=0", f"{APP}\tstable", new["program"], new["says"]))
    ok("the copy that runs is still the one from before, with everything as it was: nothing was written, and the question about the build opened no window of it",
       (running(), sh("pgrep -x -c pointslate"), held(), shown(), [n[2] for n in tree() if n[0] in WINDOWS]), (builds(old_says), "1", before, look, ["PointSlate"]))
    # A copy of everything that PointSlate keeps, as the page says to make one: its folder, under a name that isn't there yet, while PointSlate doesn't run.
    end(); sh(f"cp -a $HOME/.var/app/{APP} {KEPT}"); panel(); shot(f"{OUT}/p23-2-updated.png")
    ok("ended and started again, it is the new build, and everything is as it was: nothing was written", (running(), held(), shown()), (builds(new["says"]), before, look))
    # What was changed still does what it was changed to.
    act("Reload, Ctrl+R"); time.sleep(1.3); key("tab"); key("ret"); time.sleep(2.5); ok("Plasma asks", portal("request"), 1); key("alt", "a"); time.sleep(1.8)
    click(400, 200); time.sleep(.3); keys(); click(*at("Reload, Ctrl+R")); time.sleep(.5); sent = keys(); click(*at("Bookmark, Ctrl+D")); time.sleep(.5)
    ok("allowed, the two buttons that were changed send what they were changed to", (sent, keys()), (chord("Control_L", "r"), chord("Control_L", "d")))
    # The new build saves, and exports. The build from before will have to read both.
    open_(); name_("Desk"); key("ret"); time.sleep(.8); export("desk.json"); close(); after, look2 = held(), shown(); desk = good("desk.json", fetch("desk.json"))
    ok("the new build saves a change, with the save before it kept next to it, and exports the panel", (after[1], file("panels.backup.json")["revision"], look2 == look, desk["buttons"] == work["buttons"]), ((5, 1, ["Browser", "Desk", "Listening"]), 4, True, True))
    # Back to the build before, as the page says: its file is installed over the new one.
    end(); result, told = put(OLD); print("      Flatpak says: " + said_(told), flush=True)
    ok("the file from before is installed over the new one: the installed program is the one from before again", (result, program(), version()), ("exit=0", old, old_says))
    panel(); ok("started, it has what the new build saved: the panels, the one in use, and the panel's place and size", (running(), held(), shown()), (builds(old_says), after, look2))
    open_(); choose("work.json"); r = review(); ok("the copy that was exported before the update opens in it, with every button as it was made", (r["does"], r["said"], r["add"]), (WORK_DOES, [], [True]))
    press("Add slate"); time.sleep(1); data = file(); close()
    ok("and is added as a panel of its own, equal to the file", ([p["name"] for p in data["panels"]], data["panels"][-1]["buttons"] == work["buttons"]), (["Browser", "Desk", "Listening", "Work"], True))
    # Where nothing is kept: the same build, and both copies, the one that it exported itself and the one that the newer build exported.
    end(); sh(f"rm -rf $HOME/.var/app/{APP}"); panel(); ok("where nothing is kept, the build from before starts with the two panels that it comes with", (tiles(), ls()), (BROWSER, []))
    open_(); choose("work.json"); first = review(); press("Add slate"); time.sleep(1); choose("desk.json"); second = review(); press("Add slate"); time.sleep(1); data = file(); close()
    ok("both copies are added there: its own, and the one that the newer build exported", (first["does"], second["does"], [p["name"] for p in data["panels"]], [p["buttons"] == work["buttons"] for p in data["panels"][2:]]), (WORK_DOES, WORK_DOES, ["Browser", "Listening", "Work", "Desk"], [True, True]))
    # The copy of the whole folder, put back as the page says: the folder that is there gets another name, and the copy takes its place. Everything is back, also what a panel's file doesn't have.
    end(); sh(f"mv $HOME/.var/app/{APP} {ASIDE}-1 && cp -a {KEPT} $HOME/.var/app/{APP}"); panel()
    ok("the copy of the folder, put back in the place of another one: the build from before has every panel, the one in use, and the panel's place and size", (running(), held(), shown()), (builds(old_says), before, look))
    # And the other way: the new build, where nothing is kept, with the copy that the build before exported, and then with the folder.
    end(); sh(f"rm -rf $HOME/.var/app/{APP}"); result = put(NEW)[0]; panel(); open_(); choose("work.json"); r = review(); press("Add slate"); time.sleep(1); data = file(); close()
    ok("the new build, where nothing is kept, adds the copy that the build before exported", (result, running(), r["does"], [p["name"] for p in data["panels"]], data["panels"][2]["buttons"] == work["buttons"]), ("exit=0", builds(new["says"]), WORK_DOES, ["Browser", "Listening", "Work"], True))
    end(); sh(f"mv $HOME/.var/app/{APP} {ASIDE}-2 && cp -a {KEPT} $HOME/.var/app/{APP}"); panel(); ok("and with the copy of the folder in that one's place it has everything too", (running(), held(), shown()), (builds(new["says"]), before, look))

@part
def newer():
    """T19: files in a form that the installed build doesn't know. The file of panels, as a newer build may one day write it, is left as it is by the build before, through a start, a look and an end. Only Save anyway puts something in its place, and then it is kept next to that, to be put back by hand. A panel in such a form is not added, and that file is left too."""
    s = begin19(access=False); p15.once(s); p15.change(s, 4, "Bookmark"); p15.save(); export("mine.json"); close(); end(); form = file()["version"]
    # No build writes another form yet. This is the smallest change that makes the file one: the number that says which form it is.
    sh(f"""sed -i '0,/"version": *[0-9]*/s//"version": 99/' {CONFIG}/panels.json; sed -i '0,/"version": *[0-9]*/s//"version": 99/' {PLACE}/mine.json"""); that, mine = p15.digest(), sum_("mine.json")
    result = put(OLD)[0]; old_says = version(); panel(); shot(f"{OUT}/p23-3-newer.png")
    ok("the build from before finds a file of panels in a newer form: it shows the save before the last one, says so, and leaves the file as it is",
       (result, running(), "Reload, Ctrl+R" in names(), "Bookmark, Ctrl+D" in names(), p15.noticed(), p15.digest(), log("^panels")), ("exit=0", builds(old_says), True, False, True, that, ["panels: revision 1, in place of a file that can't be read"]))
    edit(s); want = "The file with your saved slate was written by a newer version of PointSlate. This is the one from before the last save. Save slate puts it in the file's place."
    ok("Edit says that a newer version wrote it, and what can be done", said(want), True); key("alt", "c"); time.sleep(.6)
    open_(); choose("mine.json"); w = window()
    ok("a panel in a newer form is not added: it says why, the panels are as they were, and that file is as it was", (w["said"], w["panels"], sum_("mine.json"), review()), ([NEWER_FILE], ["Browser", "Listening"], mine, None))
    # A change in the list of panels has to be saved too. It asks first, like Save slate in the editor.
    close(); open_(); mark("Listening", asks=True); ok("another panel is put in use: nothing is written, and a question", (CANT_READ in names(), p15.digest()), (True, that)); press("Cancel"); time.sleep(.6)
    ok("Cancel: all as before, with the file as it was", (window()["marked"], p15.digest(), ls()), (["Browser"], that, ["panels.backup.json", "panels.json"])); close(); end()
    ok("after a start, a look, a question and an end, the file of panels is still as it was, with nothing next to it but the save before", (p15.digest(), ls()), (that, ["panels.backup.json", "panels.json"]))
    # The newer build again. This one doesn't know that form either, so it leaves the file too: a build that does would have it as it wrote it.
    result = put(NEW)[0]; panel(); which, notice = running(), p15.noticed(); end()
    ok("after the update to the newer build, a start and an end, it is still as it was", (result, which, notice, p15.digest(), ls()), ("exit=0", builds(new["says"]), True, that, ["panels.backup.json", "panels.json"]))
    # Back once more, and this time the user says Save anyway.
    result = put(OLD)[0]; panel(); which = running(); open_(); mark("Listening", asks=True); press("Save anyway"); time.sleep(.8); w = window(); close(); end()
    ok("the build from before again, and Save anyway: the change is saved, and the file in the newer form is kept next to it under another name, as it was",
       (result, which, w["marked"], kept()[1:], ls(), p15.digest("panels.unreadable-1.json")), ("exit=0", builds(old_says), ["Listening"], (1, ["Browser", "Listening"]), ["panels.backup.json", "panels.json", "panels.unreadable-1.json"], that))
    # By hand, as the page says: the file in use gets another name first, and then a copy of the kept one takes its place.
    result = put(NEW)[0]; sh(f"cd {CONFIG} && mv panels.json panels.older.json && cp panels.unreadable-1.json panels.json"); ok("the newer build is installed again. Put back by hand, the file is the one in the newer form again", (result, p15.digest()), ("exit=0", that))
    # Nothing else in it was touched: with the number put back, which stands for a build that knows the form, it is what was saved last.
    sh(f"""sed -i '0,/"version": 99/s//"version": {form}/' {CONFIG}/panels.json"""); panel()
    ok("and with that number put back, the newer build has what was saved last", (running(), "Reload, Ctrl+R" in names(), "Bookmark, Ctrl+D" in names(), p15.noticed(), log("^panels")), (builds(new["says"]), True, True, False, ["panels: revision 2"]))

@part
def twice():
    """What Flatpak asks for an update, what it does with the file that is installed already, and with its own update. PointSlate comes as a file, and there is no place that Flatpak could ask for a newer one."""
    p22.answering(); result = put(OLD)[0]; told = p22.plain(sh(f"python3 /tmp/answer.py flatpak install --user {NEW} 2>&1; echo exit=$?"))
    ok("an update asks one thing, and Enter says yes", (result, told.splitlines()[-1], p22.questions(told), program()), ("exit=0", "exit=0", ["Proceed with these changes to the user installation? [Y/n]:"], new["program"]))
    result, told = put(NEW); print("      the same file again, Flatpak says: " + said_(told), flush=True)
    ok("the file that is installed already: Flatpak says so and ends with an error. Nothing changes, and PointSlate is installed once",
       (result, f"This version of {APP} is already installed" in told, program(), version(), sh(f"flatpak list --user --app --columns=application,branch")), ("exit=1", True, new["program"], new["says"], f"{APP}\tstable"))
    told = p22.plain(sh(f"flatpak update --user -y {APP} 2>&1; echo exit=$?")); print("      flatpak update, Flatpak says: " + said_(told), flush=True)
    ok("Flatpak's own update has nothing for PointSlate, and leaves it as it is", (told.splitlines()[-1], "Nothing to update." in told, program()), ("exit=0", True, new["program"]))
    # The one that this install came from. Others of the name may be left from installs that were cut short.
    origin = sh(f"flatpak info --user --show-origin {APP}"); place = next((row.split("\t") for row in sh("flatpak remotes --user --show-disabled --columns=name,url,options").splitlines() if row.split("\t")[0] == origin), [])
    ok("the place that Flatpak has for it is none: no address, and switched off", (len(place), place[1:2], "disabled" in (place or [""])[-1]), (3, [""], True))
    ok("and Flatpak keeps one build of it, with none before it to go back to", sh(f"ostree --repo=$HOME/.local/share/flatpak/repo log deploy/app/{APP}/x86_64/stable | grep -c '^commit '"), "1")

@part
def offline():
    """An update and the way back without the internet: like a first install, Flatpak asks Flathub about the runtime, unless it is told not to."""
    result = put(OLD)[0]; old = program(); p22.cut()
    result, told = put(NEW); print(f"      without the internet, {result}, and Flatpak says: " + said_(told), flush=True)
    ok("without the internet, the plain command doesn't update, and the build from before stays", (result, p22.UNREACHED in told, program()), ("exit=1", True, old))
    result, told = put(NEW, "--no-deps"); ok("with --no-deps it does", (result, program(), version()), ("exit=0", new["program"], new["says"]))
    result, told = put(OLD, "--no-deps"); ok("and so does the way back", (result, program()), ("exit=0", old))
    p22.restore()

parts = {"first": first, "update": update, "newer": newer, "twice": twice, "offline": offline}
__all__ = exports(parts)
if __name__ == "__main__":
    if "flatpak" not in RUN: raise SystemExit(__doc__)
    try: run(parts, sys.argv[1:])
    finally: sh(f"pkill -x pointslate; rm -rf {CONFIG} {STATE} {PLACE}"); one_screen()
