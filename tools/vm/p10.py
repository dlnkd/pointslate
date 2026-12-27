"""The P10 checks: the Browser panel, its states, and the way back from a missing permission (see drive.py). Usage: p10.py [contract|states|layouts|media|denied|portal]...

It reads the panel as a screen reader does, and the colors from the screen.
"""
import sys

from drive import *

SPEC = os.path.join(os.path.dirname(__file__), "../../docs/kit/spec/examples/valid-browser.json")
SWATCHES = {"mint": "9ceacd", "sky": "b3d9fe", "lilac": "cdc3ff", "amber": "ffd28d", "rose": "ffbebc", "slate": "32445c"}
PREVIEW, OFF, ENDED = "Try the buttons. Nothing is sent to other apps.", "Keyboard access is off. Press Enable to ask for it again.", "Keyboard access has ended. Press Enable to ask for it again."
PAUSED, READY = "Click the window you want to control, then Arm.", "Goes to the window you clicked last."
CTRL_L, CTRL_TAB = ["down Control_L", "down l", "up l", "up Control_L"], ["down Control_L", "down Tab", "up Tab", "up Control_L"]
TILES = ["New tab, Ctrl+T", "Next tab, Ctrl+Tab", "Reopen tab, Ctrl+Shift+T", "Find, Ctrl+F", "Address, Ctrl+L", "Play / pause, No player"]
seen = 0
def keys():
    global seen
    lines = sh("grep -a '^down\\|^up' ps/receiver.log").splitlines(); new = lines[seen:]; seen = len(lines); return new
def begin(names="us"):
    global seen
    layouts(names); fresh(); seen = 0; return where()
def read():
    """The panel as a screen reader has it: its status, its six tiles and whether they can be used, and the line at the bottom."""
    nodes = tree(); buttons = [(name, usable) for role, usable, name in nodes if role == "button"]; first = next(i for i, b in enumerate(buttons) if "Ctrl" in b[0] or "layout" in b[0])
    window = [n for n in nodes if n[0] in WINDOWS].index(("frame", True, "PointSlate")); starts = [i for i, n in enumerate(nodes) if n[0] in WINDOWS] + [len(nodes)]
    note = [name for role, _, name in nodes[starts[window]:starts[window + 1]] if role == "label"][-1]
    return {"status": buttons[first - 2], "tiles": [b[0] for b in buttons[first:first + 6]], "usable": [b[1] for b in buttons[first:first + 6]], "note": note}
def window(title):
    """The text in one of the ordinary windows, and the names of its buttons."""
    nodes = tree(); at = [i for i, n in enumerate(nodes) if n[0] in WINDOWS] + [len(nodes)]
    for a, b in zip(at, at[1:]):
        if nodes[a][2] == title: return next(n[2] for n in nodes[a:b] if n[0] == "label"), [n[2] for n in nodes[a:b] if n[0] == "button"]
def corner(s, tile, png):
    """The color inside a tile, near its top left, and that of the gap to its left."""
    im = Image.open(png).convert("RGB"); x, y = s["box"][0] + 12 + 136 * (NAMES.index(tile) % 3), s[tile][1]; return "%02x%02x%02x" % im.getpixel((x + 12, y - 36)), "%02x%02x%02x" % im.getpixel((x - 2, y))
def crop(s, name):
    l, t, r, b = s["box"]; Image.open(shot(f"{OUT}/p10-{name}.png")).crop((l - 8, t - 8, r + 8, b + 8)).save(f"{OUT}/p10-{name}.png"); return f"{OUT}/p10-{name}.png"

def contract():
    s = begin(); file = json.load(open(SPEC)); p = read(); png = shot(f"{OUT}/p10-contract.png")
    want = [f"{b['label']}, {'+'.join(b['action']['keys']) if b['action']['type'] == 'chord' else 'No player'}" for b in file["buttons"]]
    ok("six tiles, with the labels and actions of the kit's example, in its order", (p["tiles"], [b["slot"] for b in file["buttons"]]), (want, list(range(6)))); ok("the panel shows its name", ("label", True, file["name"]) in tree(), True)
    ok("five of them have the colors of the spec", [corner(s, tile, png)[0] for tile in NAMES[:5]], [SWATCHES[b["color"]] for b in file["buttons"][:5]])
    ok("Play / pause can't be used yet, and shows that in words and with the dark background", (p["usable"], corner(s, "play", png)[0]), ([True] * 5 + [False], "18263b")); ok("no permission yet: Enable is on the panel", (p["status"], p["note"]), (("Preview only. Enable shortcuts", True), PREVIEW))

