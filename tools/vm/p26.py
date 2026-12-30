"""The slate next to other programs' windows, and its buttons under the mouse (see drive.py). Needs KWrite and Dolphin in the VM: neither starts with the keyboard in a
text, which would bring up an on-screen keyboard over the slate.

As a Flatpak it needs the user's permission to talk to KWin, which every part gives it and "denied" takes away:
  flatpak override --user --talk-name=org.kde.KWin com.dlnkd.PointSlate
"""
import base64, sys
from drive import *

FLATPAK = "flatpak" in RUN
def kwin(js):
    """Runs a script in the VM's KWin."""
    sh(f"""echo {base64.b64encode(js.encode()).decode()} | base64 -d > ps/p26.js; at=/Scripting; of=org.kde.kwin.Scripting
        id=$(busctl --user call org.kde.KWin $at $of loadScript ss $HOME/ps/p26.js p26 | cut -d' ' -f2)
        busctl --user call org.kde.KWin $at/Script$id org.kde.kwin.Script run; busctl --user call org.kde.KWin $at $of unloadScript s p26""")
def window(name, change): kwin(f"for (const w of workspace.stackingOrder) if (w.resourceClass == '{name}') {{ {change} }}"); time.sleep(.3)
def put(name, x, y, width, height): window(name, f"w.setMaximize(false, false); w.frameGeometry = {{x: {x}, y: {y}, width: {width}, height: {height}}}; workspace.activeWindow = w;")
KWRITE, DOLPHIN = "org.kde.kwrite", "org.kde.dolphin"

def begin(may=True):
    """KWrite from 100,60 to 600,400, and the slate, which is 434 by 222."""
    if FLATPAK: sh("flatpak override --user " + ("--talk-name=org.kde.KWin" if may else "--reset") + " com.dlnkd.PointSlate")
    sh("pkill -x kwrite; pkill -x dolphin"); fresh(); sh("pkill -x receiver")
    start("kwrite", "/dev/null"); time.sleep(2.5); put(KWRITE, 100, 60, 500, 340)
    return at()
def at():
    """Where the slate's top left is."""
    return tuple(int(n) for n in re.search(r"panel: (?:dropped )?at (\d+),(\d+)", log("^panel: .*at [0-9]")[-1]).groups())
def drag(x, y):
    """Drags the slate by the space left of its buttons, so that its top left would come to x,y. Returns where it is before it is let go, and after."""
    move(20, 500); time.sleep(.05); left, top = at(); hold = (left + 6, top + 111); move(*hold); time.sleep(.12); button(True); time.sleep(.06)
    for n in range(1, 11): move(hold[0] + (x - left) * n / 10, hold[1] + (y - top) * n / 10); time.sleep(.02)
    time.sleep(.15); held = box()[:2]; button(False); time.sleep(.25)
    return held, at()
def lands(name, to, want):
    # From somewhere else: to where it is already, it isn't dragged at all.
    drag(780, 480); held, dropped = drag(*to)
    # The pointer of the VM is not exact to the point, and the picture is looked at in steps of two.
    if want == to: ok(name, near(dropped, to, 1) or dropped, True)
    else: ok(name, dropped, want)
    ok("  and it was there before it was let go", near(held, dropped, 2) or held, True)

def snap():
    begin()
    lands("near the right side of a window, the slate goes to it", (607, 150), (600, 150))
    lands("a little further away it stays where it is dragged", (620, 150), (620, 150))
    lands("below a window, and in line with its left side", (106, 407), (100, 400))
    lands("inside a window's corner", (171, 184), (166, 178))
def order():
    begin(); start("dolphin", "/dev/null"); time.sleep(2.5); put(DOLPHIN, 560, 40, 200, 500)
    lands("an edge behind another window doesn't count", (606, 150), (606, 150))
    put(KWRITE, 100, 60, 500, 340); lands("it does when its window is in front", (606, 150), (600, 150))
    window(KWRITE, "w.minimized = true;"); lands("a minimized window has no edges", (606, 150), (606, 150))
    window(KWRITE, "w.minimized = false;"); sh("pkill -x kwrite"); time.sleep(.5); lands("nor has one that was closed", (606, 150), (606, 150))
    lands("the other one still has", (766, 150), (760, 150))
def quiet():
    """KWin keeps nothing of it, and a click on the slate's edge doesn't move it."""
    begin(); drag(606, 150); before = at(); left, top = before
    for _ in range(5): click(left + 6, top + 111)
    ok("clicks on its edge move nothing", at(), before)
    ok("the script is out of KWin again", sh("busctl --user call org.kde.KWin /Scripting org.kde.kwin.Scripting isScriptLoaded s pointslate-neighbors"), "b false")
    ok("KWin was asked for each of them", len(log("^neighbors: [0-9]")) >= 6, True)
    sh("busctl --user call $(busctl --user list --unique | awk '/pointslate/{print $1; exit}') /Neighbors com.dlnkd.PointSlate.Neighbors Tell s 1,1,1,1"); n = len(log("^neighbors: [0-9]"))
    time.sleep(.3); ok("another program's answer doesn't count", len(log("^neighbors: [0-9]")), n)
