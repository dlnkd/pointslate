"""The P10 checks: the Browser panel, its states, and the way back from a missing permission (see drive.py). Usage: p10.py [contract|states|layouts|media|denied|portal|crash]...

It reads the panel as a screen reader does, and the colors from the screen.
"""
import sys

from drive import *

SPEC = os.path.join(os.path.dirname(__file__), "../../docs/format/examples/valid-browser.json")
SWATCHES = {"mint": "9ceacd", "sky": "b3d9fe", "lilac": "cdc3ff", "amber": "ffd28d", "rose": "ffbebc", "slate": "32445c"}
NONE, ENDED = "Nothing was sent: there is no keyboard access.", "Keyboard access has ended. The next press on the slate asks for it again."
CTRL_L, CTRL_TAB = ["down Control_L", "down l", "up l", "up Control_L"], ["down Control_L", "down Tab", "up Tab", "up Control_L"]
TILES = ["New tab, Ctrl+T", "Next tab, Ctrl+Tab", "Reopen tab, Ctrl+Shift+T", "Find, Ctrl+F", "Address, Ctrl+L", "Play / pause, No player"]
EXPLAINS, STILL = "To press shortcuts for you, PointSlate needs your desktop's permission to use the keyboard.", "You can still edit and preview this slate."
seen = 0
def keys():
    global seen
    lines = sh("grep -a '^down\\|^up' ps/receiver.log").splitlines(); new = lines[seen:]; seen = len(lines); return new
def begin(names="us"):
    global seen
    layouts(names); fresh(); seen = 0; return where()
def read():
    """The panel as a screen reader has it: its six tiles, and whether they can be used."""
    tiles = [(name, usable) for role, usable, name in tree() if role == "button" and name.split(", ")[0] in [t.split(", ")[0] for t in TILES] and ", " in name][:6]
    return [name for name, _ in tiles], [usable for _, usable in tiles]
def last(): return log("^tap")[-1].split(": ", 1)[1]
def window(title):
    """The text in one of the ordinary windows, and the names of its buttons."""
    nodes = tree(); at = [i for i, n in enumerate(nodes) if n[0] in WINDOWS] + [len(nodes)]
    for a, b in zip(at, at[1:]):
        if nodes[a][2] == title: return next(n[2] for n in nodes[a:b] if n[0] == "label"), [n[2] for n in nodes[a:b] if n[0] == "button"]
    return None, []
def corner(s, tile, png):
    """The color inside a tile, near its top left, and that of the space to its left."""
    im = Image.open(png).convert("RGB"); x, y = s["box"][0] + 16 + 136 * (NAMES.index(tile) % 3), s[tile][1]; return "%02x%02x%02x" % im.getpixel((x + 12, y - 36)), "%02x%02x%02x" % im.getpixel((x - 2, y))
def crop(s, name):
    l, t, r, b = s["box"]; Image.open(shot(f"{OUT}/p10-{name}.png")).crop((l - 8, t - 8, r + 8, b + 8)).save(f"{OUT}/p10-{name}.png"); return f"{OUT}/p10-{name}.png"

def contract():
    s = begin(); file = json.load(open(SPEC)); tiles, _ = read(); png = shot(f"{OUT}/p10-contract.png")
    want = [f"{b['label']}, {'+'.join(b['action']['keys']) if b['action']['type'] == 'chord' else 'No player'}" for b in file["buttons"]]
    ok("six tiles, with the labels and actions of the kit's example, in its order", (tiles, [b["slot"] for b in file["buttons"]]), (want, list(range(6))))
    ok("they have the colors of the spec", [corner(s, tile, png)[0] for tile in NAMES], [SWATCHES[b["color"]] for b in file["buttons"]])
    ok("nothing was asked", (portal("request"), log("^access")), (0, []))

