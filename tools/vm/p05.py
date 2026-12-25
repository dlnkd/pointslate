"""T05 and T06 on a device, as far as a VM allows (see drive.py). Usage: p05.py [t05|t06]...

The traces in crates/pointslate-core/tests cover far more cases. This checks that real events lead to the same result.
"""
import sys

from drive import *

seen = 0
def keys():
    """Every key event that reached the receiver since the last call."""
    global seen
    lines = sh("grep -a '^down\\|^up' ps/receiver.log").splitlines(); new = lines[seen:]; seen = len(lines); return new
CTRL_L = ["down Control_L", "down l", "up l", "up Control_L"]

def ready():
    global seen
    plug(); fresh(); seen = 0; s = where(); request("allow"); click(400, 200); click(*s["status"]); time.sleep(.3); keys(); return s

def t05():
    s = ready(); T = s["tile"]; l, t, r, b = s["box"]; away = (l - 100, t - 50)
    for _ in range(5):
        move(*T); time.sleep(.1); button(True); time.sleep(.05); move(*away); time.sleep(.05); move(*T); time.sleep(.05); button(False); time.sleep(.05)
        finger("begin", 0, *T); time.sleep(.05); finger("move", 0, *away); time.sleep(.05); finger("move", 0, *T); time.sleep(.05); finger("end", 0); time.sleep(.05)
    time.sleep(.6); ok("slide out, back and release, 5 by mouse and 5 by touch: nothing", keys(), [])
    tap(T); time.sleep(.4); ok("a tap still works", keys(), CTRL_L)
    # KWin only delivers clicks during a touch if the mouse is on the panel already.
    def interrupt(name, spot, undo):
        move(spot[0] + 2, spot[1]); time.sleep(.2); move(*spot); time.sleep(.3)
        finger("begin", 0, *T); time.sleep(.2); button(True); time.sleep(.05); button(False); time.sleep(.6); finger("end", 0); time.sleep(.4)
        ok(f"{name} while a finger is on a tile: nothing", keys(), [])
        undo(); time.sleep(.8); click(400, 200); time.sleep(.6); click(*s["status"]); time.sleep(.3); keys(); tap(T); time.sleep(.4); ok("works again once armed", keys(), CTRL_L); time.sleep(.6)
    interrupt("pausing", s["status"], lambda: None)
    interrupt("opening the editor", s["edit"], lambda: key("alt", "f4"))
    def expand():
        h = box(); click((h[0]+h[2])//2, (h[1]+h[3])//2)
    interrupt("opening the panel's window", s["grip"], lambda: key("alt", "f4"))
    collapse(s); expand(); time.sleep(.5); click(400, 200); click(*s["status"]); time.sleep(.3); keys(); tap(T); time.sleep(.4); ok("collapsed and brought back, it works once armed", keys(), CTRL_L)
    finger("begin", 0, *T); time.sleep(.2); sh("loginctl lock-session $(loginctl list-sessions --no-legend | awk '$4==\"seat0\"{print $1}')"); time.sleep(3); shot(f"{OUT}/t05-locked.png")
    finger("end", 0); time.sleep(.3); tap(T); time.sleep(.5); sh("loginctl unlock-session $(loginctl list-sessions --no-legend | awk '$4==\"seat0\"{print $1}')"); time.sleep(2.5)
    ok("locking the screen while a finger is on a tile, and tapping there while it is locked: nothing", keys(), []); shot(f"{OUT}/t05-unlocked.png")

def t06():
    s = ready(); T, R = s["tile"], s["reopen"]
    for order in ((0, 1), (1, 0)):
        finger("begin", 0, *T); time.sleep(.05); finger("begin", 1, *R); time.sleep(.05)
        for slot in order: finger("end", slot); time.sleep(.05)
    time.sleep(.6); ok("two fingers at once: nothing", keys(), [])
    move(T[0] + 2, T[1]); time.sleep(.2); move(*T); time.sleep(.3)
    for _ in range(5):
        tap(T); button(True); time.sleep(.03); button(False); time.sleep(.7)
    ok("5 touches, each followed at once by a click on the same spot: 5 shortcuts", keys(), CTRL_L * 5)
    for _ in range(5):
        finger("begin", 0, *T); time.sleep(.05); button(True); time.sleep(.03); button(False); time.sleep(.03); finger("end", 0); time.sleep(.7)
    ok("5 touches with the click during the touch: 5 shortcuts", keys(), CTRL_L * 5)
    tap(T); tap(T); time.sleep(.7); ok("two deliberate touches: 2", keys(), CTRL_L * 2)
    button(True); time.sleep(.05); button(False); time.sleep(.2); button(True); time.sleep(.05); button(False); time.sleep(.4); ok("two deliberate clicks: 2", keys(), CTRL_L * 2)
    tap(T); time.sleep(.8); button(True); time.sleep(.05); button(False); time.sleep(.4); ok("a touch, and a click well after it: 2", keys(), CTRL_L * 2)
    ok("the last one was a click", log("^tap")[-1].split(": ")[0].split("by=")[1], "Mouse")

if __name__ == "__main__": run({"t05": t05, "t06": t06}, sys.argv[1:])
