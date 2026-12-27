"""The P12 checks: first use, as a tester meets it (see drive.py). Usage: p12.py [first|sizes|support|window]...

"window" needs the plain build: a Flatpak that only has Wayland can't start where there is none.
"""
import sys

from p11 import *

DOES = {"new": ("Ctrl+T", "opens a new tab"), "next": ("Ctrl+Tab", "switches to another tab"), "reopen": ("Ctrl+Shift+T", "reopens the last closed tab"), "find": ("Ctrl+F", "finds text on the page"), "tile": ("Ctrl+L", "goes to the address bar")}
MEDIA = "This would ask a media player to play or pause. Nothing was sent. To use it, press Enable."
PREVIEW, PAUSED = "Try the buttons. Nothing is sent to other apps.", "Click the window you want to control, then Arm."
ENABLE, ONLY = "Preview only. Enable shortcuts", "Preview only. Shortcuts can't be used here"
UNSUPPORTED = "Try the buttons. Shortcuts can't be used here: press Preview only to see why."
STILL = "  You can still edit and preview this panel."
OFFERS = "Your desktop doesn't offer keyboard access to apps. On KDE Plasma 6, that comes with the package xdg-desktop-portal-kde. Make sure that it is installed and up to date, log out and in again, and then try again." + STILL
NO_FLOATING = "PointSlate can't float above other windows on this desktop without taking their keyboard focus. So it can show what its buttons would do, but not do it.  It needs KDE Plasma 6 in a Wayland session." + STILL
CTRL_L = ["down Control_L", "down l", "up l", "up Control_L"]
TILE, GAP, HEAD = {"compact": (100, 72), "standard": (130, 92), "large": (164, 116)}, {"compact": 6, "standard": 6, "large": 8}, {"compact": 48, "standard": 48, "large": 56}
count = 0

def says(tile, enable=True):
    chord, does = DOES[tile]; return f"{chord} {does} in Firefox. Nothing was sent." + (" To use it, press Enable." if enable else "")
def keys():
    """Every key event that reached the receiver since the last call."""
    global count
    lines = sh("grep -a '^down\\|^up' ps/receiver.log").splitlines(); new = lines[count:]; count = len(lines); return new
def begin():
    global count
    fresh(); count = 0; return where()
def tile_at(box, size, n):
    """The middle of the nth tile of a panel of this size."""
    (w, h), gap = TILE[size], GAP[size]; return box[0] + 12 + (n % 3) * (w + gap) + w // 2, box[1] + 12 + HEAD[size] + gap + (n // 3) * (h + gap) + h // 2
def asked(): return len(log("access requested"))

def first():
    """A tester's first minutes: preview without permission, shortcuts later with the same panel, and a panel that is found again."""
    one_screen(); s = begin(); pid = sh("pgrep -x pointslate")
    ok("a first start finds out what the desktop can do, and asks for nothing", (log("^support"), portal("request"), portal("session"), log("access")), (["support: yes"], 0, 0, []))
    ok("it says that this is a preview, and that Enable goes on from there", (ENABLE in names(), PREVIEW in names()), (True, True)); shot(f"{OUT}/p12-1-preview.png")
    for tile in DOES:
        click(*s[tile]); time.sleep(.3); ok(f"preview, {tile}: the shortcut, and what Firefox does with it", (says(tile) in names(), keys()), (True, []))
    shot(f"{OUT}/p12-2-explained.png"); click(*s["play"]); time.sleep(.3); ok("preview, Play / pause: says what it would do", MEDIA in names(), True)
    ok("the panel kept its size, and still nothing was asked", (where()["box"], portal("request"), asked()), (s["box"], 0, 0))
    click(*s["status"]); time.sleep(1.2); shot(f"{OUT}/p12-3-setup.png")
    ok("Enable explains first, in a window", (any(n.startswith("To press shortcuts for you, PointSlate needs your desktop's permission to use the keyboard.") for n in names()), "Enable shortcuts" in names(), portal("request")), (True, True, 0))
    key("tab"); key("ret"); time.sleep(2.5); ok("then the desktop asks, once", (portal("request"), asked()), (1, 1)); key("alt", "a"); time.sleep(1.8); click(400, 200)
    ok("allowed: the same panel in the same place, paused, and it says what to do", (sh("pgrep -x pointslate"), where()["box"], PAUSED in names(), "Set up shortcuts" in names()), (pid, s["box"], True, False)); shot(f"{OUT}/p12-4-paused.png")
    click(*s["tile"]); time.sleep(.3); ok("not armed: a tap sends nothing", keys(), [])
    click(*s["status"]); time.sleep(.3); ok("arming sends nothing", (keys(), "Ready. Pause the panel" in names()), ([], True))
    click(*s["tile"]); time.sleep(.4); ok("a tap sends the shortcut, and the panel says that it was sent, no more", (keys(), "Sent Ctrl+L." in names()), (CTRL_L, True)); shot(f"{OUT}/p12-5-sent.png")
    collapse(s); sh(RUN); time.sleep(.8); ok("collapsed, and PointSlate started again: the panel is back", where()["box"], s["box"])
    sh(RUN); time.sleep(1.2); ok("started once more: the window that moves it, and still one PointSlate", ("Reset placement" in names(), sh("pgrep -x -c pointslate")), (True, "1"))
    key("alt", "q"); time.sleep(1.5); ok("Quit ends it, and its access", (sh("pgrep -x pointslate"), portal("session")), ("", 0))
    panel(); ok("a new start is a preview again, and asks for nothing", (ENABLE in names(), PREVIEW in names(), portal("request"), log("access")), (True, True, 0, []))

