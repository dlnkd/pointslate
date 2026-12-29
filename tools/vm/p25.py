"""The checks of the panel that only has buttons, is dragged and resized, its tray icon, and the one window that edits every panel.
Usage: p25.py [tray|drag|corners|resize|record|send|colors|steady|steady12|right|wide|handle|pictures|through|player|hand|narrow|noicon|ink|icons|over|blank|says|edit|many|columns|lock]...
"""
import json, re, sys
from drive import *

def saved(): return json.loads(sh(f"cat {STATE}/placement.json"))
def keys(): return len(sh("grep -a '^down' ps/receiver.log").splitlines())
def focus(): return recv()["losses"]
def icon():
    """Where PointSlate's icon is in the tray: a spot of mint in the right half of the taskbar."""
    move(400, 200); time.sleep(.6)  # The tray shows the icon under the pointer in other colors.
    im = Image.open(shot(f"{OUT}/p25-bar.png")).convert("RGB").crop((W // 2, H - 48, W, H)); px = im.load()
    at = [(x, y) for y in range(im.height) for x in range(im.width) if px[x, y] == (0x9c, 0xea, 0xcd)]
    return at and ((min(x for x, _ in at) + max(x for x, _ in at)) // 2 + W // 2, (min(y for _, y in at) + max(y for _, y in at)) // 2 + H - 48)
def gone(): return seen(shot(f"{OUT}/p25-gone.png")) or None
def begin(allow=True):
    fresh(); s = where()
    if allow: request("allow"); click(400, 200); time.sleep(.3)
    return s
def size(b): return b[2] - b[0], b[3] - b[1]
def drag(a, b, steps=30, wait=.012):
    move(a[0] + 2, a[1]); time.sleep(.1); move(*a); time.sleep(.1); button(True); time.sleep(.05)
    for n in range(1, steps + 1): move(a[0] + (b[0] - a[0]) * n / steps, a[1] + (b[1] - a[1]) * n / steps); time.sleep(wait)
    time.sleep(.1); button(False); time.sleep(.4)

def tray():
    s = begin(); at = icon(); ok("the icon is in the tray, in sight", bool(at), True)
    if not at: return
    n = keys(); click(*s["tile"]); time.sleep(.4); ok("with access a tap works at once", keys(), n + 2)
    click(*at); time.sleep(.8); ok("a click hides the panel, and PointSlate goes on", (gone(), sh("pgrep -xc pointslate")), (None, "1"))
    click(*s["tile"]); time.sleep(.4); ok("a press where it was sends nothing", keys(), n + 2); click(400, 200)
    click(*at); time.sleep(.8); ok("another one brings it back where it was", box(), s["box"]); click(*s["tile"]); time.sleep(.4); ok("and it works", keys(), n + 4)
    click(*at, which="right"); time.sleep(1); text("e"); time.sleep(2)
    png = shot(f"{OUT}/p25-edit.png"); ok("the menu opens the editing window", "Save slate" in names(), True)
    key("alt", "c"); time.sleep(.8); ok("which has the keyboard: Alt+C closes it", "Save slate" in names(), False)
    def pick(downs): click(*at, which="right"); time.sleep(1); shot(f"{OUT}/p25-menu.png"); [key("down") for _ in range(downs)]; key("ret"); time.sleep(1)
    pick(3); ok("the menu has the panels: Listening is on the screen now, without a window", ("New tab, Ctrl+T" in names(), "Save slate" in names(), json.loads(sh(f"cat {CONFIG}/panels.json"))["active"]), (False, False, 1))
    click(*at); time.sleep(.8); pick(2); ok("choosing one while the panel is hidden shows it", (box(), "New tab, Ctrl+T" in names()), (s["box"], True))
    sh("systemctl --user restart plasma-plasmashell"); time.sleep(9); at = icon(); ok("after Plasma's own panel started again the icon is back", bool(at), True)
    click(*at); time.sleep(.8); ok("and works", gone(), None); sh(RUN); time.sleep(1); ok("starting PointSlate again shows the panel", box(), s["box"])
    click(*icon(), which="right"); time.sleep(1); key("up"); key("ret"); time.sleep(1.2); ok("the menu's last entry quits", sh("pgrep -xc pointslate"), "0")

def dragged():
    s = begin(); ok("only the buttons: as large as they need, at the bottom right", s["box"], (830, 506, 1264, 728)); n, f = keys(), focus()
    ok("and nothing else on it", {name for role, _, name in tree() if role == "label" and name}, {"New tab", "Next tab", "Reopen tab", "Find", "Address", "Play / pause", "Ctrl+T", "Ctrl+Tab", "Ctrl+Shift+T", "Ctrl+F", "Ctrl+L", "No player"})
    for name, part, to in (("the space around the buttons", "edge", (-400, -300)), ("the gap between two buttons", "gap", (150, 90))):
        w = where(); l, t, r, b = w["box"]; a = w[part]; drag(a, (a[0] + to[0], a[1] + to[1])); got = box(); ok(f"dragged by {name}", near(got, (l + to[0], t + to[1], r + to[0], b + to[1]), 1) or got, True)
    ok("nothing sent, and the app kept the keyboard", (keys() - n, focus() - f), (0, 0))
    w = where(); click(*w["tile"]); time.sleep(.4); ok("a tap works there", keys() - n, 2)
    drag(w["tile"], (w["tile"][0] + 200, w["tile"][1] - 100)); ok("a button doesn't drag it, and a press that leaves it sends nothing", (box(), keys() - n), (w["box"], 2))
    drag(w["edge"], (w["edge"][0] - 900, w["edge"][1] - 700)); got = box(); ok("dragged off the top left: whole, in the corner", got[:2], (0, 0))
    ok("saved", (saved()["x"], saved()["y"]), (0, 0)); w = where(); drag(w["gap"], (w["gap"][0] + 333, w["gap"][1] + 222)); want = box()
    sh("pkill -x pointslate; sleep .4"); panel(); ok("it is there after a new start", box(), want)
    w = where(); drag(w["gap"], (W - 5, H - 5)); time.sleep(.3); ok("it can go over the taskbar", (saved()["x"], saved()["y"]), (W - 434, H - 222))
    menu(); key("alt", "o"); time.sleep(.5); key("alt", "c"); time.sleep(.6); ok("Reset size and position", box(), s["box"])

def corners():
    """Outside of its round corners the slate shows what is behind it, and no shadow of its window, whatever GTK's theme is."""
    for theme in ("", "env GTK_THEME=Adwaita ", "env GTK_THEME=Breeze "):
        if theme and "flatpak" in RUN: continue
        sh("pkill -x pointslate; sleep .4") if theme else fresh()
        if theme: move(400, 200); start(theme + RUN, "$HOME/ps/panel.log"); time.sleep(2.5)
        l, t, r, b = box(); im = Image.open(f"{OUT}/box.png").convert("RGB"); im.crop((l - 4, t - 4, r + 4, b + 4)).save(f"{OUT}/p25-corners.png")
        ok(f"the four corners, with {theme.strip() or 'the theme in use'}", [im.getpixel(at) for at in ((l, t), (r - 1, t), (l, b - 1), (r - 1, b - 1))], [im.getpixel(at) for at in ((l - 2, t - 2), (r + 1, t - 2), (l - 2, b + 1), (r + 1, b + 1))])

def resize():
    s = begin(); w = where(); drag(w["gap"], (w["gap"][0] - 430, w["gap"][1] - 260)); n, f = keys(), focus(); w = where(); l, t, r, b = w["box"]; ok("moved to the middle", (l, t), (400, 246))
    for name, at in (("right", (r - 3, t + 110)), ("left", (l + 3, t + 110)), ("top", (l + 200, t + 3)), ("bottom", (l + 200, b - 3))):
        drag(at, (at[0] + 60, at[1] + 40)); got = box(); ok(f"the {name} edge moves it", near(got, (l + 60, t + 40, r + 60, b + 40), 1) or got, True); drag((at[0] + 60, at[1] + 40), at)
    drag((r - 4, b - 4), (r + 213, b + 107)); got = box(); shot(f"{OUT}/p25-large.png"); ok("the bottom right corner: larger, and the top left stays", near(got, (l, t, l + 651, t + 333), 3) or got, True)
    ok("saved", 1490 <= saved()["scale"] <= 1510, True); w = where(); click(*w["tile"]); time.sleep(.4); ok("Address is where it looks, and works", (keys() - n, log("^tap")[-1].split(": ")[1]), (2, "Sent Ctrl+L."))
    l, t, r, b = got; drag((l + 4, b - 4), (l + 164, b - 86)); got = box(); ok("the bottom left corner: smaller, and the top right stays", near((got[2], got[1], size(got)[0]), (r, t, 491), 4) or got, True)
    l, t, r, b = got; drag((l + 4, t + 4), (l - 150, t - 80)); got = box(); ok("the top left corner: larger, and the bottom right stays", near(got[2:], (r, b), 3) and size(got)[0] > 600 or got, True)
    l, t, r, b = got; drag((r - 4, b - 4), (l + 20, t + 20)); got = box(); shot(f"{OUT}/p25-small.png"); ok("not smaller than its words can be read", (near(size(got), (304, 156), 2) or size(got), saved()["scale"]), (True, 700)); ok("the top left stays", near(got[:2], (l, t), 2), True)
    drag((got[2] - 3, got[3] - 3), (W - 2, H - 2), steps=60); got = box(); ok("not off the screen", got[2] <= W and got[3] <= H and size(got)[0] > 500 or got, True)
    ok("nothing sent, and the app kept the keyboard", (keys() - n, focus() - f), (2, 0)); drag((got[2] - 3, got[3] - 3), (got[2] - 104, got[3] - 55)); want = box()
    left = [log("^panel: dropped")[-1].split()[n] for n in (3, 4)]; sh("pkill -x pointslate; sleep .4"); panel(); time.sleep(.5); again = log("^panel: at")[-1].split()
    ok("a size between two whole percents", "." in left[1] or left, True); ok("after a new start it has exactly the place and size that it was left at", (box(), [again[2], again[4]]), (want, left)); print("     ", *left)

def anon(): return round(int(sh("awk '/^RssAnon/{print $2}' /proc/$(pgrep -x pointslate)/status")) / 1024)
def smooth():
    """A corner that is pulled leaves no memory behind, whatever sizes the slate had. This is for the Flatpak, or for GSK_RENDERER=cairo: a graphics card that the processor imitates kept about 10 MiB for each new size."""
    begin(allow=False); w = where(); l, t, r, b = w["box"]; drag(w["gap"], (w["gap"][0] - l + 20, w["gap"][1] - t + 20)); mem = []
    for wide in (694, 347, 911, 520, 1085, 390, 1200, 650, 955, 330, 800, 1130):
        l, t, r, b = box(); high = wide * 222 // 434; drag((r - 4, b - 4), (l + wide - 4, t + high - 4), steps=60); mem.append(anon())
    ok("the last size is the one that it was pulled to", near(size(box()), (1130, 578), 4) or box(), True); print("     ", mem, "MiB after each new size"); ok("the memory levels off", mem[-1] - mem[3] <= 8 or mem, True)

def windows():
    """A window that was closed leaves the memory: the editing window kept about 5 MiB each time."""
    begin(allow=False); at = icon(); pick = lambda ups: (click(*at, which="right"), time.sleep(.7), [key("up") for _ in range(ups)], key("ret"), time.sleep(1.5))
    for name, ups in (("editing window", 3), ("About window", 2)):
        mem = []
        for n in range(6): pick(ups); key("esc"); time.sleep(.8); mem.append(anon())
        ok(f"the {name}, opened and closed six times", mem[-1] - mem[0] <= 4 or mem, True); print("     ", mem, "MiB after each time")

def photos():
    """Photos as large as a camera's, chosen and saved: what it took to read them doesn't stay. This is for the Flatpak, which sets how memory is given back."""
    ramp = Image.linear_gradient("L").resize((4000, 6000)); Image.merge("RGB", (ramp, ramp.rotate(180), ramp)).save(f"{OUT}/photo1.jpg"); Image.merge("RGB", (ramp, ramp, ramp.rotate(180))).save(f"{OUT}/photo2.jpg")
    for name in ("photo1.jpg", "photo2.jpg"): subprocess.run(["scp", "-q", "-i", os.environ["PS_VM_KEY"], f"{OUT}/{name}", os.environ["PS_VM_SSH"] + ":ps/"], check=True)
    begin(allow=False); mem = []
    for one, other in (("photo1.jpg", "photo2.jpg"), ("photo2.jpg", "photo1.jpg")):
        at = icon(); click(*at, which="right"); time.sleep(.7); [key("up") for _ in range(3)]; key("ret"); time.sleep(1.5); act(first()); image("slate", one); time.sleep(1); image("button", other); time.sleep(1); store(); close(); time.sleep(.5); mem.append(anon())
    ok("four photos were chosen", sum("one was chosen" in line for line in log("^images")), 4); ok("only the two that are shown stay in the memory", mem[-1] <= 42 or mem, True); print("     ", mem, "MiB after each time")

TICKED = """import gi; gi.require_version('Atspi', '2.0'); from gi.repository import Atspi; Atspi.set_timeout(800, 800)
def walk(o):
    yield o
    for n in range(o.get_child_count()): yield from walk(o.get_child_at_index(n))
desk = Atspi.get_desktop(0)
for n in range(desk.get_child_count()):
    if desk.get_child_at_index(n).get_name() == 'pointslate':
        for o in walk(desk.get_child_at_index(n)):
            if o.get_role_name() == 'check box' and o.get_name() == "Don't ask again at the next start": print(o.get_state_set().contains(Atspi.StateType.CHECKED))"""
KEPT = f"{STATE}/permission"
def box_(): return sh(f"echo {base64.b64encode(TICKED.encode()).decode()} | base64 -d | timeout 20 python3 -")
def file(): return sh(f"stat -c %a {KEPT} 2>/dev/null; true")
def again(): sh("pkill -x pointslate; sleep .5"); panel(); time.sleep(1.8); return portal("request"), portal("session"), "Set up shortcuts" in names()
def press(s): click(400, 200); n = keys(); click(*s["tile"]); time.sleep(.6); return keys() - n
def ask(s): click(*s["tile"]); time.sleep(1.2)
def enable(): act("Enable shortcuts"); time.sleep(2.3); return portal("request")
def remember():
    """The permission that the user lets PointSlate keep: the next start has it without a question, until it is forgotten or the desktop doesn't know it."""
    fresh(); sh(f"rm -f {KEPT}"); s = where(); ask(s); ok("the box is there, and off", box_(), "False"); ok("without it the desktop asks", enable(), 1); key("alt", "a"); time.sleep(1.6)
    ok("and nothing is kept", (press(s), file()), (2, "")); ok("so the next start has no permission, and asks nothing by itself", again(), (0, 0, False))
    ask(s); key("shift", "tab"); key("spc"); time.sleep(.4); ok("the keyboard can tick it", box_(), "True"); shot(f"{OUT}/p25-remember.png"); ok("ticked, the desktop still asks", enable(), 1); shot(f"{OUT}/p25-remember-plasma.png"); key("alt", "a"); time.sleep(1.6)
    ok("it works, and what is kept is for this user only", (press(s), file()), (2, "600"));
    for n in (1, 2): ok(f"start {n}: no question and no window, and the first press sends", (again(), press(s)), ((0, 1, False), 2))
    word = sh(f"head -1 {KEPT}"); ok("the desktop's word for it isn't in the log", (len(word) > 8, log(word)), (True, []))
    end_access(); time.sleep(.5); ok("End in Plasma's tray ends it", (portal("session"), press(s), "Set up shortcuts" in names(), box_()), (0, 0, True, "True")); key("esc"); time.sleep(.6)
    ok("the next start has it again", again(), (0, 1, False)); quiet()
def forget():
    """The same, from the other end: how such a permission goes."""
    fresh(); sh(f"rm -f {KEPT}"); s = where(); ask(s); key("alt", "d"); enable(); key("alt", "a"); time.sleep(1.6); ok("there is one", file(), "600")
    menu(); shot(f"{OUT}/p25-forget.png"); act("Forget permission"); ok("forgotten", (file(), "PointSlate asks for the keyboard at its next start." in names(), "Forget permission" in names()), ("", True, False)); shot(f"{OUT}/p25-forgotten.png"); close()
    ok("it lasts until the end", press(s), 2); ok("and the next start has none", again(), (0, 0, False)); menu(); ok("nothing to forget: the button isn't there", "Forget permission" in names(), False); close()
    sh(f"printf '00000000-0000-4000-8000-000000000000\\nreports\\n' > {KEPT}"); ok("one that the desktop doesn't know: it asks at the start", again(), (1, 1, False)); key("alt", "d"); time.sleep(1.5)
    ok("No there: it is forgotten, and no window opens", (file(), "Set up shortcuts" in names(), sh("pgrep -c -x pointslate")), ("", False, "1")); ask(s); ok("a press asks as ever, with the box off", box_(), "False")
    key("alt", "d"); enable(); key("alt", "a"); time.sleep(1.6); end_access(); ask(s); key("alt", "d"); time.sleep(.3); ok("the box taken off: the desktop asks again", (box_(), enable()), ("False", 1)); key("alt", "a"); time.sleep(1.6); ok("and nothing is kept any more", (press(s), file()), (2, ""))
    quiet()
def about():
    s = begin(); at = icon(); n = keys(); pick = lambda: (click(*at, which="right"), time.sleep(1), key("up"), key("up"), key("ret"), time.sleep(1.2))
    pick(); shot(f"{OUT}/p25-about.png"); got = names(); version = sh(RUN + " --version").removeprefix("pointslate ")
    ok("About is in the menu, and says the version", (f"Version {version}" in got, [name for name in ("Project page", "Source code", "Report a problem", "What it is built from") if name not in got]), (True, []))
    click(*s["tile"]); time.sleep(.4); ok("the slate sends nothing while it is open", keys(), n); pick(); ok("chosen again: still one window", names().count("Source code"), got.count("Source code"))
    key("esc"); time.sleep(.8); ok("Escape closes it", "Source code" in names(), False); click(400, 200); click(*s["tile"]); time.sleep(.4); ok("and the slate works again", keys(), n + 2)
    pick(); key("ret"); time.sleep(.8); ok("Enter closes it too", "Source code" in names(), False)

def preset():
    """Chooses the last action of the list, with the keyboard."""
    key("alt", "a"); time.sleep(.3); key("spc"); time.sleep(.5); key("end"); key("ret"); time.sleep(.6)
def first(): return next(n for n in names() if n.startswith("Button 1,"))
def take(*codes): act("Record shortcut"); key(*codes); time.sleep(.5); return first()
def record():
    s = begin(); menu(); act(first())
    for codes, want in ((("alt", "s"), "Alt+S"), (("meta_l", "d"), "Meta+D"), (("alt", "f4"), "Alt+F4"), (("ctrl", "alt", "shift", "pgdn"), "Ctrl+Alt+Shift+Page Down"), (("tab",), "Tab"), (("ctrl", "shift", "1"), "Ctrl+Shift+1"), (("ctrl", "esc"), "Ctrl+Escape"), (("ret",), "Enter"), (("alt", "tab"), "Alt+Tab")):
        ok(f"recorded: {want}", take(*codes), f"Button 1, New tab, {want}")
    ok("none of them did anything else", ("Save slate" in names(), sh(f"ls {CONFIG}/panels.json 2>/dev/null; true")), (True, ""))
def send():
    s = begin(); menu(); act(first()); take("alt", "tab")
    act("Record shortcut"); shot(f"{OUT}/p25-record.png"); key("esc"); time.sleep(.5); ok("Escape leaves it, and the window stays", first(), "Button 1, New tab, Alt+Tab")
    ok("Shift alone isn't one", take("shift"), "Button 1, New tab, Alt+Tab"); key("alt", "shift", "f7"); time.sleep(.5); ok("it waits for the key", first(), "Button 1, New tab, Alt+Shift+F7")
    act("Undo"); ok("Undo takes it back", first(), "Button 1, New tab, Alt+Tab"); take("alt", "shift", "f7"); shot(f"{OUT}/p25-recorded.png"); key("alt", "s"); time.sleep(.8); key("alt", "c"); time.sleep(.8)
    ok("afterwards the window's own keys work: saved and closed", ("Save slate" in names(), "New tab, Alt+Shift+F7" in names()), (False, True))
    click(400, 200); n = keys(); l, t, *_ = where()["box"]; click(l + 81, t + 62); time.sleep(.5); ok("the panel sends it", (keys() - n, sh("grep -a '^down\\|^up' ps/receiver.log | tail -6").split("\n")[2:3], log("^tap")[-1].split(": ")[1]), (3, ["down F7"], "Sent Alt+Shift+F7."))
    menu(); act(first()); take("meta_l", "d"); key("alt", "s"); time.sleep(.8); key("alt", "c"); time.sleep(.8); click(400, 200); f = focus(); click(l + 81, t + 62); time.sleep(1.5); shot(f"{OUT}/p25-desktop.png"); ok("the desktop's own too: Meta+D shows the desktop", focus() - f, 1); click(l + 81, t + 62); time.sleep(1)

def colors():
    def file(name): return json.loads(sh(f"cat {CONFIG}/{name}.json"))
    def on(which): return next(n for n in names() if n.startswith(f"Button {which},"))
    def usable(name): return [on for role, on, n in tree() if n == name and role == "button"]
    def saved_ones(): return [n for n in names() if n.startswith("Saved color")]
    begin(allow=False); menu(); act(on(1)); ok("nothing to save yet", (usable("Save color"), saved_ones()), ([False], []))
    act("Custom…"); time.sleep(.6); act("Dark Red"); act("Select"); time.sleep(.6); own = next(n for n in names() if n.startswith("This button's own color")); color = own.split()[-1]
    act("Save color"); ok("saved", (saved_ones(), file("colors")["colors"]), ([f"Saved color 1, {color}"], [color]))
    act(on(2)); act(f"Saved color 1, {color}"); act(on(3)); act("Custom…"); time.sleep(.6); act("White"); act("Select"); time.sleep(.6); act("Undo"); ok("Undo takes a color back", any(n.startswith("This button's own") for n in names()), False)
    act("Custom…"); time.sleep(.6); act("White"); act("Cancel"); time.sleep(.5); act(on(2)); shot(f"{OUT}/p25-colors.png"); key("alt", "s"); time.sleep(.8)
    panel = file("panels")["panels"][0]; ok("the panel has them", (panel["version"], [b["color"] for b in panel["buttons"]][:3]), (4, [color, color, "lilac"]))
    act(on(2)); act("Forget color"); ok("forgotten: the button keeps it", (saved_ones(), any(color in n for n in names()), file("colors")["colors"]), ([], True, [])); act("Save color"); key("alt", "c"); time.sleep(.8)
    sh("pkill -x pointslate; sleep .4"); globals()["panel"](); l, t, *_ = box(); got = Image.open(shot(f"{OUT}/p25-own.png")).convert("RGB").getpixel((l + 24, t + 24)); ok("after a new start", "#%02x%02x%02x" % got, color)
    menu(); act(on(3)); ok("and it is still saved", saved_ones(), [f"Saved color 1, {color}"]); quiet()

SIZE = """import gi; gi.require_version('Atspi', '2.0'); from gi.repository import Atspi; Atspi.set_timeout(800, 800)
desk = Atspi.get_desktop(0)
for n in range(desk.get_child_count()):
    app = desk.get_child_at_index(n)
    if app.get_name() == 'pointslate':
        for w in range(app.get_child_count()):
            o = app.get_child_at_index(w)
            if o.get_name() == 'Edit slates': e = o.get_component_iface().get_extents(Atspi.CoordType.WINDOW); print(e.width, e.height)"""
def now():
    """The size of the editing window."""
    return sh(f"echo {base64.b64encode(SIZE.encode()).decode()} | base64 -d | timeout 20 python3 -").splitlines()[-1]
def steady():
    """The editing window keeps its size when a color is made, saved and forgotten."""
    def pick(name): act("Custom…"); time.sleep(.5); act(name); act("Select"); time.sleep(.5)
    begin(allow=False); menu(); act(first()); start = now(); sizes = {}
    ok("it has a size", len(start.split()) == 2 and int(start.split()[0]) > 600 or start, True)
    pick("Dark Red"); sizes["custom"] = now(); act("Save color"); sizes["saved"] = now(); shot(f"{OUT}/p25-steady1.png"); act("Forget color"); sizes["forgotten"] = now(); ok("the same size all the time", {name: size for name, size in sizes.items() if size != start}, {})

def steady12():
    """The same with as many saved colors as there can be."""
    begin(allow=False); menu(); act(first()); start = now(); sizes = {}; key("alt", "c"); time.sleep(.6)
    for count in (7, 12):
        colors = ",".join(f'"#{n * 20:02x}8040"' for n in range(count)); sh(f"mkdir -p {CONFIG}; echo '{{\"version\":1,\"colors\":[{colors}]}}' > {CONFIG}/colors.json"); menu(); act(first()); sizes[count] = now()
        if count == 12: act("Saved color 12, #dc8040"); sizes["used"] = now(); shot(f"{OUT}/p25-steady12.png"); act("Forget color"); sizes[11] = now(); shot(f"{OUT}/p25-steady11.png"); act("Undo")
        key("alt", "c"); time.sleep(.6)
    ok("the same size all the time", {name: size for name, size in sizes.items() if size != start}, {})

def right():
    s = begin(); n = keys(); click(*s["tile"], which="right"); time.sleep(1.5); shot(f"{OUT}/p25-right.png"); ok("a right click on a button edits it", ("Save slate" in names(), "Button 5" in names(), keys() - n, taps()), (True, True, 0, 0))
    move(*s["find"]); time.sleep(.2); click(*s["find"], which="right"); time.sleep(.6); ok("on another one: that is selected", "Button 4" in names(), True)
    click(*s["gap"], which="right"); time.sleep(.6); ok("between buttons: it stays", "Button 4" in names(), True)
    key("alt", "c"); time.sleep(.8); ok("the window has the keyboard: Alt+C closes it", "Save slate" in names(), False)
    click(*s["edge"], which="right"); time.sleep(1.5); ok("on the edge: no button is selected", ("Save slate" in names(), "No button" in names()), (True, True)); key("alt", "c"); time.sleep(.8)
    click(400, 200); click(*s["tile"]); time.sleep(.5); ok("then a tap works again", (keys() - n, box()), (2, s["box"]))
    move(*s["gap"]); time.sleep(.1); button(True); move(s["gap"][0] - 100, s["gap"][1] - 60); time.sleep(.2); button(True, "right"); time.sleep(.1); button(False, "right"); time.sleep(.5); button(False); time.sleep(.4); ok("not while it is dragged", ("Save slate" in names(), near(box()[:2], (s["box"][0] - 100, s["box"][1] - 60), 1)), (False, True))

def panels(): return json.loads(sh(f"cat {CONFIG}/panels.json"))["panels"][0]
def value(which, count):
    """Sets a number in the editing window. `which` says which control, from its accessible object `o`."""
    sh(f"echo {base64.b64encode(COLUMNS.replace('COUNT', str(count)).replace('WHICH', which).encode()).decode()} | base64 -d | timeout 20 python3 -"); time.sleep(.6)
def opacity(whose, percent): value(f"o.get_name() == 'Opacity of the {whose}'", percent)
def store(): key("alt", "s"); time.sleep(.8)
def close(): key("alt", "c"); time.sleep(.8)
QUIET = "panicked\\|CRITICAL\\|WARNING"
# Not about PointSlate. The second one: the scrollbars of KDE's Breeze theme for GTK 4 have margins that are 2 pixels larger than all the rest of
# them, so GTK complains in every program that uses the theme. A build from source does, and the Flatpak doesn't: it has GTK's own theme.
KNOWN = re.compile(r"set_a11y_properties|GtkGizmo 0x[0-9a-f]+ \(slider\) reported min (width|height) -2, ")
def quiet(): ok("nothing went to the log as an error", [line for line in log(QUIET) if not KNOWN.search(line)], [])

def wide():
    """Saving keeps the selected button, a button can be as wide as wanted, and its shortcut can be hidden."""
    s = begin(); menu(); act(first()); start = now(); value("o.get_name() == 'Width'", 3); shot(f"{OUT}/p25-wide.png"); store()
    ok("three columns wide: the others made room, and the button is still selected", ([(b["slot"], b["span"]) for b in panels()["buttons"]], panels()["grid"]["columns"], "Button 1" in names()), ([(0, 3), (3, 1), (4, 1), (5, 1), (6, 1), (7, 1)], 5, True))
    click(1100, 367); time.sleep(.4); shot(f"{OUT}/p25-nohint.png"); store(); ok("hidden, saved, and still selected", (panels()["buttons"][0].get("hint"), "Button 1" in names(), now()), ("hidden", True, start)); close()
    got = box(); shot(f"{OUT}/p25-widened.png"); ok("the slate has five columns", size(got), (706, 222)); n = keys(); click(got[0] + 300, got[1] + 62); time.sleep(.5); ok("its far end works", (keys() - n, log("^tap")[-1].split(": ")[1]), (2, "Sent Ctrl+T.")); quiet()

def handle():
    """A button that drags the slate."""
    s = begin(); menu(); act(first()); preset(); shot(f"{OUT}/p25-handle.png"); store(); close(); ok("saved", panels()["buttons"][0]["action"], {"type": "move"})
    n = keys(); l, t, r, b = box(); at = (l + 81, t + 62); shot(f"{OUT}/p25-handled.png"); drag(at, (at[0] - 300, at[1] - 200)); got = box(); ok("it drags the slate", near(got, (l - 300, t - 200, r - 300, b - 200), 1) or got, True)
    at = (got[0] + 20, got[1] + 20); drag(at, (at[0] + 60, at[1] + 40)); now_ = box(); ok("in the corner of the slate too", near(now_, (got[0] + 60, got[1] + 40, got[2] + 60, got[3] + 40), 1) or now_, True)
    click(now_[0] + 81, now_[1] + 62); time.sleep(.4); ok("a click on it sends nothing", (keys() - n, taps()), (0, 0)); click(now_[0] + 217, now_[1] + 62); time.sleep(.4); ok("the next button works", keys() - n, 2)
    click(now_[0] + 81, now_[1] + 62, which="right"); time.sleep(1.5); ok("a right click edits it", ("Save slate" in names(), "Button 1" in names()), (True, True)); quiet()

def draw():
    """Makes the files for the next two checks."""
    sh(r"""python3 -c "
import struct, zlib
def png(name, w, h, of):
    rows = b''.join(b'\0' + b''.join(bytes(of(x, y)) for x in range(w)) for y in range(h))
    part = lambda kind, data: struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data))
    open(name, 'wb').write(b'\x89PNG\r\n\x1a\n' + part(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + part(b'IDAT', zlib.compress(rows)) + part(b'IEND', b''))
png('ps/red.png', 400, 300, lambda x, y: (200, 40, 40)); png('ps/lines.png', 640, 360, lambda x, y: (30, 160, 90) if (x // 40 + y // 40) % 2 else (240, 220, 120))
" """); sh("echo no > ps/none.png")
def image(whose, name): act(f"Choose image for the {whose}"); time.sleep(2); shot(f"{OUT}/p25-choose.png"); text(sh("echo $HOME") + "/ps/" + name); key("ret"); time.sleep(1.2)
def pictures():
    """Images on a button and behind all of them."""
    draw()
    def at(b, x, y, png): return Image.open(shot(f"{OUT}/{png}.png")).convert("RGB").getpixel((b[0] + x, b[1] + y))
    got = begin(allow=False)["box"]; menu(); act(first()); start = now(); image("button", "red.png"); shot(f"{OUT}/p25-image.png"); image("slate", "lines.png"); store(); one = panels()
    ok("saved with both images, and the button is still selected", (one["version"], len(one["buttons"][0].get("image", "")), len(one.get("background", {}).get("image", "")), "Button 1" in names()), (5, 32, 32, True)); ok("the window kept its size", now(), start)
    image("button", "none.png"); ok("a file that is no image is refused", any("isn't an image" in n for n in names()), True)
    close(); ok("the images are there", (at(got, 24, 24, "p25-images"), at(got, 8, 100, "p25-images") in ((30, 160, 90), (240, 220, 120))), ((200, 40, 40), True))
    sh("pkill -x pointslate; sleep .4"); panel(); ok("and after a new start", at(got, 24, 24, "p25-again"), (200, 40, 40)); quiet()

def ink():
    """The color of the words, and an editing window that can be resized."""
    got = begin(allow=False)["box"]; menu(); act(first()); start = now()
    def choose(downs): click(1000, 367); time.sleep(.5); key("home"); [key("down") for _ in range(downs)]; key("ret"); time.sleep(.6)
    def words(): im = Image.open(shot(f"{OUT}/p25-ink.png")).convert("RGB").crop((got[0] + 30, got[1] + 58, got[0] + 130, got[1] + 78)); return {c for _, c in im.getcolors(1 << 16)}
    choose(2); shot(f"{OUT}/p25-inked.png"); store(); one = panels()["buttons"][0].get("text"); close(); light = (255, 255, 255) in words(); menu(); act(first()); choose(1); store(); two = panels()["buttons"][0].get("text"); choose(0); store(); three = panels()["buttons"][0].get("text"); ok("light, dark, automatic", (one, light, two, three), ("light", True, "dark", None))
    ok("the window kept its size", now(), start); key("meta_l", "left"); time.sleep(1.5); shot(f"{OUT}/p25-half.png"); half = now(); ok("half of the screen", half != start and int(half.split()[0]) < 800 or half, True); key("meta_l", "pgup"); time.sleep(1.5); shot(f"{OUT}/p25-max.png"); big = now(); ok("all of it", int(big.split()[0]) >= 1270 or big, True); quiet()

def noicon():
    """A button with only its words."""
    l, t, r, b = begin(allow=False)["box"]; menu(); act(first()); start = now(); act("No icon"); store(); shot(f"{OUT}/p25-noicon-edit.png"); ok("saved", (panels()["version"], panels()["buttons"][0]["icon"]), (5, "none")); ok("the window kept its size", now(), start); close(); move(400, 200); time.sleep(.5)
    im = Image.open(shot(f"{OUT}/p25-noicon.png")).convert("RGB"); im.crop((l - 10, t - 10, r + 10, b + 10)).save(f"{OUT}/p25-noicon-slate.png")
    top = lambda x: im.crop((x + 40, t + 30, x + 106, t + 44)).getcolors(1 << 12); ok("nothing where the icon was", (len(top(l)), len(top(l + 136)) > 1), (1, True)); quiet()

def narrow():
    """The list of slates takes little room, also with a long name."""
    begin(allow=False); menu(); act(first()); start = now(); shot(f"{OUT}/p25-narrow.png"); act("Add new slate"); time.sleep(.5); key("alt", "n"); time.sleep(.3); key("ctrl", "a"); text("wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww"); act("Rename"); time.sleep(.6); shot(f"{OUT}/p25-narrow-long.png")
    ok("the whole name is saved", "w" * 32 in sh(f"cat {CONFIG}/panels.json"), True); ok("the window kept its size", now(), start); quiet()

def hand():
    """The shape of the pointer over each part of the panel, from what PointSlate tells the desktop."""
    fresh(); sh("pkill -x pointslate; sleep .5"); start(f"env WAYLAND_DEBUG=client {RUN}", "$HOME/ps/panel.log"); time.sleep(3); s = where(); l, t, r, b = s["box"]
    names_ = {1: "arrow", 16: "hand", 17: "closed hand", 28: "/", 29: "\\"}
    def shape(): time.sleep(.3); return names_.get(int(re.findall(r"set_shape\(\d+, (\d+)\)", sh("grep -a set_shape ps/panel.log | tail -1"))[-1]))
    def over(x, y): move(x + 2, y); time.sleep(.1); move(x, y); return shape()
    ok("the space around the buttons, and between them", [over(*at) for at in (s["edge"], (l + 200, t + 8), s["gap"])], ["hand"] * 3); ok("a button", over(*s["tile"]), "arrow"); ok("the corners", [over(l + 5, t + 5), over(r - 5, t + 5)], ["\\", "/"])
    x, y = s["edge"]; over(x, y); button(True); time.sleep(.2); held = shape(); [move(x - 10 * n, y - 5 * n) for n in range(1, 11)]; moved = shape(); button(False); ok("held, dragged, and let go", (held, moved, shape(), box()[:2] != (l, t)), ("closed hand", "closed hand", "hand", True))
    l, t, r, b = box(); over(l + 5, t + 5); button(True); [move(l + 5 - 8 * n, t + 5 - 4 * n) for n in range(1, 6)]; pulled = shape(); button(False); ok("a corner while it is pulled", pulled, "\\"); quiet()

def player():
    """A media button without a player looks as the user made it, with dashes around it."""
    s = begin(); l, t, r, b = s["box"]; play = (l + 288, t + 114)
    def look(name): im = Image.open(shot(f"{OUT}/p25-{name}.png")).convert("RGB"); return im.getpixel((play[0] + 12, play[1] + 12)), len({im.getpixel((x, play[1])) for x in range(play[0] + 20, play[0] + 110)}) > 1
    ok("its color, and dashes", look("noplayer"), ((0xff, 0xd2, 0x8d), True)); draw(); menu(); act(next(n for n in names() if n.startswith("Button 6,"))); image("button", "red.png"); store(); close(); move(400, 200); time.sleep(.5)
    ok("its image, and dashes", look("noplayer-image"), ((200, 40, 40), True)); quiet()

def through():
    """How much shows through."""
    s = begin(); got = s["box"]; menu(); act(first()); opacity("slate", 0); opacity("button", 50); shot(f"{OUT}/p25-through.png"); store(); two = panels(); close(); click(400, 200)
    ok("saved", (two["buttons"][0].get("opacity"), two.get("background")), (50, {"opacity": 0}))
    move(400, 200); behind = [Image.open(shot(f"{OUT}/p25-clear.png")).convert("RGB").getpixel((got[0] + 8, got[1] + y)) for y in (8, 100)]; ok("the slate shows what is behind it", (0x18, 0x26, 0x3b) in behind, False)
    n = keys(); click(*s["tile"]); time.sleep(.5); ok("a tap works", keys() - n, 2); a = (got[0] + 200, got[1] + 5); drag(a, (a[0] - 100, a[1] - 100)); ok("and what can't be seen still drags", near(log("^panel: dropped")[-1].split()[3].split(",") and [int(v) for v in log("^panel: dropped")[-1].split()[3].split(",")], (got[0] - 100, got[1] - 100), 1), True)
    quiet()

def icons():
    begin(allow=False); menu(); act(first()); start = now(); act("Speaker"); shot(f"{OUT}/p25-icons.png"); store(); ok("an icon from the new ones", (panels()["version"], panels()["buttons"][0]["icon"]), (5, "volume"))
    act("Rocket"); shot(f"{OUT}/p25-icon.png"); act(next(n for n in names() if n.startswith("Button 2,"))); act(first()); shot(f"{OUT}/p25-icon2.png"); ok("the window kept its size", now(), start)
    drag((1040, 513), (340, 513)); act("Rocket"); key("shift", "tab"); time.sleep(.3); text("arrow left"); time.sleep(.8); shot(f"{OUT}/p25-search.png"); ok("the search leaves what has the words", {"Arrow left", "Arrow left right"} <= set(names()) and "Rocket" not in names(), True)
    text("zz"); time.sleep(.8); ok("or says that there is none", "No icon has that name." in names(), True); quiet()

def over():
    """With the editing window open: the slate is above every window, wherever it is dragged, and its padding can be set."""
    s = begin(allow=False); menu(); time.sleep(.5); l, t, r, b = s["box"]
    def there(dx, dy):
        im = Image.open(shot(f"{OUT}/p25-over.png")).convert("RGB"); return all(im.getpixel((l + dx + x, t + dy + y)) == (0x6d, 0xa4, 0x90) for x, y in ((24, 24), (138, 24), (24, 98)))
    ok("over the editing window when that opens", there(0, 0), True)
    a = (l + 60, t + 6); move(*a); time.sleep(.2); button(True); seen_there = []; at = (0, 0)
    for to in ((-200, -100), (-500, -300), (-800, -480), (-300, -460), (-40, -200)):
        for n in range(1, 11): move(a[0] + at[0] + (to[0] - at[0]) * n / 10, a[1] + at[1] + (to[1] - at[1]) * n / 10); time.sleep(.015)
        at = to; time.sleep(.15); seen_there.append(there(*to))
    button(False); time.sleep(.5); ok("and all the way while it is dragged across it", seen_there, [True] * 5); ok("and after", (there(*at), sh("pgrep -xc pointslate")), (True, "1")); shot(f"{OUT}/p25-dropped.png")
    key("alt", "c"); time.sleep(.6)
    def pad(count): sh(f"echo {base64.b64encode(COLUMNS.replace('COUNT', str(count)).replace('WHICH', 'o.get_value_iface().get_maximum_value() == 80').encode()).decode()} | base64 -d | timeout 20 python3 -"); time.sleep(.6)
    for space in (60, 4):
        menu(); pad(space); shot(f"{OUT}/p25-pad{space}.png"); key("alt", "c"); time.sleep(.7); got = box(); shot(f"{OUT}/p25-padded{space}.png"); ok(f"edge padding {space}", (size(got), saved()["padding"]), ((402 + 2 * space, 190 + 2 * space), space))
    drag((got[0] + 200, got[1] + 1), (got[0] + 100, got[1] - 99)); now = box(); ok("a thin edge still drags", near(now, (got[0] - 100, got[1] - 100, got[2] - 100, got[3] - 100), 1) or now, True)
    sh("pkill -x pointslate; sleep .4"); globals()["panel"](); ok("it is there after a new start", box(), now)
    menu(); key("alt", "o"); time.sleep(.5); key("alt", "c"); time.sleep(.6); ok("Reset size and position leaves it", (saved()["padding"], size(box())), (4, (410, 198)))

def blank():
    def file(): return json.loads(sh(f"cat {CONFIG}/panels.json"))
    begin(allow=False); menu(); shot(f"{OUT}/p25-window.png"); act("Add new slate"); time.sleep(.8); shot(f"{OUT}/p25-blank.png")
    ok("a new slate has no buttons", (file()["panels"][2]["name"], file()["panels"][2]["buttons"], [n for n in names() if n.startswith("Button")]), ("New slate", [], []))
    key("alt", "c"); time.sleep(.8); got = box(); shot(f"{OUT}/p25-blankone.png"); ok("it is on the screen, one place large", size(got), (162, 124)); drag((got[0] + 80, got[1] + 60), (got[0] - 220, got[1] - 40)); ok("and can be dragged anywhere", near(box()[:2], (got[0] - 300, got[1] - 100), 1), True)
    sh("pkill -x pointslate; sleep .4"); globals()["panel"](); ok("it is there after a new start", size(box()), (162, 124))
    menu(); act("Empty place, row 1, column 1"); act("Empty place, row 1, column 2"); key("alt", "s"); time.sleep(.8); key("alt", "c"); time.sleep(.8); ok("two buttons: as large as those", size(box()), (298, 124))
    menu(); act("Empty place, row 1, column 3"); time.sleep(.4); shot(f"{OUT}/p25-added.png"); ok("a click on an empty place adds a button, which is selected", ("Button 3, Shortcut, Ctrl+B" in names(), "Button 3" in names(), "Add" in names()), (True, True, False))
    act("Undo"); ok("Undo takes it away again", ("Button 3, Shortcut, Ctrl+B" in names(), "No button" in names()), (False, True)); key("alt", "c"); time.sleep(.6)
    menu(); act("Add new slate"); time.sleep(.8); ok("the next one gets a number", file()["panels"][3]["name"], "New slate 2"); ok("nothing says panel", [n for n in names() if re.search("panel", n, re.I)], [])
    quiet()

def says_():
    s = begin(allow=False); ok("nothing to say at first", says(), None); request("deny"); ok("refused: the window says so, not the panel", (says(), "Try again" in names()), (None, True)); key("esc"); time.sleep(.6)
    request("allow"); click(400, 200); n = keys(); click(*s["tile"]); time.sleep(.5); ok("it worked: nothing to say", (keys() - n, says()), (2, None))
    click(*s["play"]); time.sleep(.5); ok("no player: a message", (says() or "")[:24], "No media player is open. "[:24]); shot(f"{OUT}/p25-says.png"); ok("the app kept the keyboard", keys() - n, 2)
    time.sleep(7); ok("it goes away", says(), None); click(*s["play"]); time.sleep(.5); click(*s["tile"]); time.sleep(.5); ok("or with the next tap that works", (says(), keys() - n), (None, 4))
    f = focus(); click(*s["play"]); time.sleep(.5); m = s["box"][1] - 25; click((s["box"][0] + s["box"][2]) // 2, m); time.sleep(.4); ok("or when it is pressed", (says(), focus() - f), (None, 0))
    end_access(); time.sleep(.5); ok("access ended: a message", says(), "Keyboard access has ended. The next press on the slate asks for it again.")
    click(400, 200); click(*s["tile"]); time.sleep(1.2); ok("and the next press asks", "Enable shortcuts" in names(), True)

def edit():
    def rows(): return [name for role, _, name in tree() if role == "radio button"]
    def usable(name): return [on for role, on, n in tree() if n == name and role == "button"]
    def mark(name):
        """Marks the panel next to the one in use, with the keyboard: from its name back to the list, and then up or down."""
        key("alt", "n"); time.sleep(.2); key("shift", "tab"); time.sleep(.2); key("down" if name == "Listening" else "up"); time.sleep(.8)
    begin(allow=False); menu(); ok("every panel is in the list, and the draft is of the marked one", (rows(), "Button 1, New tab, Ctrl+T" in names(), usable("Save slate")), (["Browser", "Listening"], True, [False]))
    shot(f"{OUT}/p25-window.png"); mark("Listening"); ok("marking the other one: its draft, and it is on the screen", ("Button 1, New tab, Ctrl+T" in names(), any(n.startswith("Button 1,") for n in names())), (False, True))
    first = next(n for n in names() if n.startswith("Button 1,")); act(first); act("Remove"); ok("a change can be saved", usable("Save slate"), [True])
    mark("Browser"); shot(f"{OUT}/p25-ask.png"); ok("another panel is marked now: a question first", "Save your changes to “Listening” first?" in names(), True)
    act("Keep editing"); ok("Keep editing: the draft is still there", (first in names(), usable("Save slate")), (False, [True]))
    mark("Browser"); act("Save them"); time.sleep(.8); ok("Save them: saved, and then the other panel", ("Button 1, New tab, Ctrl+T" in names(), usable("Save slate")), (True, [False]))
    mark("Listening"); ok("the change is there", first in names(), False)
    act("Restore previous save"); time.sleep(.4); mark("Browser"); act("Discard them"); time.sleep(.6); mark("Listening"); ok("Discard them: gone", first in names(), False)
    act("Add new slate"); time.sleep(.6); ok("added", rows(), ["Browser", "Listening", "New slate"]); act("Delete"); time.sleep(.6); pic = Image.open(shot(f"{OUT}/p25-delete.png")).convert("RGB"); ok("a question looks like the desktop's own", any(c == (0x22, 0x34, 0x4f) for _, c in pic.getcolors(1 << 24)), False); act("Delete it"); time.sleep(.6); ok("deleted", rows(), ["Browser", "Listening"])
    key("esc"); time.sleep(.8); ok("Escape closes the window", "Save slate" in names(), False)
    # GTK says one thing itself about every window like the panel, once a program reads the windows out. It means nothing.
    ok("nothing went to the log as an error", [line for line in log("panicked\\|CRITICAL") if "set_a11y_properties" not in line], [])

def many():
    def free(row, column): return f"Empty place, row {row}, column {column}"
    def grid(): panel = json.loads(sh(f"cat {CONFIG}/panels.json"))["panels"][0]; return panel["version"], panel["grid"]["columns"], panel["grid"]["rows"], len(panel["buttons"])
    s = begin(); menu(); act(free(3, 1)); act(free(3, 2)); act(free(4, 3)); shot(f"{OUT}/p25-more.png"); key("alt", "s"); time.sleep(.8); key("alt", "c"); time.sleep(.8)
    got = box(); shot(f"{OUT}/p25-nine.png"); ok("three more buttons in two more rows: the panel grew by those", (size(got), grid()), ((434, 418), (3, 3, 4, 9)))
    n = keys(); w = where(); click(round(w["box"][0] + 81), round(w["box"][1] + 258)); time.sleep(.4); ok("a new button works", (keys() - n, log("^tap")[-1].split(": ")[1]), (2, "Sent Ctrl+B."))
def columns():
    def grid(): panel = json.loads(sh(f"cat {CONFIG}/panels.json"))["panels"][0]; return panel["version"], panel["grid"]["columns"], panel["grid"]["rows"], len(panel["buttons"])
    begin(allow=False)
    def columns(count):
        """Types a number into the field for the columns: it is the stop before the draft."""
        sh(f"echo {base64.b64encode(COLUMNS.replace('COUNT', str(count)).replace('WHICH', 'o.get_value_iface().get_maximum_value() == 16').encode()).decode()} | base64 -d | timeout 20 python3 -"); time.sleep(.7)
    menu(); columns(6); shot(f"{OUT}/p25-bar.png"); key("alt", "s"); time.sleep(.8); key("alt", "c"); time.sleep(.8); got = box(); ok("six columns: one row", (size(got), grid()), ((842, 124), (3, 6, 1, 6)))
    menu(); columns(1); shot(f"{OUT}/p25-column.png"); key("alt", "s"); time.sleep(.8); key("alt", "c"); time.sleep(.8); got = box(); ok("one column", (grid(), size(got)), ((3, 1, 6, 6), (162, 614)))
    menu(); act("Button 1, New tab, Ctrl+T"); act("Remove"); act("Button 2, Next tab, Ctrl+Tab"); act("Remove"); key("alt", "s"); time.sleep(.8); key("alt", "c"); time.sleep(.8); got = box(); shot(f"{OUT}/p25-four.png"); ok("fewer buttons: a smaller panel, without the empty places above", (grid()[3], size(got)), (4, (162, 418)))
    quiet()

def lock():
    s = begin(); n = keys(); session = "$(loginctl list-sessions --no-legend | awk '$3 == \"'$USER'\" && $4 ~ /seat/ {print $1}')"
    sh(f"loginctl lock-session {session}"); time.sleep(3); ok("locked", log("^screen"), ["screen: locked"]); click(*s["tile"]); time.sleep(.5)
    sh(f"loginctl unlock-session {session}"); time.sleep(3); ok("a press on the lock screen sends nothing", (keys() - n, taps()), (0, 0))
    click(400, 200); click(*s["tile"]); time.sleep(.5); ok("after unlocking it works at once", (keys() - n, taps(), log("^screen")[-1]), (2, 1, "screen: unlocked"))

COLUMNS = """import gi; gi.require_version('Atspi', '2.0'); from gi.repository import Atspi; Atspi.set_timeout(800, 800)
def walk(o):
    yield o
    for n in range(o.get_child_count()): yield from walk(o.get_child_at_index(n))
desk = Atspi.get_desktop(0)
for n in range(desk.get_child_count()):
    if desk.get_child_at_index(n).get_name() == 'pointslate':
        for o in walk(desk.get_child_at_index(n)):
            if o.get_role_name() in ('spin button', 'slider') and WHICH: o.get_value_iface().set_current_value(COUNT)"""

parts = {"tray": tray, "drag": dragged, "corners": corners, "resize": resize, "smooth": smooth, "about": about, "remember": remember, "forget": forget, "windows": windows, "photos": photos, "record": record, "send": send, "colors": colors, "steady": steady, "steady12": steady12, "right": right, "wide": wide, "handle": handle, "pictures": pictures, "through": through, "player": player, "hand": hand, "narrow": narrow, "noicon": noicon, "ink": ink, "icons": icons, "over": over, "blank": blank, "says": says_, "edit": edit, "many": many, "columns": columns, "lock": lock}
if __name__ == "__main__": run(parts, sys.argv[1:])