def denied():
    if not FLATPAK: return print("SKIPPED: only a Flatpak needs the permission")
    begin(may=False)
    lands("without the permission the slate is dragged as ever", (606, 150), (606, 150)); ok("and the log says why", len(log("^neighbors: KWin")) > 0, True)
def allowed():
    if not FLATPAK: return print("SKIPPED: only a Flatpak needs the permission")
    begin(); lands("with the permission it goes to the window", (606, 150), (600, 150))

def hover():
    fresh(); sh("pkill -x receiver"); time.sleep(1); s = where(); l, t = s["box"][:2]
    def look(name):
        """The gap left of "Next tab", and its color."""
        im = Image.open(shot(f"{OUT}/p26-{name}.png")).convert("RGB"); return im.getpixel((l + 16 + 136 - 1, t + 62)), im.getpixel((l + 16 + 136 + 20, t + 16 + 12))
    move(400, 200); time.sleep(.4); ring, fill = look("away")
    move(*s["next"]); time.sleep(.4); ring_on, fill_on = look("over"); ok("a button under the mouse has a ring and is lighter", (sum(ring_on) > sum(ring) + 200, sum(fill_on) > sum(fill)), (True, True))
    button(True); time.sleep(.2); pressed = look("pressed")[0]; ok("a pressed one still has its own ring", pressed, (255, 255, 255)); move(*s["edge"]); button(False); time.sleep(.4)
    ok("it is gone with the mouse", look("left"), (ring, fill)); ok("nothing was tapped", taps(), 0)
    move(*s["next"]); time.sleep(.2); button(True); time.sleep(.1); move(*s["find"]); time.sleep(.4); ok("nor is it there once a held mouse has left it", look("away-held"), (ring, fill)); button(False)
    move(l + 149, t + 62); time.sleep(.2); button(True)
    for n in range(1, 11): move(l + 149 - 20 * n, t + 62 - 10 * n); time.sleep(.02)
    button(False); time.sleep(.4); l, t = at(); ok("dragged by the gap next to it, it isn't lit", look("dragged"), (ring, fill)); s = where(); l, t = s["box"][:2]
    move(*s["play"]); time.sleep(.4); shot(f"{OUT}/p26-blocked.png")
    move(400, 200); time.sleep(.4); ok("and gone from the slate", look("gone"), (ring, fill))

def middle():
    """A click with the middle button hides the slate, wherever it is on it."""
    def shown(): return log("^panel: \\(shown\\|hidden\\)")[-1:]
    def back(): sh(RUN); time.sleep(1); return box()
    fresh(); s = where(); request("allow"); click(400, 200); time.sleep(.3); n = recv()["losses"]
    for place in ("next", "gap", "edge"):
        click(*s[place], which="middle"); time.sleep(.6)
        ok(f"on the {place}: it is hidden", (shown(), slate(Image.open(shot(f"{OUT}/p26-middle.png")).convert("RGB").crop((0, 0, W, H - 48)))), (["panel: hidden"], []))
        ok("  and starting PointSlate again brings it back where it was", back(), s["box"]); move(400, 200); time.sleep(.2)
    ok("nothing was tapped, and the keyboard stayed where it was", (taps(), recv()["losses"]), (0, n))
    move(*s["next"]); time.sleep(.2); button(True, "middle"); time.sleep(.1); move(400, 200); time.sleep(.1); button(False, "middle"); time.sleep(.5); ok("let go somewhere else, it stays", box(), s["box"])
    move(*s["next"]); time.sleep(.2); button(True); time.sleep(.1); button(True, "middle"); time.sleep(.1); button(False, "middle"); time.sleep(.4); there = box(); button(False); time.sleep(.4); ok("nor while a button is held, which then taps", (there, taps()), (s["box"], 1))
    move(*s["gap"]); time.sleep(.2); button(True); move(s["gap"][0] - 100, s["gap"][1] - 60); time.sleep(.2); button(True, "middle"); time.sleep(.1); button(False, "middle"); time.sleep(.4); button(False); time.sleep(.4)
    ok("nor while it is dragged", near(box()[:2], (s["box"][0] - 100, s["box"][1] - 60), 1), True)
    s = where(); click(*s["find"], which="middle"); time.sleep(.6); back(); before = taps(); move(400, 200); time.sleep(.1); click(*s["find"]); time.sleep(.5); ok("after it came back a tap works", taps(), before + 1)
    ok("GTK has no complaints", log("CRITICAL\\|panicked"), [])

if __name__ == "__main__":
    run({f.__name__: f for f in (snap, order, quiet, denied, allowed, hover, middle)}, sys.argv[1:])
