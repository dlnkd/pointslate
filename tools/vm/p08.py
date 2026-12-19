"""A second setup: Plasma 6.6, which reports neither modifiers nor layouts to the panel (see drive.py). Usage: p08.py [first|held|one|two|sticky|quick]...

"sticky" and "held" also make sense on a desktop that reports them.
"""
import sys

from drive import *

REPORTS = os.environ.get("PS_REPORTS", "no") == "yes"
seen = 0
def got():
    global seen
    lines = sh("grep -a '^down\\|^up\\|^code' ps/receiver.log").splitlines(); new = lines[seen:]; seen = len(lines); return new
def events(): return [l for l in got() if not l.startswith("code")]
def chord(*names): return [f"down {n}" for n in names] + [f"up {n}" for n in reversed(names)]
CTRL_Z, CTRL_L, CTRL_SHIFT_T = chord("Control_L", "z"), chord("Control_L", "l"), chord("Control_L", "Shift_L", "T")
def hold(code, down): send({"type": "key", "data": {"key": {"type": "qcode", "data": code}, "down": down}})
def said(): return log("^tap")[-1].split(": ", 1)[1]
def begin(names, first=0, french=False):
    global seen
    layouts(names); layout(first); fresh(); seen = 0; s = where(); request("allow", french=french); click(400, 200); time.sleep(.2); start = got(); click(*s["status"]); time.sleep(.3)
    ok(f"{names}: allowed and armed, and no key reached the app", (log("access")[-1], start + got()), ("access granted", [])); return s

def first():
    """From a system without PointSlate to the first shortcut, the way a user does it. Needs ~/PointSlate-test.flatpak in the VM."""
    global seen
    layouts("us"); sh("pkill -x pointslate; pkill -x receiver; flatpak uninstall --user -y --delete-data com.dlnkd.PointSlate"); ok("not installed", sh("flatpak info com.dlnkd.PointSlate > /dev/null 2>&1; echo $?"), "1")
    began = time.time(); sh("flatpak install --user -y ~/PointSlate-test.flatpak"); ok("one command installs it", sh("flatpak info --user --show-permissions com.dlnkd.PointSlate").split(), ["[Context]", "sockets=wayland;"]); print(f"      {time.time() - began:.0f} s")
    start("$HOME/ps/receiver", "$HOME/ps/receiver.log"); time.sleep(2.5); seen = 0
    key("meta_l"); time.sleep(2); text("pointslate"); time.sleep(2.5); shot(f"{OUT}/first-1-menu.png"); key("ret"); time.sleep(3)
    if sh("pgrep -x pointslate"): print("      started from the app menu")
    else: print("      NOT in the app menu: started with flatpak run"); key("esc"); key("esc"); time.sleep(.5)
    from_menu = bool(sh("pgrep -x pointslate"))
    if not from_menu: panel()
    click(400, 200); got(); shot(f"{OUT}/first-2-preview.png"); s = where(); click(*s["reopen"]); time.sleep(.5); ok("preview: a tap sends nothing", got(), [])
    if not from_menu: ok("and the panel explains it", said(), "This would send Ctrl+Shift+T. Nothing was sent.")
    request("allow"); click(400, 200); got(); shot(f"{OUT}/first-3-allowed.png"); click(*s["reopen"]); time.sleep(.5); ok("allowed, not armed yet: nothing", got(), [])
    click(*s["status"]); time.sleep(.3); click(*s["reopen"]); time.sleep(.5); shot(f"{OUT}/first-4-tap.png"); ok("armed: one tap, one Ctrl+Shift+T", events(), CTRL_SHIFT_T)
    end_access(); click(400, 200); got(); click(*s["reopen"]); time.sleep(.5); ok("End in Plasma's tray: nothing is sent any more", (portal("session"), got()), (0, []))
    print(f"      {time.time() - began:.0f} s in all, with the waits of this test")

