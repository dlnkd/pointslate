"""The P12 checks: first use, as a tester meets it (see drive.py). Usage: p12.py [first|again|support|window]...

"window" needs the plain build: a Flatpak that only has Wayland can't start where there is none.
"""
import sys

from p11 import *

EXPLAINS = "To press shortcuts for you, PointSlate needs your desktop's permission to use the keyboard."
NONE, STILL = "Nothing was sent: there is no keyboard access.", "  You can still edit and preview this slate."
OFFERS = "Your desktop doesn't offer keyboard access to apps. On KDE Plasma 6, that comes with the package xdg-desktop-portal-kde. Make sure that it is installed and up to date, log out and in again, and then try again." + STILL
NO_FLOATING = "PointSlate can't float above other windows on this desktop without taking their keyboard focus. So it can show what its buttons would do, but not do it.  It needs KDE Plasma 6 in a Wayland session." + STILL
CTRL_L = ["down Control_L", "down l", "up l", "up Control_L"]
count = 0

def keys():
    """Every key event that reached the receiver since the last call."""
    global count
    lines = sh("grep -a '^down\\|^up' ps/receiver.log").splitlines(); new = lines[count:]; count = len(lines); return new
def begin():
    global count
    fresh(); count = 0; return where()
def asked(): return len(log("^access requested"))
def explained(): return any(n.startswith(EXPLAINS) for n in names())

def first():
    """A tester's first minutes: a press explains, then the desktop asks, then the same panel works."""
    one_screen(); s = begin(); pid = sh("pgrep -x pointslate")
    ok("a first start finds out what the desktop can do, and asks for nothing", (log("^support"), portal("request"), portal("session"), log("^access")), (["support: yes"], 0, 0, [])); shot(f"{OUT}/p12-1-new.png")
    for tile in ("new", "play"):
        click(*s[tile]); time.sleep(1.2); shot(f"{OUT}/p12-2-setup.png"); ok(f"a press on {tile} explains first, in a window, and sends and asks nothing", (explained(), "Enable shortcuts" in names(), keys(), portal("request"), asked()), (True, True, [], 0, 0)); act("Not now"); time.sleep(.6); ok("Not now: gone, and nothing was asked", (explained(), asked()), (False, 0))
    click(*s["tile"]); time.sleep(1.2); key("tab"); key("ret"); time.sleep(2.5); ok("Enable shortcuts: then the desktop asks, once", (portal("request"), asked()), (1, 1)); key("alt", "a"); time.sleep(1.8); click(400, 200); time.sleep(.3)
    ok("allowed: the same panel in the same place, and nothing was sent by itself", (sh("pgrep -x pointslate"), where()["box"], "Set up shortcuts" in names(), keys()), (pid, s["box"], False, []))
    click(*s["tile"]); time.sleep(.4); ok("a tap sends the shortcut", (keys(), log("^tap")[-1].split(": ")[1]), (CTRL_L, "Sent Ctrl+L.")); shot(f"{OUT}/p12-3-sent.png")
def again_():
    """Finding PointSlate again, and quitting."""
    one_screen(); s = begin(); request("allow"); toggle(); sh(RUN); time.sleep(1); ok("hidden, and PointSlate started again: the panel is back", (where()["box"], "Save slate" in names()), (s["box"], False))
    menu(); ok("started once more: the editing window, and still one PointSlate", ("Save slate" in names(), sh("pgrep -x -c pointslate")), (True, "1")); key("alt", "q"); time.sleep(1.5); ok("Quit ends it, and its access", (sh("pgrep -x pointslate"), portal("session")), ("", 0))
    panel(); ok("a new start asks for nothing", (portal("request"), log("^access")), (0, [])); click(*s["tile"]); time.sleep(1.2); ok("and explains again at the first press", explained(), True)