def states():
    s = begin(); size = s["box"]; crop(s, "1-preview")
    click(*s["tile"]); time.sleep(.3); ok("preview: a tap explains itself, and how to use it for real", (read()["note"], keys()), ("Ctrl+L goes to the address bar in Firefox. Nothing was sent. To use it, press Enable.", []))
    request("allow"); click(400, 200); keys(); move(500, 300); p = read(); png = crop(s, "2-paused"); ok("paused: said in words, and no tile can be used", (p["status"], p["note"], p["usable"], p["tiles"]), (("Paused. Arm the panel", True), PAUSED, [False] * 6, TILES))
    ok("and Play / pause looks as before", [corner(s, "play", shot(f"{OUT}/box.png"))[0]], ["18263b"])
    click(*s["status"]); time.sleep(.3); move(500, 300); p = read(); crop(s, "3-ready"); ok("ready: five tiles can be used", (p["status"], p["note"], p["usable"], p["tiles"]), (("Ready. Pause the panel", True), READY, [True] * 5 + [False], TILES))
    for tile in NAMES:
        move(s[tile][0] + 1, s[tile][1]); time.sleep(.1); move(*s[tile]); time.sleep(.1); button(True); time.sleep(.3); ring = corner(s, tile, shot(f"{OUT}/box.png"))[1]
        if tile == "reopen": crop(s, "4-pressed")
        move(400, 200); time.sleep(.2); left = corner(s, tile, shot(f"{OUT}/box.png"))[1]; button(False); time.sleep(.1); ok(f"pressing {tile} puts a white ring around it, which goes when the pointer leaves", (ring, left), ("ffffff", "18263b"))
    ok("none of that sent anything", keys(), []); click(*s["tile"]); time.sleep(.4); move(500, 300); ok("a tap is confirmed in words", (read()["note"], keys()), ("Sent Ctrl+L.", CTRL_L)); crop(s, "5-sent")
    click(*s["edit"]); time.sleep(1.2); all_ = [n for _, _, n in tree()]; crop(s, "6-editing")
    ok("editing: the panel makes room, its grip leads back to the editor, and no tile is there to press", ("Show the editor" in all_, "Ready. Pause the panel" in all_, "Address, Ctrl+L" in all_, "Save slate" in all_), (True, False, False, True)); key("alt", "f4"); time.sleep(.8)
    ok("the panel kept its size all the time", where()["box"], size)

def layouts_():
    s = begin("us,us(dvorak),ru"); request("allow"); click(400, 200); click(*s["status"]); time.sleep(.3); layout(2); p = read(); crop(s, "7-blocked")
    ok("Russian: the four letter tiles are blocked and say so, Next tab isn't", (p["tiles"], p["usable"]), ([f"{n}, Not on this layout" if n not in ("Next tab", "Play / pause") else t for t in TILES for n in [t.split(",")[0]]], [False, True, False, False, False, False]))
    keys(); click(*s["tile"]); time.sleep(.3); ok("a tap there says why, and sends nothing", (read()["note"], keys()), ("The Russian layout has no key for it. Nothing was sent.", [])); click(*s["next"]); time.sleep(.4); ok("Next tab still works", keys(), CTRL_TAB)
    click(*s["status"]); time.sleep(.3); move(500, 300); png = crop(s, "7-blocked-paused") and shot(f"{OUT}/box.png"); ok("paused: the blocked tiles look as before", ([corner(s, t, png)[0] for t in NAMES], read()["usable"]), (["18263b", "7d98b2"] + ["18263b"] * 4, [False] * 6)); click(*s["status"]); time.sleep(.3)
    layout(0); ok("back on US: all as before", (read()["tiles"], read()["usable"]), (TILES, [True] * 5 + [False]))

def media():
    s = begin(); click(*s["play"]); time.sleep(.3); why = "No media player is open. Open one, then tap again. Nothing was sent."; ok("preview: Play / pause says what it would do", read()["note"], "This would ask a media player to play or pause. Nothing was sent. To use it, press Enable.")
    request("allow"); click(400, 200); click(*s["status"]); time.sleep(.3); keys()
    for _ in range(5): click(*s["play"]); click(*s["tile"]); time.sleep(.1)
    time.sleep(.4); ok("ready, with no media player open: five taps on it send nothing, and don't hold up the next tile", keys(), CTRL_L * 5); click(*s["play"]); time.sleep(.3); ok("and it says why", (read()["note"], read()["status"][0]), (why, "Ready. Pause the panel"))

