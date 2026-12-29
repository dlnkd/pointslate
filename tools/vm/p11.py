"""The P11 checks, with T10: where the panel is, how large, and what happens when screens change (see drive.py).
Usage: p11.py [scales|restart|rotate|held|files|smaller|unplug|plugged]...

The second screen is the kernel's virtual one (vkms), and unplugging is a real hotplug event. "unplug" and "plugged" need sudo without a password in the VM.
"""
import sys

from drive import *

FULL = (434, 222)
# Plasma's floating taskbar is 54 high, but only keeps 46 for itself. The panel's normal place is 16 from the bottom right of what is left, with room for the shadow of its own taskbar.
ONE, TWO = "Virtual-1", "Virtual-2"
def saved(): return json.loads(sh(f"cat {STATE}/placement.json"))
def spot():
    """What the panel says about itself: place, size, scale, screen, and that screen's width and height."""
    m = re.fullmatch(r'panel: at (-?\d+),(-?\d+) (\d+)x(\d+) ([\d.]+)% on Some\(\("(.*)", (\d+), (\d+)\)\)', log("^panel: at")[-1]); return m and ((int(m[1]), int(m[2])), (int(m[3]), int(m[4])), round(float(m[5])), m[6], (int(m[7]), int(m[8])))
def kscreen(*settings): sh("kscreen-doctor " + " ".join(settings)); time.sleep(3)
def full():
    """All screens, in one picture the right way up."""
    sh("rm -f /tmp/p11.png; spectacle -b -n -f -o /tmp/p11.png; for n in $(seq 30); do [ -s /tmp/p11.png ] && break; sleep .2; done; sleep .5")
    subprocess.run(["scp", "-q", *SSH[1:-1], f"{HOST}:/tmp/p11.png", f"{OUT}/p11-full.png"], check=True); return f"{OUT}/p11-full.png"
def place(x, y, scale=100, screen="", start=True, version=5):
    """Starts PointSlate with this saved."""
    sh(f"pkill -x pointslate; sleep .4; mkdir -p {STATE}"); d = json.dumps({"version": version, "x": x, "y": y, "scale": scale * (10 if version == 5 else 1), "padding": 16, "screen": screen}, separators=(",", ":")); sh(f"echo '{d}' > {STATE}/placement.json")
    if start: panel()