def support():
    """The desktop can't give keyboard access when PointSlate starts."""
    one_screen(); restart = "systemctl --user daemon-reload; systemctl --user restart xdg-desktop-portal"
    cases = {"Plasma's part of the permission service doesn't start": ("systemctl --user mask --runtime --now plasma-xdg-desktop-portal-kde; systemctl --user restart xdg-desktop-portal", f"systemctl --user unmask --runtime plasma-xdg-desktop-portal-kde; systemctl --user start plasma-xdg-desktop-portal-kde; {restart}"),
             "there is no permission service at all": ("systemctl --user mask --runtime --now xdg-desktop-portal", "systemctl --user unmask --runtime xdg-desktop-portal; systemctl --user start xdg-desktop-portal")}
    for n, (name, (break_, mend)) in enumerate(cases.items()):
        sh("pkill -x pointslate; pkill -x receiver"); sh(break_); time.sleep(2)
        try:
            s = begin(); time.sleep(1.5); ok(f"{name}: found at the start", (log("^support"), asked()), (["support: no"], 0)); click(*s["tile"]); time.sleep(1.5); shot(f"{OUT}/p12-reason-{n}.png")
            ok("a press gives the reason and what to do, sends nothing, and offers no Enable", (OFFERS in names(), "Try again" in names(), "Enable shortcuts" in names(), asked(), keys()), (True, True, False, 0, []))
            act("Try again"); time.sleep(1.5); ok("Try again without a change: the same, and nothing was asked", (OFFERS in names(), asked()), (True, 0))
        finally: sh(mend); time.sleep(3)
        act("Try again"); time.sleep(1.5); ok("once the desktop can, Try again explains first and asks nothing yet", (explained(), "Enable shortcuts" in names(), portal("request"), asked()), (True, True, 0, 0))
        act("Enable shortcuts"); time.sleep(2.5); ok("then Enable asks", (portal("request"), asked()), (1, 1)); key("alt", "a"); time.sleep(1.8); click(400, 200); time.sleep(.3); keys(); click(*s["tile"]); time.sleep(.4)
        ok("and the same panel works, without a restart", (keys(), log("^support")[-1]), (CTRL_L, "support: yes"))

def window():
    """The panel can't float: no layer shell. Here that is X11, through Xwayland."""
    if "flatpak" in RUN: print("      skipped: this needs the plain build"); return
    # One layout: with a second one left over from another check, Alt with a letter doesn't reach this window's buttons.
    one_screen(); layouts("us"); sh(f"pkill -x pointslate; pkill -x receiver; sleep .5; rm -rf {STATE} {CONFIG}"); move(400, 200)
    x11 = f"env GDK_BACKEND=x11 $(systemctl --user show-environment | grep -E '^(DISPLAY|XAUTHORITY)=') {RUN}"
    start(x11, "$HOME/ps/panel.log"); time.sleep(4); box = seen(shot(f"{OUT}/p12-window.png")); ok("an ordinary window that says preview only, with the whole panel in it", ("PointSlate · Preview only" in names(), bool(box) and (box[2] - box[0], box[3] - box[1])), (True, FULL))
    click(box[0] + 81, box[1] + 62); time.sleep(1.2); all_ = names(); shot(f"{OUT}/p12-window-reason.png"); ok("a press gives the reason, with no way to ask", (NO_FLOATING in all_, "Close" in all_, "Try again" in all_ or "Enable shortcuts" in all_, asked()), (True, True, False, 0)); key("esc"); time.sleep(.6)
    sh(f"timeout 5 {x11}"); time.sleep(1.5); ok("a second start leaves one copy, and opens the editing window", (sh("pgrep -x -c pointslate"), "Save slate" in names()), ("1", True)); act("Button 3, Reopen tab, Ctrl+Shift+T"); act("Rose"); act("Save slate"); time.sleep(.8); act("Close"); time.sleep(.8)
    ok("editing works there", sh(f"grep -c rose {CONFIG}/panels.json"), "1"); quit_ = item(); ok("it has its tray icon too", bool(quit_), True)
    sh(f"timeout 5 {x11}"); time.sleep(1.5); act("Quit PointSlate"); time.sleep(1.2); ok("and Quit ends it", sh("pgrep -x pointslate"), "")

parts = {"first": first, "again": again_, "support": support, "window": window}
__all__ = exports(parts)
if __name__ == "__main__":
    try: run(parts, sys.argv[1:])
    finally: one_screen()