def sizes():
    """What preview says fits on the panel in every size."""
    one_screen(); begin()
    for size in SIZES:
        choose("Top left", size.capitalize()); box = expected("top-left", size, (1280, 800))
        for tile in ("reopen", "next", "tile"):
            click(*tile_at(box, size, NAMES.index(tile))); time.sleep(.3); ok(f"{size}: the words for {tile} are on the panel", says(tile) in names(), True); there("and it kept its size", "top-left", size, (1280, 800))
        shot(f"{OUT}/p12-{size}.png")

def support():
    """The desktop can't give keyboard access when PointSlate starts."""
    one_screen(); restart = "systemctl --user daemon-reload; systemctl --user restart xdg-desktop-portal"
    cases = {"Plasma's part of the permission service doesn't start": ("systemctl --user mask --runtime --now plasma-xdg-desktop-portal-kde; systemctl --user restart xdg-desktop-portal", f"systemctl --user unmask --runtime plasma-xdg-desktop-portal-kde; systemctl --user start plasma-xdg-desktop-portal-kde; {restart}"),
             "there is no permission service at all": ("systemctl --user mask --runtime --now xdg-desktop-portal", "systemctl --user unmask --runtime xdg-desktop-portal; systemctl --user start xdg-desktop-portal")}
    for n, (name, (break_, mend)) in enumerate(cases.items()):
        sh("pkill -x pointslate; pkill -x receiver"); sh(break_); time.sleep(2)
        try:
            s = begin(); time.sleep(1.5); shot(f"{OUT}/p12-unsupported-{n}.png")
            ok(f"{name}: found at the start, and the panel says so", (log("^support"), asked(), ONLY in names(), UNSUPPORTED in names()), (["support: no"], 0, True, True))
            click(*s["tile"]); time.sleep(.3); ok("preview goes on, and doesn't point to Enable", (says("tile", False) in names(), keys()), (True, []))
            click(*s["status"]); time.sleep(1.5); shot(f"{OUT}/p12-reason-{n}.png")
            ok("the status button gives the reason and what to do, and offers no Enable", (OFFERS in names(), "Try again" in names(), "Enable shortcuts" in names(), asked()), (True, True, False, 0))
            act("Try again"); time.sleep(1.5); ok("Try again without a change: the same, and nothing was asked", (OFFERS in names(), asked()), (True, 0))
            if n == 0:
                key("alt", "f4"); time.sleep(.6); choose("Top left", "Compact"); there("the smallest panel has room for these words", "top-left", "compact", (1280, 800)); box = expected("top-left", "compact", (1280, 800))
                click(*tile_at(box, "compact", 2)); time.sleep(.3); ok("and for what preview says", says("reopen", False) in names(), True); there("at the same size", "top-left", "compact", (1280, 800)); shot(f"{OUT}/p12-unsupported-compact.png")
                choose("Reset placement"); click(*where()["status"]); time.sleep(1.5)
        finally: sh(mend); time.sleep(3)
        act("Try again"); time.sleep(1.5); ok("once the desktop can, Try again explains first and asks nothing yet", (any(n.startswith("To press shortcuts for you") for n in names()), "Enable shortcuts" in names(), portal("request"), asked()), (True, True, 0, 0))
        act("Enable shortcuts"); time.sleep(2.5); ok("then Enable asks", (portal("request"), asked()), (1, 1)); key("alt", "a"); time.sleep(1.8); click(400, 200)
        ok("and the same panel gets access, without a restart", (PAUSED in names(), log("^support")[-1], "Paused. Arm the panel" in names()), (True, "support: yes", True))

