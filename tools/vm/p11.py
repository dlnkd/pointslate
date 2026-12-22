"""The P11 checks, with T10: where the panel is, how large, and what happens when screens change (see drive.py).
Usage: p11.py [corners|sizes|window|restart|rotate|armed|unplug|files|smaller]...

The second screen is the kernel's virtual one (vkms), and unplugging is a real hotplug event. It needs sudo without a password in the VM.
"""
import sys

from drive import *

CORNERS, SIZES = ["top-left", "top-right", "bottom-left", "bottom-right"], {"compact": (336, 268), "standard": (426, 312), "large": (532, 380)}
# Plasma's floating taskbar is 54 high, but only keeps 46 for itself.
MARGIN, TASKBAR, SLATE = 16, 46, (0x18, 0x26, 0x3b)
ONE, TWO = "Virtual-1", "Virtual-2"
ACT = """import gi, sys; gi.require_version('Atspi', '2.0'); from gi.repository import Atspi
def walk(o):
    yield o
    for n in range(o.get_child_count()): yield from walk(o.get_child_at_index(n))
desk = Atspi.get_desktop(0)
for n in range(desk.get_child_count()):
    if desk.get_child_at_index(n).get_name() == 'pointslate':
        for o in walk(desk.get_child_at_index(n)):
            if o.get_name() == NAME and o.get_action_iface() and o.get_action_iface().get_n_actions(): print(o.get_action_iface().do_action(0)); sys.exit()
print('missing')"""

def act(name):
    """Presses a button by its name, as a screen reader does."""
    done = sh(f"echo {base64.b64encode(f'NAME = {name!r}{chr(10)}{ACT}'.encode()).decode()} | base64 -d | timeout 20 python3 -").splitlines()[-1]; time.sleep(.5)
    if done != "True": ok(f"{name} can be pressed", done, "True")
def names(): return [name for _, _, name in tree()]
def saved(): return json.loads(sh(f"cat {STATE}/placement.json"))
def spot():
    """What the panel says about itself: corner, size, screen, and that screen's width and height."""
    m = re.fullmatch(r'panel: (\S+) (\S+) on Some\(\("(.*)", (\d+), (\d+)\)\)', log("^panel: ")[-1]); return m and (m[1], m[2], m[3], (int(m[4]), int(m[5])))
def kscreen(*settings): sh("kscreen-doctor " + " ".join(settings)); time.sleep(3)
def full():
    """All screens, in one picture the right way up."""
    sh("rm -f /tmp/p11.png; spectacle -b -n -f -o /tmp/p11.png; for n in $(seq 30); do [ -s /tmp/p11.png ] && break; sleep .2; done; sleep .5")
    subprocess.run(["scp", "-q", *SSH[1:-1], f"{HOST}:/tmp/p11.png", f"{OUT}/p11-full.png"], check=True); return f"{OUT}/p11-full.png"
def seen(png, left=0, right=None):
    """The box around everything in the panel's color, in the part of a picture between two columns."""
    im = Image.open(png).convert("RGB").crop((left, 0, right or Image.open(png).width, Image.open(png).height)); px = im.load()
    at = [(x, y) for y in range(0, im.height, 2) for x in range(0, im.width, 2) if px[x, y] == SLATE]
    return at and (min(x for x, _ in at) + left, min(y for _, y in at), max(x for x, _ in at) + left + 2, max(y for _, y in at) + 2)
def expected(corner, size, screen, scale=1, bar=TASKBAR):
    (w, h), (sw, sh_) = SIZES[size], screen
    x = MARGIN if "left" in corner else sw - MARGIN - w; y = MARGIN if "top" in corner else sh_ - bar - MARGIN - h
    return tuple(round(v * scale) for v in (x, y, x + w, y + h))