def denied():
    s = begin(); request("deny"); text_, buttons = window("Set up shortcuts"); shot(f"{OUT}/p10-denied.png")
    ok("denied: the window says what is wrong and what to do", (text_, buttons[:2]), ("Keyboard access is off. To use the shortcuts, try again and allow it when your desktop asks.  You can still edit and preview this panel.", ["Not now", "Try again"]))
    key("alt", "f4"); time.sleep(.8); move(500, 300); p = read(); crop(s, "8-denied"); ok("after closing it, the panel still says so", (p["status"][0], p["note"], p["usable"]), ("Preview only. Enable shortcuts", OFF, [True] * 5 + [False]))
    keys(); click(*s["tile"]); time.sleep(.3); ok("preview goes on", (read()["note"], keys()), ("Ctrl+L goes to the address bar in Firefox. Nothing was sent. To use it, press Enable.", []))
    click(*s["status"]); time.sleep(1.2); key("tab"); key("ret"); time.sleep(2.5); key("alt", "d"); time.sleep(1.8); key("tab"); key("tab"); key("ret"); time.sleep(2.5); again = portal("request"); key("alt", "a"); time.sleep(1.8)
    ok("denied again, then Try again and Allow: there is access", (again, read()["note"]), (1, PAUSED)); click(400, 200); click(*s["status"]); time.sleep(.3); keys(); click(*s["tile"]); time.sleep(.4); ok("and it works", keys(), CTRL_L)
    end_access(); time.sleep(.5); move(500, 300); p = read(); crop(s, "9-ended"); ok("access ended from Plasma's tray: the panel says so, and how to get it back", (p["status"][0], p["note"]), ("Preview only. Enable shortcuts", ENDED))
    request("allow"); click(400, 200); ok("allowed again", read()["note"], PAUSED); click(*s["edit"]); time.sleep(1.2); end_access(); key("alt", "f4"); time.sleep(.8); ok("the same when it ends while the editor is open", (portal("session"), read()["note"]), (0, ENDED))

def portal_():
    """The desktop's permission service is missing, in three ways."""
    unit = "$XDG_RUNTIME_DIR/systemd/user/xdg-desktop-portal.service.d"; restart = "systemctl --user daemon-reload; systemctl --user restart xdg-desktop-portal"
    offers = "Your desktop doesn't offer keyboard access to apps. On KDE Plasma 6, that comes with the package xdg-desktop-portal-kde. Make sure that it is installed and up to date, log out and in again, and then try again.  You can still edit and preview this panel."
    cases = {"Plasma's part isn't installed": (f"mkdir -p {unit} ps/none; printf '[Service]\\nEnvironment=XDG_DESKTOP_PORTAL_DIR=%s\\n' $HOME/ps/none > {unit}/none.conf; {restart}", f"rm -r {unit} ps/none; {restart}"),
             "Plasma's part doesn't start": ("systemctl --user mask --runtime --now plasma-xdg-desktop-portal-kde; systemctl --user restart xdg-desktop-portal", f"systemctl --user unmask --runtime plasma-xdg-desktop-portal-kde; systemctl --user start plasma-xdg-desktop-portal-kde; {restart}"),
             "there is no service at all": ("systemctl --user mask --runtime --now xdg-desktop-portal", "systemctl --user unmask --runtime xdg-desktop-portal; systemctl --user start xdg-desktop-portal")}
    for n, (name, (break_, mend)) in enumerate(cases.items()):
        s = begin(); sh(break_); time.sleep(2)
        try:
            click(*s["status"]); time.sleep(1.2); key("tab"); key("ret"); time.sleep(4); text_, buttons = window("Set up shortcuts"); shot(f"{OUT}/p10-portal-{n}.png")
            ok(f"{name}: the window says what to do", (text_, buttons[:2]), (offers, ["Not now", "Try again"]))
            key("alt", "f4"); time.sleep(.8); click(*s["tile"]); time.sleep(.3); ok("preview goes on, and no longer points to Enable", read()["note"], "Ctrl+L goes to the address bar in Firefox. Nothing was sent.")
        finally: sh(mend); time.sleep(3)
        click(400, 200); request("allow"); ok("once it is back, the same panel gets access, without a restart", read()["note"], PAUSED)
    s = begin(); click(*s["status"]); time.sleep(1.2); key("tab"); key("ret"); time.sleep(2.5); sh("systemctl --user restart plasma-xdg-desktop-portal-kde"); time.sleep(3); text_, buttons = window("Set up shortcuts"); shot(f"{OUT}/p10-portal-crash.png"); print("      " + text_)
    ok("Plasma's part crashes while it asks: the window says what to do", (text_.startswith("Keyboard access "), "ry again" in text_, buttons[:2]), (True, True, ["Not now", "Try again"])); key("alt", "f4"); time.sleep(.8); request("allow"); ok("and asking again works", read()["note"], PAUSED)

parts = {"contract": contract, "states": states, "layouts": layouts_, "media": media, "denied": denied, "portal": portal_}
__all__ = exports(parts)
if __name__ == "__main__": run(parts, sys.argv[1:])