def there(name, at, size, scale=1, png=None):
    """The panel can be seen where it says that it is, and that is the place wanted, in the screen's own pixels at this scale."""
    move(W // 2, 20); time.sleep(.3); got = seen(png or shot(f"{OUT}/p11.png")); want = tuple(round(v * scale) for v in (*at, at[0] + size[0], at[1] + size[1])); ok(name, (near(got, want, 5) or (got, want), spot()[:2]), (True, (at, size)))
def inside(area, at, size): return at[0] >= 0 and at[1] >= 0 and at[0] + size[0] <= area[0] and at[1] + size[1] <= area[1]
def again(): sh("pkill -x pointslate; sleep .5"); panel()
def card(name): return sh(f"basename $(dirname $(readlink -f /sys/class/drm/card*-{name}))")
def set_plug(name, state): sh(f"echo {state} | sudo -n tee /sys/class/drm/{card(name)}-{name}/status; sudo -n udevadm trigger -c change /sys/class/drm/{card(name)}"); time.sleep(4)
def unplug(name):
    if name in sh("ls /sys/class/drm"): set_plug(name, "off")
def plug_in(name): sh("sudo -n modprobe vkms"); time.sleep(2); set_plug(name, "on")
def one_screen():
    unplug(TWO); kscreen(f"output.{ONE}.scale.1", f"output.{ONE}.rotation.none")

def scales():
    """T10's first half: every corner of the screen at every scale of the desktop. The panel is whole, and as large as fits."""
    one_screen(); fresh(); normal = spot(); ok("a first start: the normal place", (normal[:3], near(where()["box"], (830, 506, 1264, 728))), (((830, 506), FULL, 100), True))
    for scale, area in ((1, (1280, 800)), (1.5, (853, 533)), (2, (640, 400))):
        kscreen(f"output.{ONE}.scale.{scale}")
        for size in (70, 100, 200):
            for x, y in ((0, 0), (3000, 0), (0, 3000), (3000, 3000)):
                place(x, y, size); at, now, shown, *_ = spot(); move(W // 2, 20); time.sleep(.2); got = seen(shot(f"{OUT}/p11-{scale}-{size}.png")); want = tuple(round(v * scale) for v in (*at, at[0] + now[0], at[1] + now[1]))
                corner = (at[0] == 0 if x == 0 else at[0] + now[0] == area[0], at[1] == 0 if y == 0 else at[1] + now[1] == area[1])
                # Over the taskbar, some of it can be hard to see against the taskbar's own color. So compare its top and left there.
                ok(f"{scale:.0%}, {size}%, {'left' if x == 0 else 'right'} {'top' if y == 0 else 'bottom'}: {shown}%, whole, and in its corner", (inside(area, at, now), corner, shown == size or shown < size and (now[0] > area[0] * .8 or now[1] > area[1] * .8), near(got[:3], want[:3], 5) or (got, want), saved()["scale"]), (True, (True, True), True, True, size * 10))
    kscreen(f"output.{ONE}.scale.1")

def restart():
    one_screen(); fresh(); place(300, 100, 77); there("a new start: same place and size", (300, 100), spot()[1]); one = spot(); again(); ok("and once more", spot(), one)
    toggle(); again(); ok("hidden, and started again: the panel is there", bool(seen(shot(f"{OUT}/p11.png"))), True)
    sh("pkill -9 -x pointslate"); panel(); ok("after a crash: as before it", spot(), one)
    place(500, 60, 200); large = spot(); kscreen(f"output.{ONE}.scale.2"); again(); small = spot(); ok("started at 200%: smaller, and whole", (small[2] < large[2], inside((640, 400), *small[:2]), saved()["scale"]), (True, True, 2000)); kscreen(f"output.{ONE}.scale.1"); ok("back at 100%: as large as before, in its place", spot(), large)
    place(500, 60, 200, ONE, start=False); kscreen(f"output.{ONE}.scale.2"); panel(); ok("the same on a screen chosen by name", spot()[2], small[2]); kscreen(f"output.{ONE}.scale.1"); ok("and large again", spot()[:3], large[:3])
    menu(); act("Reset size and position"); key("alt", "c"); time.sleep(.6); there("Reset size and position: the normal place", (830, 506), FULL); again(); there("and after a new start too", (830, 506), FULL)

def rotate():
    one_screen(); fresh(); place(700, 400, 126); before = spot()
    for turn, area, scale in (("left", (800, 1280), 1), ("inverted", (1280, 800), 1), ("right", (800, 1280), 1), ("right", (400, 640), 2), ("none", (1280, 800), 1)):
        kscreen(f"output.{ONE}.rotation.{turn}", f"output.{ONE}.scale.{scale}"); at, size, shown, name, now = spot(); got = seen(full()); want = tuple(round(v * scale) for v in (*at, at[0] + size[0], at[1] + size[1]))
        ok(f"turned {turn} at {scale:.0%}: on the screen, whole, and it knows the screen's size", (inside(area, at, size), now, near(got, want, 5) or (got, want)), (True, area, True))
    ok("in the end it is where it was", spot(), before)

def held():
    """A change of the screen ends a tap in progress, because another tile may be under the pointer. Afterwards the panel works at once."""
    one_screen(); fresh(); s = where(); request("allow"); click(400, 200); keys = lambda: sh("grep -a '^down' ps/receiver.log").splitlines()
    click(*s["tile"]); time.sleep(.4); ok("before: a tap works", keys(), ["down Control_L", "down l"]); sent = 2
    for name, change, back in (("scale", "scale.1.5", "scale.1"), ("rotation", "rotation.left", "rotation.none")):
        move(*s["tile"]); time.sleep(.2); button(True); time.sleep(.2); kscreen(f"output.{ONE}.{change}"); button(False); time.sleep(.5); ok(f"{name} changed between press and release: nothing sent", len(keys()), sent)
        kscreen(f"output.{ONE}.{back}"); click(400, 200); s = where(); click(*s["tile"]); time.sleep(.4); sent += 2; ok("the next tap works", len(keys()), sent)

def files():
    one_screen(); fresh()
    for name, content in (("empty", ""), ("cut off", '{"version":4,"x":1'), ("from a newer version", '{"version":9,"x":0,"y":0,"scale":100,"padding":16,"screen":""}'), ("a megabyte", None)):
        sh(f"pkill -x pointslate; mkdir -p {STATE}; " + (f"head -c 1000000 /dev/zero > {STATE}/placement.json" if content is None else f"printf '%s' '{content}' > {STATE}/placement.json")); panel(); there(f"placement file {name}: the normal place", (830, 506), FULL)
    for name, content, scale in (("compact in a corner, from version 1", '{"version":1,"corner":"top-left","size":"compact","shown":"handle","screen":""}', 77), ("large, from version 2", '{"version":2,"corner":"top-left","size":"large","screen":""}', 126)):
        sh(f"pkill -x pointslate; printf '%s' '{content}' > {STATE}/placement.json"); panel(); ok(f"{name}: taken over, and shown", (spot()[0], spot()[2], bool(seen(shot(f"{OUT}/p11.png")))), ((16, 16), scale, True))
    sh(f"chmod 500 {STATE}; chmod 400 {STATE}/placement.json"); menu(); act("Reset size and position"); ok("the folder can't be written: the window says so", any(n.startswith("This couldn't be saved") for n in names()), True); shot(f"{OUT}/p11-unsaved.png"); key("alt", "c"); time.sleep(.6)
    there("but it counts for now", (830, 506), FULL); sh(f"chmod 700 {STATE}; chmod 600 {STATE}/placement.json"); x, y = where()["edge"]; move(x + 1, y); time.sleep(.1); move(x, y); button(True); [move(x - 20 * n, y - 10 * n) for n in range(1, 11)]; time.sleep(.2); button(False); time.sleep(.5); ok("and once it can be written, the next change is saved", (saved().get("x"), saved().get("y")), (630, 406))

def smaller():
    """T10 in its own words: the chosen screen is unplugged, and PointSlate starts with only a smaller one."""
    one_screen(); fresh(); kscreen(f"output.{ONE}.scale.2"); place(900, 500, 200, TWO); at, size, shown, name, area = spot(); ok("large on a screen that is gone, started on 640 x 400: smaller and whole, on the screen that is left", (name, area, inside(area, at, size), shown < 200), (ONE, (640, 400), True, True))
    menu(); shot(f"{OUT}/p11-smaller.png"); ok("the editing window says why", any("isn't connected. The slate goes back" in n for n in names()), True)
    act("Reset size and position"); key("alt", "c"); time.sleep(.6); ok("Reset: the screen is forgotten", (saved()["screen"], saved()["scale"]), ("", 1000)); kscreen(f"output.{ONE}.scale.1"); there("back at 100%: the normal place", (830, 506), FULL)

def unplug_():
    """T10's second half."""
    one_screen(); fresh(); request("allow"); click(400, 200); menu(); ok("one screen: no choice of screens", any(n.startswith(("Automatic", TWO)) for n in names()), False); key("alt", "c"); time.sleep(.5); plug_in(TWO); place(200, 100, 126, TWO); home = spot(); ok("the saved screen is there: the panel is on it", home[3], TWO); full()
    unplug(TWO); ok("unplugged: still running, and whole on the other screen", (sh("pgrep -x -c pointslate"), spot()[3], inside(spot()[4], *spot()[:2])), ("1", ONE, True)); menu(); ok("the window says why", any("isn't connected. The slate goes back" in n for n in names()), True); shot(f"{OUT}/p11-missing.png"); key("alt", "c"); time.sleep(.5)
    plug_in(TWO); ok("plugged in again: the panel goes back to its place", spot(), home); unplug(TWO); again(); ok("started without it: on the other screen", spot()[3], ONE); plug_in(TWO); ok("and plugged in later: the panel goes there", spot(), home)
    unplug(TWO); menu(); act("Reset size and position"); key("alt", "c"); time.sleep(.6); ok("reset while it is unplugged: the screen is forgotten", (saved()["screen"], spot()[3]), ("", ONE)); plug_in(TWO); ok("so it stays when that one returns", spot()[3], ONE)
    unplug(TWO); unplug(ONE); time.sleep(2); ok("no screen at all: still running", sh("pgrep -x -c pointslate"), "1"); set_plug(ONE, "on"); time.sleep(2); ok("a screen returns: the panel is on it", spot()[3], ONE); move(300, 300); time.sleep(1); ok("and can be seen", bool(seen(full())), True)
def plugged():
    """A screen that comes or goes while the panel is in use."""
    one_screen(); fresh(); request("allow"); click(400, 200); keys = lambda: len(sh("grep -a '^down' ps/receiver.log").splitlines())
    for change in (plug_in, unplug): change(TWO); ok(f"{change.__name__}: still allowed, and still running", (portal("session"), sh("pgrep -x -c pointslate")), (1, "1"))
    # With one screen again, because QEMU's pointer isn't where the desktop shows it while there are two.
    n = keys(); click(400, 200); click(*where()["tile"]); time.sleep(.4); ok("and a tap works", keys() - n, 2)

parts = {"scales": scales, "restart": restart, "rotate": rotate, "held": held, "files": files, "smaller": smaller, "unplug": unplug_, "plugged": plugged}
__all__ = exports(parts)
if __name__ == "__main__":
    try: run(parts, sys.argv[1:])
    finally: one_screen()
