"""Drives a libvirt test VM: mouse, touch and keys through QEMU, programs over SSH, and screenshots.

It never touches the desktop it runs on. Settings come from the environment:
  PS_VM      the libvirt domain, with a Plasma session at 1280x800 and scale 1
  PS_VM_SSH  user@address, reachable with PS_VM_KEY, without a password
  PS_RUN     what starts PointSlate in the VM (default: the release build, which is copied there). For the Flatpak, after
             installing it there: "flatpak run com.dlnkd.PointSlate"
  PS_BUILD   where that build is (default: target/release; after tools/in-container.sh it is target/container/release)
  PS_OUT     where screenshots go (default: a new temporary directory)
Needs virsh, ssh and Pillow. Make sure that nobody else is using the VM.
"""
import base64, json, os, re, subprocess, tempfile, time

from PIL import Image

VM, HOST, KEY = os.environ["PS_VM"], os.environ["PS_VM_SSH"], os.environ["PS_VM_KEY"]
OUT = os.environ.get("PS_OUT") or tempfile.mkdtemp(prefix="pointslate-")
RUN = os.environ.get("PS_RUN", "$HOME/ps/pointslate")
W, H = 1280, 800
SSH = ["ssh", "-o", "BatchMode=yes", "-i", KEY, HOST]
ENV = ("export PATH=$PATH:$HOME/ps; export XDG_RUNTIME_DIR=/run/user/$(id -u); export DBUS_SESSION_BUS_ADDRESS=unix:path=$XDG_RUNTIME_DIR/bus XDG_CURRENT_DESKTOP=KDE "
       "WAYLAND_DISPLAY=$(cd $XDG_RUNTIME_DIR && ls -d wayland-? | head -1); ")

def qmp(cmd, args=None):
    r = subprocess.run(["virsh", "-c", "qemu:///system", "qemu-monitor-command", VM, json.dumps({"execute": cmd, "arguments": args or {}})], capture_output=True, text=True)
    out = json.loads(r.stdout or "{}")
    if "error" in out or r.returncode: raise RuntimeError(r.stdout + r.stderr)
    return out.get("return")
def send(*events): qmp("input-send-event", {"events": list(events)})
def sh(cmd, env=True, check=False, wait=300):
    # Nothing here takes minutes, unless it says so. If something does, it waits for what will never come, such as a PointSlate that is gone.
    r = subprocess.run(SSH + [(ENV if env else "") + cmd], capture_output=True, text=True, timeout=wait)
    if check and r.returncode: raise RuntimeError(r.stdout + r.stderr)
    return (r.stdout + r.stderr).strip()
def start(cmd, log): sh(f"setsid nohup {cmd} > {log} 2>&1 < /dev/null &")
def axis(v, n): return max(0, min(32767, round(v * 32767 / (n - 1))))
def move(x, y): send({"type": "abs", "data": {"axis": "x", "value": axis(x, W)}}, {"type": "abs", "data": {"axis": "y", "value": axis(y, H)}})
def button(down, which="left"): send({"type": "btn", "data": {"button": which, "down": down}})
def click(x, y, hold=0.05, which="left"):
    # QEMU's position and buttons are separate devices. The first one sleeps after two seconds, and then its first event
    # arrives late, even after the button's. So wake it first.
    move(x + 1, y); time.sleep(0.08); move(x, y); time.sleep(0.05); button(True, which); time.sleep(hold); button(False, which); time.sleep(0.05)
def key(*codes):
    for c in codes: send({"type": "key", "data": {"key": {"type": "qcode", "data": c}, "down": True}})
    for c in reversed(codes): send({"type": "key", "data": {"key": {"type": "qcode", "data": c}, "down": False}})
    time.sleep(0.03)
def text(s):
    names = {" ": ["spc"], "\n": ["ret"], ".": ["dot"], "/": ["slash"], "-": ["minus"], ":": ["shift", "semicolon"]}
    for ch in s: key(*names.get(ch, [ch]))
def finger(kind, slot, x=None, y=None):
    ev = []
    if kind in ("begin", "end", "cancel"):
        ev.append({"type": "mtt", "data": {"type": kind, "slot": slot, "tracking-id": slot + 1 if kind == "begin" else -1, "axis": "x", "value": 0}})
    if x is not None:
        for a, v, n in (("x", x, W), ("y", y, H)):
            ev.append({"type": "mtt", "data": {"type": "data", "slot": slot, "tracking-id": slot + 1, "axis": a, "value": axis(v, n)}})
    send(*ev)
def shot(path):
    subprocess.run(["virsh", "-c", "qemu:///system", "screenshot", VM, path], capture_output=True, check=True)
    return path

def taps():
    """How many taps were sent to the app."""
    return len(log("^tap.*: Sent"))