def states():
    s = begin(); size = s["box"]; crop(s, "1-new"); request("allow"); click(400, 200); keys(); crop(s, "2-ready"); ok("ready: the same tiles", read()[0], TILES)
    for tile in NAMES:
        move(s[tile][0] + 1, s[tile][1]); time.sleep(.1); move(*s[tile]); time.sleep(.1); button(True); time.sleep(.3); ring = corner(s, tile, shot(f"{OUT}/box.png"))[1]
        if tile == "reopen": crop(s, "3-pressed")
        move(400, 200); time.sleep(.2); left = corner(s, tile, shot(f"{OUT}/box.png"))[1]; button(False); time.sleep(.1); ok(f"pressing {tile} puts a white ring around it, which goes when the pointer leaves", (ring, left), ("ffffff", "18263b"))
    ok("none of that sent anything", keys(), []); click(*s["tile"]); time.sleep(.4); ok("a tap sends, and only the log says so", (last(), keys(), says()), ("Sent Ctrl+L.", CTRL_L, None))
    menu(); png = crop(s, "4-editing"); full = shot(f"{OUT}/box.png"); ok("editing: the panel is dimmed", corner(s, "tile", full)[0] != SWATCHES["slate"] and corner(s, "new", full)[0] == "6da490", True)
    click(*s["tile"]); time.sleep(.3); ok("and a tap there sends nothing", (keys(), taps()), ([], 1)); key("alt", "f4"); time.sleep(.8); ok("the panel kept its size all the time", where()["box"], size)

def layouts_():
    s = begin("us,us(dvorak),ru"); request("allow"); click(400, 200); time.sleep(.3); layout(2); tiles, _ = read(); crop(s, "5-blocked")
    if not tells():
        ok("this Plasma doesn't say which layout is on: the four letter tiles say so, Next tab doesn't", tiles, [f"{n}, Which layout?" if n not in ("Next tab", "Play / pause") else t for t in TILES for n in [t.split(",")[0]]]); keys()
        click(*s["tile"]); time.sleep(.4); ok("a tap there says why, and sends nothing", (says(), keys()), ("Your Plasma version doesn't say which layout is on, and they differ here. Nothing was sent.", [])); click(*s["next"]); time.sleep(.4); ok("Next tab still works", keys(), CTRL_TAB)
        layouts("us"); time.sleep(.5); ok("with one layout: all as before", read()[0], TILES); click(400, 200); click(*s["tile"]); time.sleep(.4); ok("and it works", keys(), CTRL_L); return
    ok("Russian: the four letter tiles say that they can't work, Next tab doesn't", tiles, [f"{n}, Not on this layout" if n not in ("Next tab", "Play / pause") else t for t in TILES for n in [t.split(",")[0]]])
    keys(); click(*s["tile"]); time.sleep(.4); ok("a tap there says why, and sends nothing", (says(), keys()), ("The Russian layout has no key for it. Nothing was sent.", [])); click(*s["next"]); time.sleep(.4); ok("Next tab still works", keys(), CTRL_TAB)
    layout(0); ok("back on US: all as before", read()[0], TILES); click(*s["tile"]); time.sleep(.4); ok("and it works", keys(), CTRL_L)

def media():
    s = begin(); why = "No media player is open. Open one, then tap again. Nothing was sent."; request("allow"); click(400, 200); time.sleep(.3); keys()
    for _ in range(5): click(*s["play"]); click(*s["tile"]); time.sleep(.1)
    time.sleep(.4); ok("no media player open: five taps on it send nothing, and don't hold up the next tile", keys(), CTRL_L * 5); click(*s["play"]); time.sleep(.4); ok("and it says why", says(), why)

def denied():
    s = begin(); request("deny"); text_, buttons = window("Set up shortcuts"); shot(f"{OUT}/p10-denied.png")
    ok("denied: the window says what is wrong and what to do", (text_, buttons[:2]), (f"Keyboard access is off. To use the shortcuts, try again and allow it when your desktop asks.  {STILL}", ["Not now", "Try again"]))
    key("alt", "f4"); time.sleep(.8); keys(); click(*s["tile"]); time.sleep(1.2); text_, _ = window("Set up shortcuts"); ok("the next tap opens it again, and sends nothing", (bool(text_), last(), keys()), (True, NONE, [])); key("esc"); time.sleep(.6)
    click(*s["tile"]); time.sleep(1.2); key("tab"); key("ret"); time.sleep(2.5); key("alt", "d"); time.sleep(1.8); key("tab"); key("tab"); key("tab"); key("ret"); time.sleep(2.5); again = portal("request"); key("alt", "a"); time.sleep(1.8)
    click(400, 200); time.sleep(.3); keys(); click(*s["tile"]); time.sleep(.4); ok("denied again, then Try again and Allow: it works", (again, keys()), (1, CTRL_L))
    end_access(); time.sleep(.5); ok("access ended from Plasma's tray: the panel says so, and how to get it back", says(), ENDED)
    request("allow"); click(400, 200); time.sleep(.3); keys(); click(*s["tile"]); time.sleep(.4); ok("allowed again: it works", keys(), CTRL_L); menu(); end_access(); key("alt", "f4"); time.sleep(.8); click(400, 200); time.sleep(.3); keys(); click(*s["tile"]); time.sleep(1.2); ok("the same when it ends while the editing window is open: the next tap asks", (portal("session"), "Enable shortcuts" in names(), keys()), (0, True, []))