def near(a, b, by=4): return bool(a) and all(abs(p - q) <= by for p, q in zip(a, b))
def there(name, corner, size, screen, scale=1, png=None):
    move(W // 2, 20); time.sleep(.3); got, want = seen(png or shot(f"{OUT}/p11.png")), expected(corner, size, screen, scale); ok(name, near(got, want) or (got, want), True)
def choose(*buttons):
    """Opens the window by starting PointSlate again, presses these, and closes it."""
    sh(RUN); time.sleep(1.2)
    for b in buttons: act(b)
    key("alt", "c"); time.sleep(.8)
def again():
    sh("pkill -x pointslate; sleep .5"); panel()
def one_screen():
    unplug(TWO); kscreen(f"output.{ONE}.scale.1", f"output.{ONE}.rotation.none")
def card(name): return sh(f"basename $(dirname $(readlink -f /sys/class/drm/card*-{name}))")
def set_plug(name, state): sh(f"echo {state} | sudo tee /sys/class/drm/{card(name)}-{name}/status; sudo udevadm trigger -c change /sys/class/drm/{card(name)}"); time.sleep(4)
def unplug(name):
    if name in sh("ls /sys/class/drm"): set_plug(name, "off")
def plug_in(name): sh("sudo modprobe vkms"); time.sleep(2); set_plug(name, "on")
def label(corner): return corner.replace("-", " ").capitalize()

def corners():
    """T10's first half: every corner and size at every scale, set in the window, and all controls used there."""
    one_screen(); fresh()
    for scale, screen, largest in ((1, (1280, 800), "large"), (1.5, (853, 533), "large"), (2, (640, 400), "standard")):
        kscreen(f"output.{ONE}.scale.{scale}")
        for corner in CORNERS:
            for size in SIZES:
                choose(label(corner), size.capitalize()); fits = min(size, largest, key=list(SIZES).index)
                there(f"{scale:.0%} {corner} {size}" + (f": {fits}, because it has to fit" if fits != size else ""), corner, fits, screen, scale)
                if (saved()["corner"], saved()["size"]) != (corner, size): ok(f"{scale:.0%} {corner} {size}: saved as chosen", saved(), (corner, size))
            # With the last size: the grip, the handle and Edit, by mouse.
            l, t, r, b = seen(f"{OUT}/p11.png"); big = fits == "large"; row = t + (12 + (28 if big else 24)) * scale; time.sleep(.2)
            click(l + 40 * scale, row); time.sleep(.6); move(W // 2, 20); time.sleep(.3); h = seen(shot(f"{OUT}/p11.png")); inside = h[0] >= 0 and h[2] <= W and h[3] <= H - TASKBAR * scale + 2
            ok(f"{scale:.0%} {corner}: the grip leaves a handle in the same corner", (saved()["shown"], inside, near((h[0] if "left" in corner else h[2], h[1] if "top" in corner else h[3]), (l if "left" in corner else r, t if "top" in corner else b))), ("handle", True, True))
            click((h[0] + h[2]) // 2, (h[1] + h[3]) // 2); time.sleep(.6); there(f"{scale:.0%} {corner}: the handle brings it back", corner, fits, screen, scale)
            click(r - 40 * scale, row); time.sleep(1.2); ok(f"{scale:.0%} {corner}: Edit opens the window", "Reset placement" in names(), True); key("alt", "c"); time.sleep(.6)
    kscreen(f"output.{ONE}.scale.1"); choose("Reset placement"); there("back at 100%, reset: the normal place", "bottom-right", "standard", (1280, 800))

def sizes():
    """No state and no text changes the panel's size."""
    one_screen(); layouts("us,ru"); fresh(); request("allow"); click(400, 200)
    for size in SIZES:
        layout(0); choose("Top left", size.capitalize()); there(f"{size}: paused", "top-left", size, (1280, 800)); shot(f"{OUT}/p11-{size}-paused.png")
        act("Paused. Arm the panel"); there(f"{size}: ready", "top-left", size, (1280, 800)); layout(1); there(f"{size}: tiles blocked by the layout", "top-left", size, (1280, 800)); shot(f"{OUT}/p11-{size}-blocked.png")
        w, h = SIZES[size]; click(16 + w // 2, 16 + h - 100); time.sleep(.4); there(f"{size}: with the reason", "top-left", size, (1280, 800)); shot(f"{OUT}/p11-{size}-reason.png")
        ok(f"{size}: screen readers get the full words", [n for n in names() if n.startswith(("Address,", "Play / pause,"))], ["Address, Not on this layout", "Play / pause, Not available yet"])
    layouts("us")

def window():
    """The window can be used, wherever the panel is, and by keyboard."""
    one_screen(); fresh()
    for scale in (1, 2):
        kscreen(f"output.{ONE}.scale.{scale}")
        for corner in CORNERS:
            choose(label(corner), "Large"); sh(RUN); time.sleep(1.2); png = shot(f"{OUT}/p11-window-{scale}-{corner}.png"); im = Image.open(png).convert("RGB")
            # The middle of the screen, where the window is.
            middle = [im.getpixel((x, y)) for x in range(W // 2 - 190 * scale, W // 2 + 190 * scale, 8) for y in range(H // 2 - 100 * scale, H // 2 + 60 * scale, 8)]
            ok(f"{scale:.0%}, large, {corner}: the panel covers none of the window", middle.count(SLATE), 0); key("alt", "c"); time.sleep(.5)
    kscreen(f"output.{ONE}.scale.1"); choose("Reset placement"); time.sleep(.2)
    for corner in CORNERS:
        choose(label(corner)); sh(RUN); time.sleep(1.2); png = shot(f"{OUT}/p11-window-standard-{corner}.png"); im = Image.open(png).convert("RGB"); want = expected(corner, "standard", (1280, 800))
        middle = [im.getpixel((x, y)) for x in range(W // 2 - 190, W // 2 + 190, 8) for y in range(H // 2 - 100, H // 2 + 60, 8)]
        # The window's edge is under the panel there, which shows which of the two is in front.
        edge = im.getpixel((430 if "left" in corner else 849, 300 if "top" in corner else 450))
        ok(f"100%, standard, {corner}: there is room, so the panel stays in front, and covers nothing in the window", (near(seen(png), want), edge, middle.count(SLATE)), (True, SLATE, 0)); key("alt", "c"); time.sleep(.5)
    sh(RUN); time.sleep(1.2); key("alt", "r"); key("spc"); time.sleep(.4)
    for _ in range(12):
        key("tab"); key("spc"); time.sleep(.3)
        if saved()["corner"] == "top-right" or "Reset placement" not in names(): break
    ok("Tab and Space reach another corner", saved()["corner"], "top-right"); key("alt", "c"); time.sleep(.6)

def restart():
    one_screen(); fresh(); choose("Top right", "Compact"); again(); there("a new start: same corner and size", "top-right", "compact", (1280, 800))
    act("Collapse or restore the panel"); again(); h = seen(shot(f"{OUT}/p11.png")); ok("collapsed, and started again: still the handle, in its corner", (saved()["shown"], h[2] - h[0] < 90, near((h[2], h[1]), (1264, 16))), ("handle", True, True))
    sh(RUN); time.sleep(.8); there("a second start shows the panel", "top-right", "compact", (1280, 800)); again(); there("and it stays shown", "top-right", "compact", (1280, 800))
    choose("Large"); sh("pkill -9 -x pointslate"); panel(); there("after a crash: as before it", "top-right", "large", (1280, 800))
    kscreen(f"output.{ONE}.scale.2"); again(); there("started at 200%: steps down", "top-right", "standard", (640, 400), 2); kscreen(f"output.{ONE}.scale.1"); there("back at 100%: large again", "top-right", "large", (1280, 800))
    # With a screen chosen by name, the panel knows from the start where it is.
    sh("pkill -x pointslate; sleep .4"); d = json.dumps({"version": 1, "corner": "bottom-left", "size": "large", "shown": "panel", "screen": ONE}); sh(f"echo '{d}' > {STATE}/placement.json"); kscreen(f"output.{ONE}.scale.2"); panel()
    there("started at 200% on a screen chosen by name: steps down too", "bottom-left", "standard", (640, 400), 2); kscreen(f"output.{ONE}.scale.1"); there("and is large again at 100%", "bottom-left", "large", (1280, 800))
    sh(RUN); time.sleep(1.2); act("Collapse or restore the panel"); ok("collapsed while the window is open", saved()["shown"], "handle"); act("Reset placement"); key("alt", "c"); time.sleep(.6)
    there("Reset placement: the normal place, and the whole panel again", "bottom-right", "standard", (1280, 800)); ok("saved so", saved(), {"version": 1, "corner": "bottom-right", "size": "standard", "shown": "panel", "screen": ""})
    again(); there("and after a new start too", "bottom-right", "standard", (1280, 800))

def rotate():
    one_screen(); fresh(); choose("Bottom right", "Large")
    for turn, screen, scale, size in (("left", (800, 1280), 1, "large"), ("inverted", (1280, 800), 1, "large"), ("right", (800, 1280), 1, "large"), ("right", (400, 640), 2, "compact"), ("none", (1280, 800), 1, "large")):
        kscreen(f"output.{ONE}.rotation.{turn}", f"output.{ONE}.scale.{scale}"); there(f"turned {turn} at {scale:.0%}: {size}", "bottom-right", size, screen, scale, full())
        ok("and it says so", spot(), ("bottom-right", size, ONE, screen))

def armed():
    """A change of the screen ends arming and a tap in progress, because another tile may be under the pointer."""
    one_screen(); fresh(); s = where(); request("allow"); click(400, 200); keys = lambda: sh("grep -a '^down' ps/receiver.log").splitlines()
    act("Paused. Arm the panel"); click(*s["tile"]); time.sleep(.4); ok("before: a tap works", keys(), ["down Control_L", "down l"]); sent = 2
    for name, change, back in (("scale", "scale.1.5", "scale.1"), ("rotation", "rotation.left", "rotation.none")):
        move(*s["tile"]); time.sleep(.2); button(True); time.sleep(.2); kscreen(f"output.{ONE}.{change}"); button(False); time.sleep(.5)
        ok(f"{name} changed between press and release: nothing sent, paused, and it says why", (len(keys()), "Paused. Arm the panel" in names(), "Paused, because the screen changed." in names()), (2, True, True))
        kscreen(f"output.{ONE}.{back}"); act("Paused. Arm the panel"); ok("it can be armed again", "Ready. Pause the panel" in names(), True)
    for name, change in (("another screen is plugged in", plug_in), ("it is unplugged", unplug)):
        change(TWO); ok(f"{name}: paused, and it says why", ("Paused. Arm the panel" in names(), "Paused, because the screen changed." in names()), (True, True)); full(); os.replace(f"{OUT}/p11-full.png", f"{OUT}/p11-armed-{change.__name__}.png")
        act("Paused. Arm the panel"); ok("it can be armed again", "Ready. Pause the panel" in names(), True)
    # With one screen again, because QEMU's pointer isn't where the desktop shows it while there are two.
    click(400, 200); click(*where()["tile"]); time.sleep(.4); ok("and a tap works", len(keys()), sent + 2)

def unplug_():
    """T10's second half."""
    one_screen(); fresh(); request("allow"); click(400, 200); sh(RUN); time.sleep(1); ok("one screen: no choice of screens", ("Reset placement" in names(), any(n.startswith(("Automatic", TWO)) for n in names())), (True, False)); key("alt", "c"); time.sleep(.5); plug_in(TWO)
    sh("pkill -x pointslate; sleep .4"); d = json.dumps({"version": 1, "corner": "top-right", "size": "large", "shown": "panel", "screen": TWO}); sh(f"mkdir -p {STATE}; echo '{d}' > {STATE}/placement.json"); panel()
    def on(name, screen, left):
        area = spot()[3]; png = full(); w = Image.open(png).width; right = min(w, left + area[0]); got = seen(png, left, right); want = tuple(v + (left if n % 2 == 0 else 0) for n, v in enumerate(expected("top-right", "large", area)))
        ok(name, (spot()[2], near(got, want) or (got, want)), (screen, True))
    size = lambda: {m[0]: (int(m[1]), int(m[2])) for m in re.findall(r"Output: \d+ (\S+).*?Geometry: (\d+),\d+ (\d+)x", sh("kscreen-doctor -o | sed 's/\\x1b\\[[0-9;]*m//g'"), re.S)}
    left = lambda name: size()[name][0]
    on("the saved screen is there: the panel is on it", TWO, left(TWO)); shot(f"{OUT}/p11-two.png")
    unplug(TWO); ok("unplugged: still running", sh("pgrep -x -c pointslate"), "1"); on("and on the other screen", ONE, 0); sh(RUN); time.sleep(1.2); ok("the window says why", any("isn't connected. The panel goes back" in n for n in names()), True); shot(f"{OUT}/p11-missing.png"); key("alt", "c"); time.sleep(.5)
    plug_in(TWO); on("plugged in again: the panel goes back", TWO, left(TWO))
    unplug(TWO); again(); on("started without it: on the other screen", ONE, 0); plug_in(TWO); on("and plugged in later: the panel goes there", TWO, left(TWO))
    unplug(TWO); choose("Reset placement"); ok("reset while it is unplugged: the screen is forgotten", (saved()["screen"], spot()[:3]), ("", ("bottom-right", "standard", ONE))); plug_in(TWO); ok("so it stays when that one returns", spot()[2], ONE)
    # The list of screens, by keyboard. Each try moves one entry down.
    sh(RUN); time.sleep(1.2)
    key("alt", "s"); time.sleep(1); entries = [n for n in names() if n.startswith(("Automatic", "Virtual"))][1:]; ok("Alt+S opens the list of screens", entries[0], "Automatic")
    for _ in range(entries.index(TWO)): key("down"); time.sleep(.2)
    key("ret"); time.sleep(1.5)
    ok("chosen in the window's list: the panel moves there", (saved()["screen"], spot()[2]), (TWO, TWO)); full(); os.replace(f"{OUT}/p11-full.png", f"{OUT}/p11-list.png"); key("alt", "c"); time.sleep(.6)
    unplug(TWO); unplug(ONE); time.sleep(2); ok("no screen at all: still running", sh("pgrep -x -c pointslate"), "1"); set_plug(ONE, "on"); time.sleep(2); ok("a screen returns: the panel is on it", spot()[2], ONE); move(300, 300); time.sleep(1); ok("and can be seen", bool(seen(full())), True)
def smaller():
    """T10 in its own words: the chosen screen is unplugged, and PointSlate starts with only a smaller one."""
    one_screen(); fresh(); sh("pkill -x pointslate; sleep .4"); d = json.dumps({"version": 1, "corner": "top-right", "size": "large", "shown": "panel", "screen": TWO})
    sh(f"mkdir -p {STATE}; echo '{d}' > {STATE}/placement.json"); kscreen(f"output.{ONE}.scale.2"); panel()
    there("large on a screen that is gone, started on 640 x 400: standard, on the screen that is left", "top-right", "standard", (640, 400), 2); ok("and it says so", spot(), ("top-right", "standard", ONE, (640, 400)))
    sh(RUN); time.sleep(1.2); shot(f"{OUT}/p11-smaller.png"); ok("the window opens in front of the panel, and says why", any("isn't connected. The panel goes back" in n for n in names()), True)
    act("Reset placement"); key("alt", "c"); time.sleep(.6); there("Reset placement: the normal place", "bottom-right", "standard", (640, 400), 2); ok("and the screen is forgotten", (saved()["screen"], saved()["size"]), ("", "standard"))
    kscreen(f"output.{ONE}.scale.1"); there("back at 100%", "bottom-right", "standard", (1280, 800))

def files():
    one_screen(); fresh()
    for name, content in (("empty", ""), ("cut off", '{"version":1,"corner":"top-'), ("from a newer version", '{"version":2,"corner":"top-left","size":"large","shown":"handle","screen":""}'), ("a megabyte", None)):
        sh(f"pkill -x pointslate; mkdir -p {STATE}; " + (f"head -c 1000000 /dev/zero > {STATE}/placement.json" if content is None else f"printf '%s' '{content}' > {STATE}/placement.json")); panel()
        there(f"placement file {name}: the normal place", "bottom-right", "standard", (1280, 800))
    choose("Top left"); again(); there("and it can be saved again", "top-left", "standard", (1280, 800))
    sh(f"chmod 500 {STATE}"); sh(RUN); time.sleep(1.2); act("Top right"); ok("the folder can't be written: the window says so", any(n.startswith("This couldn't be saved") for n in names()), True); shot(f"{OUT}/p11-unsaved.png"); key("alt", "c"); time.sleep(.6)
    there("but it counts for now", "top-right", "standard", (1280, 800)); sh(f"chmod 700 {STATE}"); choose("Bottom left"); ok("and once it can be written, it is saved", saved()["corner"], "bottom-left")

parts = {"corners": corners, "sizes": sizes, "window": window, "restart": restart, "rotate": rotate, "armed": armed, "unplug": unplug_, "files": files, "smaller": smaller}
if __name__ == "__main__":
    try: run(parts, sys.argv[1:])
    finally: one_screen()