def recv():
    s=sh("grep -a -c 'caret off' ps/receiver.log; grep -a 'window active' ps/receiver.log | tail -1; grep -a 'key presses' ps/receiver.log | tail -1")
    return {"caret_off":int(s.splitlines()[0]),"losses":int(re.search(r'losses=(\d+)',s).group(1)),"keys":int((re.search(r'presses=(\d+)',s) or [0,0])[1])}
def install():
    """Copies the release build to the VM."""
    target = os.environ.get("PS_BUILD") or os.path.join(os.path.dirname(__file__), "../../target/release")
    sh("mkdir -p ps; pkill -x pointslate; pkill -x receiver; sleep .5")
    subprocess.run(["scp", "-q", *SSH[1:-1], f"{target}/pointslate", f"{target}/receiver", f"{HOST}:ps/"], check=True)
def panel():
    """Starts the panel, with the pointer elsewhere: clicks don't count until the pointer has moved on the panel."""
    move(400, 200)
    start(RUN, "$HOME/ps/panel.log"); time.sleep(2.5)
STATE = "$HOME/.var/app/com.dlnkd.PointSlate/.local/state/pointslate" if "flatpak" in RUN else "$HOME/.local/state/pointslate"
CONFIG = "$HOME/.var/app/com.dlnkd.PointSlate/config/pointslate" if "flatpak" in RUN else "$HOME/.config/pointslate"
def fresh():
    """Starts the receiver with the keyboard focus, and then the panel in its normal place, with nothing saved."""
    sh(f"pkill -x pointslate; pkill -x receiver; sleep .5; rm -rf {STATE} {CONFIG}"); start("$HOME/ps/receiver", "$HOME/ps/receiver.log"); time.sleep(2.5)
    panel(); click(400, 200); time.sleep(.3)
def box():
    """Finds the panel on the screen by its colour, wherever it was dragged to. The panel is there within a second of its start, but not while the desktop is busy with something else that starts, such as a browser: so this looks again for a while before it gives up."""
    for _ in range(12):
        pts=slate(Image.open(shot(f"{OUT}/box.png")).convert("RGB").crop((0,0,W,H-48)))
        if pts: break
        time.sleep(1)
    return (min(p[0] for p in pts),min(p[1] for p in pts),max(p[0] for p in pts)+2,max(p[1] for p in pts)+2)

def plug():
    """Adds a virtual touchscreen to the VM. It goes away when the VM shuts down."""
    try: qmp("device_add",{"driver":"virtio-multitouch-pci","id":"pstouch","bus":os.environ.get("PS_VM_BUS","pci.10")})
    except RuntimeError as e:
        if "Duplicate" not in str(e): raise
    time.sleep(2.5); print("touch device:", sh("grep -i -A0 'multitouch\\|Touch' /proc/bus/input/devices | head -2"))
def tap(p,hold=.05,slot=0):
    """Like click(), with a finger."""
    finger("begin",slot,*p); time.sleep(hold); finger("end",slot); time.sleep(.05)

res = []
def ok(name, got, want):
    res.append(got == want)
    print("PASS" if got == want else "FAIL", name, "" if got == want else f"| got {got}, want {want}", flush=True)
def run(parts, chosen):
    """Installs the build, runs the chosen parts or all of them, and exits with the result."""
    install()
    for part in chosen or parts:
        print(f"== {part}", flush=True); parts[part]()
    sh("pkill -x pointslate; pkill -x receiver")
    print(f"{sum(res)} of {len(res)} passed. Screenshots: {OUT}")
    raise SystemExit(not all(res))

def log(pattern): return sh(f"grep -a '{pattern}' ps/panel.log").splitlines()
def portal(kind):
    """How many questions ("request") or grants ("session") Plasma's portal has open now, except GTK's own sessions. Only asks the folders that they are in: an open question doesn't answer itself, and busctl would wait for it for 25 seconds."""
    return int(sh(f"""inside() {{ busctl --user --xml-interface introspect org.freedesktop.impl.portal.desktop.kde $1 2> /dev/null | grep -o '<node name="[^"]*"' | cut -d'"' -f2; }}
        at=/org/freedesktop/portal/desktop/{kind}; for sender in $(inside $at); do inside $at/$sender; done | grep -vc '^gtk[0-9]*$'""").splitlines()[-1])