def window():
    """The panel can't float: no layer shell. Here that is X11, through Xwayland."""
    if "flatpak" in RUN: print("      skipped: this needs the plain build"); return
    # One layout: with a second one left over from another check, Alt with a letter doesn't reach this window's buttons.
    one_screen(); layouts("us"); sh(f"pkill -x pointslate; pkill -x receiver; sleep .5; rm -rf {STATE} {CONFIG}"); move(400, 200)
    x11 = "env GDK_BACKEND=x11 $(systemctl --user show-environment | grep -E '^(DISPLAY|XAUTHORITY)=') $HOME/ps/pointslate"
    start(x11, "$HOME/ps/panel.log"); time.sleep(4); all_ = names()
    ok("an ordinary window that says preview only", ("PointSlate · Preview only" in all_, ONLY in all_, UNSUPPORTED in all_), (True, True, True)); box = seen(shot(f"{OUT}/p12-window.png"))
    ok("with the whole panel in it", bool(box) and (box[2] - box[0], box[3] - box[1]), SIZES["standard"])
    click(*tile_at(box, "standard", 4)); time.sleep(.4); ok("preview works there", says("tile", False) in names(), True)
    act(ONLY); time.sleep(1.2); all_ = names(); shot(f"{OUT}/p12-window-reason.png")
    ok("the status button gives the reason, with no way to ask", (NO_FLOATING in all_, "Close" in all_, "Try again" in all_ or "Enable shortcuts" in all_, asked(), log("^support")), (True, True, False, 0, []))
    key("alt", "f4"); time.sleep(.6); act("Edit this panel"); time.sleep(1.2); all_ = names()
    ok("Edit works there", "Save slate" in all_, True); key("alt", "c"); time.sleep(.6); act("Panel settings"); time.sleep(1.2); all_ = names()
    ok("and the grip's window has Collapse and Quit, without placement", ("Collapse" in all_, "Quit PointSlate" in all_, "Reset placement" in all_ or "Top left" in all_), (True, True, False))
    sh(f"timeout 5 {x11}"); ok("a second start leaves one copy", sh("pgrep -x -c pointslate"), "1")
    # Its Edit window is still open, and the panel's window has the keyboard after that second start.
    key("alt", "f4"); time.sleep(1.2); ok("closing the panel's window ends PointSlate, with its other window", sh("pgrep -x pointslate"), "")
    sh(f"mkdir -p {STATE}; echo '{json.dumps({'version': 1, 'corner': 'top-left', 'size': 'compact', 'shown': 'handle', 'screen': ''})}' > {STATE}/placement.json"); start(x11, "$HOME/ps/panel.log"); time.sleep(4)
    ok("a start there keeps a saved placement as it is, here a collapsed panel", (saved()["corner"], saved()["size"], saved()["shown"], "Edit this panel" in names()), ("top-left", "compact", "handle", False))
    act("Show the panel"); ok("until the user changes it", (saved()["shown"], "Edit this panel" in names()), ("panel", True))
    act("Panel settings"); time.sleep(1.2); act("Quit PointSlate"); time.sleep(1.2); ok("and Quit ends it", sh("pgrep -x pointslate"), "")

parts = {"first": first, "sizes": sizes, "support": support, "window": window}
__all__ = exports(parts)
if __name__ == "__main__":
    try: run(parts, sys.argv[1:])
    finally: one_screen()