def held():
    s = begin("de")
    for name, code, sym in (("Shift", "shift", "Shift_L"), ("Ctrl", "ctrl", "Control_L"), ("Alt", "alt", "Alt_L"), ("AltGr", "alt_r", "ISO_Level3_Shift")):
        hold(code, True); time.sleep(.3); down = events(); click(*s["undo"]); time.sleep(.4); during = got(); why = said(); hold(code, False); time.sleep(.3); up = events()
        ok(f"{name} held on a real keyboard: nothing is sent, and it isn't released", (down, during, up, why), ([f"down {sym}"], [], [f"up {sym}"], "Let go of the keyboard first. Nothing was sent."))
        click(400, 200); got(); click(*s["undo"]); time.sleep(.4); ok(f"after {name}: works again", events(), CTRL_Z)
    bad = []
    for n in range(20):
        click(400, 200); move(s["undo"][0] + 2, s["undo"][1]); time.sleep(.1); move(*s["undo"]); time.sleep(.1); got(); hold("alt", True); button(True); button(False); time.sleep(.3); hold("alt", False); time.sleep(.2); keys = events()
        if keys != chord("Alt_L"): bad.append(keys)
    ok("Alt goes down right before the click, 20 times: never sent", bad, [])
    click(400, 200); key("caps_lock"); time.sleep(.3); got(); click(*s["undo"]); time.sleep(.4); tapped = got(); key("ctrl", "y"); time.sleep(.3); typed = got(); key("caps_lock"); ok("Caps Lock on: the same as on a real keyboard", (tapped == typed, len(tapped)), (True, 6))

def one():
    for name, z in (("us", "z"), ("de", "y"), ("fr", "w")):
        s = begin(name, french=name == "fr")
        for what, real, tile, want in (("Ctrl+Z", ["ctrl", z], "undo", CTRL_Z), ("Ctrl+Shift+T", ["ctrl", "shift", "t"], "reopen", CTRL_SHIFT_T)):
            click(*s[tile]); time.sleep(.4); tapped = got(); click(400, 200); key(*real); time.sleep(.4); ok(f"{name}: {what} is the same as on a real keyboard, key for key", (tapped == got(), [l for l in tapped if l[:4] != "code"]), (True, want))

def two():
    for first, name in enumerate(("US", "German")):
        s = begin("us,de", first); shot(f"{OUT}/p08-two-{first}.png"); click(*s["undo"]); time.sleep(.4)
        ok(f"{name} on, of two layouts: Undo isn't sent, and the panel says why", (got(), "doesn't say which layout" in said()), ([], True))
        for tile, want in (("tile", CTRL_L), ("reopen", CTRL_SHIFT_T)): click(*s[tile]); time.sleep(.4); ok(f"   {tile} is on the same keys in both, so it works", events(), want)
        layout(1 - first); time.sleep(.3); click(*s["undo"]); click(*s["tile"]); time.sleep(.4); ok("   after switching: the same", events(), CTRL_L)
    layouts("us"); time.sleep(.5); click(*s["status"]); time.sleep(.3); got(); click(*s["undo"]); time.sleep(.4); ok("only one layout left: Undo works", events(), CTRL_Z)

def sticky():
    """With sticky keys, a modifier stays on after it was pressed and released."""
    set_ = lambda on: (sh(f"for k in StickyKeys StickyKeysLatch; do kwriteconfig6 --notify --file kaccessrc --group Keyboard --key $k {on}; done; for do in UnloadPlugin LoadPlugin; do busctl --user call org.kde.KWin /Plugins org.kde.KWin.Plugins $do s StickyKeysPlugin; done"), time.sleep(1.5))
    layouts("us"); set_("true")
    try:
        click(400, 200); fresh(); global seen; seen = 0; s = where(); click(400, 200); key("shift"); time.sleep(.2); got(); text("a"); text("a"); time.sleep(.3); on = events()
        ok("sticky keys are on: Shift stays for one letter", [e for e in on if e.startswith("down") and "Shift" not in e], ["down A", "down a"])
        s = begin("us,de"); text("a"); time.sleep(.3); ok("after access began, Shift isn't left on", events(), chord("a"))
        click(*s["tile"]); time.sleep(.5); first = events(); text("a"); time.sleep(.3); print("      Address:", first, "|", said()); ok("after a shortcut, no modifier is left on", events(), chord("a"))
    finally: set_("false")

def quick():
    s = begin("us"); move(*s["tile"]); time.sleep(.2)
    for _ in range(40): button(True); button(False); time.sleep(.05)
    time.sleep(.8); ok("40 quick taps, about 12 a second: 40 exact shortcuts", events(), CTRL_L * 40)

run({"first": first, "held": held, "one": one, "two": two, "sticky": sticky, "quick": quick}, sys.argv[1:])