def end_access():
    """Chooses End in the menu of Plasma's Remote Control tray icon. Over D-Bus, because the icon isn't always in the same place, and can be behind the arrow."""
    sh("""for item in $(busctl --user call org.kde.StatusNotifierWatcher /StatusNotifierWatcher org.freedesktop.DBus.Properties Get ss org.kde.StatusNotifierWatcher RegisteredStatusNotifierItems | grep -o ':[0-9.]*/StatusNotifierItem' | cut -d/ -f1); do
        busctl --user get-property $item /StatusNotifierItem org.kde.StatusNotifierItem Id | grep -q xdg-desktop-portal-kde || continue
        id=$(busctl --user call $item /MenuBar com.canonical.dbusmenu GetLayout iias -- 0 -1 0 | grep -o '"submenu" [0-9]* (ia{sv}av) [0-9]*' | awk '{print $4}')
        busctl --user call $item /MenuBar com.canonical.dbusmenu Event isvu $id clicked s "" 0; done"""); time.sleep(1)
NAMES = ["new", "next", "reopen", "find", "tile", "play"]
def where(columns=3):
    """Where the parts of the Browser panel are on the screen, at whatever size it has. "tile" is Address, "gap" is between two buttons, and "edge" is the space around them, where the panel is dragged. Stops if something covers the panel."""
    l, t, r, b = box(); by = (r - l) / (26 + 136 * columns)
    at = lambda x, y: (round(l + x * by), round(t + y * by))
    first = Image.open(f"{OUT}/box.png").convert("RGB").getpixel(at(26, 26))
    assert first in ((0x6d, 0xa4, 0x90), (0x9c, 0xea, 0xcd)), f"something covers the panel: {first}"
    tiles = {name: at(81 + 136 * (n % columns), 62 + 98 * (n // columns)) for n, name in enumerate(NAMES)}
    return {"box": (l, t, r, b), "by": by, "gap": at(149, 62), "edge": at(12, 62), **tiles}
def says():
    """What the panel says next to it now, if anything."""
    shown = Image.open(shot(f"{OUT}/says.png")).convert("RGB").crop((0, 0, W, H - 48)); px = shown.load()
    if sum(px[x, y] == (0x22, 0x34, 0x4f) for y in range(0, shown.height, 3) for x in range(0, shown.width, 3)) < 100: return None
    return (log("^message") or ["message: "])[-1].removeprefix("message: ")
# Another program that doesn't answer would hold up every question for 15 seconds (seen on Plasma 6.6, with xdg-desktop-portal-gtk): so wait less.
TREE = """import gi; gi.require_version('Atspi', '2.0'); from gi.repository import Atspi; Atspi.set_timeout(800, 800)
def walk(o):
    # A window that is closing can be gone between two questions about it. Then it isn't there, and that is all.
    try:
        print(o.get_role_name(), o.get_state_set().contains(Atspi.StateType.SENSITIVE), ' '.join(o.get_name().splitlines()), sep='|')
        children = [o.get_child_at_index(n) for n in range(o.get_child_count())]
    except Exception: return
    for child in children:
        if child is not None: walk(child)
desk = Atspi.get_desktop(0)
for n in range(desk.get_child_count()):
    try: app = desk.get_child_at_index(n); mine = app.get_name() == 'pointslate'
    except Exception: continue
    if mine: walk(app)"""
def tree():
    """What PointSlate's windows tell a screen reader: (role, whether it can be used, name). Needs Python's gi and at-spi2-core in the VM."""
    for _ in range(3):
        out = sh(f"echo {base64.b64encode(TREE.encode()).decode()} | base64 -d | timeout 20 python3 - 2> /dev/null")
        lines = [l.split("|", 2) for l in out.splitlines()]
        if all(len(l) == 3 for l in lines): return [(role, usable == "True", name) for role, usable, name in lines]
        # Something else got into it, as can happen while a window comes or goes. Once more.
        time.sleep(.5)
    raise RuntimeError(f"what the windows tell a screen reader can't be read: {out[:400]}")
def layouts(names):
    """Sets the user's keyboard layouts, such as "us,us(dvorak)", and switches to the first one. KWin sometimes misses the change (6 of 270 times), so this checks."""
    pairs = [re.fullmatch(r"(\w+)(?:\((\w+)\))?", name).groups("") for name in names.split(",")]
    full = {"us": "English (US)", "us(dvorak)": "English (Dvorak)", "de": "German", "fr": "French", "ru": "Russian"}
    def write(pairs):
        lists = [",".join(part) for part in zip(*pairs)]
        sh(f"kwriteconfig6 --file kxkbrc --group Layout --key VariantList '{lists[1]}'; kwriteconfig6 --file kxkbrc --group Layout --key Use true; "
           f"kwriteconfig6 --notify --file kxkbrc --group Layout --key LayoutList {lists[0]}; gdbus emit --session --object-path /Layouts --signal org.kde.keyboard.reloadConfig"); time.sleep(1.5)
    def used(): return re.findall(r'"\w+" "[^"]*" "([^"]*)"', sh("busctl --user call org.kde.keyboard /Layouts org.kde.KeyboardLayouts getLayoutsList"))
    write(pairs)
    for _ in range(5):
        if used() == [full[name] for name in names.split(",")]: break
        # Writing the same value again wouldn't tell KWin anything, and neither would another variant of the same layouts: so write another layout first.
        print(f"      KWin missed the change to {names} and still uses {used()}: trying again"); write([("de" if pairs[0][0] == "us" else "us", "")]); write(pairs)
    else: raise RuntimeError(f"KWin doesn't take the layouts {names}")
    layout(0)
def tells():
    """Whether this Plasma says which layout is on. 6.6 doesn't, so with several layouts that differ PointSlate sends nothing there."""
    return tuple(int(n) for n in re.findall(r"\d+", sh("plasmashell --version"))[:2]) >= (6, 7)
def layout(n):
    sh(f"busctl --user call org.kde.keyboard /Layouts org.kde.KeyboardLayouts setLayout u {n}"); time.sleep(.6)
def request(answer, french=False):
    """Asks for access by pressing a button of the panel, and answers Plasma's dialog: allow, deny or close."""
    s = where(); click(*s["tile"]); time.sleep(1.2); shot(f"{OUT}/setup.png")
    key("tab"); key("ret"); time.sleep(2.5); shot(f"{OUT}/dialog.png")
    ok("Plasma asks", portal("request"), 1)
    key(*{"allow": ["alt", "q" if french else "a"], "deny": ["alt", "d"], "close": ["alt", "f4"]}[answer]); time.sleep(1.8)

SLATE = (0x18, 0x26, 0x3b)
ACT = """import gi, sys; gi.require_version('Atspi', '2.0'); from gi.repository import Atspi; Atspi.set_timeout(800, 800)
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
# What a window of PointSlate is for a screen reader: the panel and the ordinary windows are frames, and the questions that they ask are dialogs.
WINDOWS = ("frame", "dialog")
def names(): return [name for _, _, name in tree()]
def slate(im, least=200):
    """Every second point of a picture that has the panel's color, without the spots that are too small to be the panel. PointSlate's icon has that
    color too, and the desktop shows it in title bars, in the taskbar, and in its tray for as long as PointSlate runs without a window (see "tray" in
    p22.py). The space around the panel's buttons is far more than that: the icon in the taskbar is about 30 points at 100%, and 115 at 200%."""
    px = im.load(); left = {(x, y) for y in range(0, im.height, 2) for x in range(0, im.width, 2) if px[x, y] == SLATE}; kept = []
    while left:
        todo = [left.pop()]; spot = list(todo)
        while todo:
            x, y = todo.pop()
            for next_ in ((x + 2, y), (x - 2, y), (x, y + 2), (x, y - 2)):
                if next_ in left: left.discard(next_); todo.append(next_); spot.append(next_)
        if len(spot) >= least: kept += spot
    return kept
def seen(png, left=0, right=None):
    """The box around everything in the panel's color, in the part of a picture between two columns. Its icon doesn't count: see slate()."""
    im = Image.open(png).convert("RGB"); at = slate(im.crop((left, 0, right or im.width, im.height)))
    return at and (min(x for x, _ in at) + left, min(y for _, y in at), max(x for x, _ in at) + left + 2, max(y for _, y in at) + 2)
def near(a, b, by=4): return bool(a) and all(abs(p - q) <= by for p, q in zip(a, b))
def item():
    """PointSlate's connection, which has its tray icon: what the tray calls."""
    return sh("""for item in $(busctl --user call org.kde.StatusNotifierWatcher /StatusNotifierWatcher org.freedesktop.DBus.Properties Get ss org.kde.StatusNotifierWatcher RegisteredStatusNotifierItems | grep -o ':[0-9.]*/StatusNotifierItem' | cut -d/ -f1); do
        busctl --user get-property $item /StatusNotifierItem org.kde.StatusNotifierItem Id | grep -q com.dlnkd.PointSlate && echo $item; done""")
def toggle():
    """What a click on the tray icon does. The click itself is in p25.py."""
    sh(f"busctl --user call {item()} /StatusNotifierItem org.kde.StatusNotifierItem Activate ii 0 0"); time.sleep(.7)
def menu(s=None):
    """Opens the editing window, by starting PointSlate again."""
    sh(RUN); time.sleep(1.5)
def quit_app(s=None):
    menu(); key("alt", "q"); time.sleep(1.5)
def exports(parts):
    """What another check gets from this one with "import *": everything but its parts, whose names could hide a helper's."""
    import inspect
    names = inspect.stack()[1].frame.f_globals
    return [name for name, value in names.items() if not name.startswith("_") and not any(value is part for part in parts.values())]