def portal_():
    """The desktop's permission service is missing, in three ways."""
    unit = "$XDG_RUNTIME_DIR/systemd/user/xdg-desktop-portal.service.d"; restart = "systemctl --user daemon-reload; systemctl --user restart xdg-desktop-portal"
    offers = f"Your desktop doesn't offer keyboard access to apps. On KDE Plasma 6, that comes with the package xdg-desktop-portal-kde. Make sure that it is installed and up to date, log out and in again, and then try again.  {STILL}"
    cases = {"Plasma's part isn't installed": (f"mkdir -p {unit} ps/none; printf '[Service]\\nEnvironment=XDG_DESKTOP_PORTAL_DIR=%s\\n' $HOME/ps/none > {unit}/none.conf; {restart}", f"rm -r {unit} ps/none; {restart}"),
             "Plasma's part doesn't start": ("systemctl --user mask --runtime --now plasma-xdg-desktop-portal-kde; systemctl --user restart xdg-desktop-portal", f"systemctl --user unmask --runtime plasma-xdg-desktop-portal-kde; systemctl --user start plasma-xdg-desktop-portal-kde; {restart}"),
             "there is no service at all": ("systemctl --user mask --runtime --now xdg-desktop-portal", "systemctl --user unmask --runtime xdg-desktop-portal; systemctl --user start xdg-desktop-portal")}
    for n, (name, (break_, mend)) in enumerate(cases.items()):
        s = begin(); sh(break_); time.sleep(2)
        try:
            click(*s["tile"]); time.sleep(1.2); key("tab"); key("ret"); time.sleep(4); text_, buttons = window("Set up shortcuts"); shot(f"{OUT}/p10-portal-{n}.png")
            ok(f"{name}: the window says what to do", (text_, buttons[:2]), (offers, ["Not now", "Try again"])); key("alt", "f4"); time.sleep(.8)
        finally: sh(mend); time.sleep(3)
        click(400, 200); click(*s["tile"]); time.sleep(1.5)
        if "Enable shortcuts" not in names(): act("Try again"); time.sleep(1.5)
        act("Enable shortcuts"); time.sleep(2.5); key("alt", "a"); time.sleep(1.8); click(400, 200); time.sleep(.3); keys(); click(*s["tile"]); time.sleep(.4); ok("once it is back, the same panel gets access, without a restart", keys(), CTRL_L)
def crash():
    s = begin(); click(*s["tile"]); time.sleep(1.2); key("tab"); key("ret"); time.sleep(2.5); sh("systemctl --user restart plasma-xdg-desktop-portal-kde"); time.sleep(3); text_, buttons = window("Set up shortcuts"); shot(f"{OUT}/p10-portal-crash.png"); print("      " + str(text_))
    ok("Plasma's part crashes while it asks: the window says what to do", ((text_ or "").startswith("Keyboard access "), "ry again" in (text_ or ""), buttons[:2]), (True, True, ["Not now", "Try again"])); key("alt", "f4"); time.sleep(.8); request("allow"); click(400, 200); time.sleep(.3); keys(); click(*s["tile"]); time.sleep(.4); ok("and asking again works", keys(), CTRL_L)

parts = {"contract": contract, "states": states, "layouts": layouts_, "media": media, "denied": denied, "portal": portal_, "crash": crash}
__all__ = exports(parts)
if __name__ == "__main__": run(parts, sys.argv[1:])
