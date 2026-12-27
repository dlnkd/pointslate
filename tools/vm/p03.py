"""The P03 checks: permission and one shortcut (see drive.py). Build with --release first. Usage: p03.py [part]..."""
import sys

from drive import *

def keys():
    """Every key event that reached the receiver since the last call."""
    global seen
    lines = sh("grep -a '^down\\|^up' ps/receiver.log").splitlines(); new = lines[seen:]; seen = len(lines); return new
CTRL_L = ["down Control_L", "down l", "up l", "up Control_L"]
NONE = "tap 1 by=Mouse: Nothing was sent: there is no keyboard access."
seen = 0
def begin():
    global seen
    fresh(); seen = 0; s = where(); click(400, 200); time.sleep(.3); return s
def losses(): return recv()["losses"]

def covered():
    """Plasma's question and the setup window must be in front of the panel."""
    s = begin(); l, t, r, b = s["box"]; panel_at = lambda f: Image.open(f).convert("RGB").getpixel((l + 6, t + 60)) == (0x18, 0x26, 0x3b)
    ok("the panel is in front of other windows", panel_at(f"{OUT}/box.png"), True); click(*s["tile"]); time.sleep(1.2); shot(f"{OUT}/cover1.png"); ok("but not while the setup window is open", panel_at(f"{OUT}/cover1.png"), False)
    key("tab"); key("ret"); time.sleep(2.5); shot(f"{OUT}/cover2.png"); ok("nor while Plasma asks", panel_at(f"{OUT}/cover2.png"), False); key("alt", "d"); time.sleep(1.8); key("alt", "f4"); time.sleep(.8)
    ok("after refusing and closing the window it is back in front", where()["box"], s["box"]); request("allow"); ok("and after allowing", where()["box"], s["box"])

def permission():
    s = begin(); ok("a new start has no access and has asked for nothing", (portal("request"), portal("session"), log("^access")), (0, 0, []))
    click(*s["tile"]); time.sleep(1.2); ok("a tap sends nothing and opens the window that explains it, and the desktop isn't asked yet", (log("^tap"), keys(), "Enable shortcuts" in names(), portal("request")), ([NONE], [], True, 0)); key("esc"); time.sleep(.6); keys(); click(400, 200)
    for answer in ("deny", "close"):
        request(answer); ok(f"{answer}: refused, and the session is gone", (log("^access")[-1], portal("session")), ("access refused: Denied", 0))
        key("alt", "f4"); time.sleep(.6); click(400, 200); time.sleep(.2); keys(); click(*s["tile"]); time.sleep(1); ok(f"{answer}: a tap only explains again", ("Nothing was sent" in log("^tap")[-1], keys(), "Enable shortcuts" in names()), (True, [], True)); key("esc"); time.sleep(.6); keys()
    time.sleep(3); ok("it asked once each time, and not again by itself", (len(log("^access requested")), portal("request")), (2, 0))
    request("allow"); ok("allow: keyboard only", (log("granted: ")[-1], log("^access")[-1], portal("session")), ("granted: DeviceType(1)", "access granted", 1))
    click(400, 200); time.sleep(.3); ok("the tap that asked isn't made up for", keys(), []); click(*s["tile"]); time.sleep(.4); ok("one tap, one Ctrl+L", keys(), CTRL_L)
def allowed():
    s = begin(); request("allow"); click(400, 200); time.sleep(.3); keys(); return s
def exact():
    s = allowed(); T = s["tile"]; l0 = losses()
    for hold in [.05]*17 + [.62]*5 + [2.0]*3: click(*T, hold=hold)
    time.sleep(.5); ok("25 taps, some held for 620 ms and 2 s: 25 exact Ctrl+L", keys(), CTRL_L*25)
    move(*T)
    # Not faster: libinput drops clicks that come within about 25 ms of each other, as worn switches do.
    for _ in range(20): button(True); button(False); time.sleep(.05)
    time.sleep(.6); ok("20 quick taps, about 12 a second: 20 exact Ctrl+L", keys(), CTRL_L*20)
    l, t, r, b = s["box"]
    for _ in range(5): move(*T); button(True); time.sleep(.05); move(l-100, t-50); time.sleep(.05); move(*T); time.sleep(.05); button(False)
    time.sleep(.3); ok("5 drags out and back: nothing", keys(), [])
    text("a"); time.sleep(.3); ok("a letter typed afterwards is a plain letter", keys(), ["down a", "up a"])
    ok("times the receiver lost the focus", losses()-l0, 0)
def held():
    s = allowed(); hold = lambda code, down: send({"type": "key", "data": {"key": {"type": "qcode", "data": code}, "down": down}})
    for code in ("shift", "alt"):
        hold(code, True); time.sleep(.2); n = len(keys()); click(*s["tile"]); time.sleep(.3)
        ok(f"{code} held on the real keyboard: nothing is sent", ([k for k in keys() if not k.endswith(("Shift_L", "Alt_L"))], log("^tap")[-1].split(": ")[1]), ([], "Let go of the keyboard first. Nothing was sent."))
        hold(code, False); time.sleep(.2); keys(); click(400, 200); click(*s["tile"]); time.sleep(.3); ok(f"{code} released: it works again", keys(), CTRL_L)
def revoke():
    s = allowed(); click(*s["tile"]); time.sleep(.3); ok("before", keys(), CTRL_L)
    end_access()
    ok("End in Plasma's tray: access is lost", (log("keyboard")[-1], portal("session")), ("keyboard: Lost", 0)); shot(f"{OUT}/revoked.png")
    ok("and the panel says so", says(), "Keyboard access has ended. The next press on the slate asks for it again.")
    click(400, 200); click(*s["tile"]); time.sleep(1); ok("a tap only explains", ("Nothing was sent" in log("^tap")[-1], keys(), len(log("^access requested"))), (True, [], 1)); key("esc"); time.sleep(.6); keys()
    request("allow"); click(400, 200); click(*s["tile"]); time.sleep(.4); ok("allowed again: one Ctrl+L", keys(), CTRL_L)
    sh("systemctl --user restart plasma-xdg-desktop-portal-kde"); time.sleep(2.5); ok("the portal's backend restarts: access is lost", (len(log("keyboard: Lost")), log("keyboard")[-1]), (2, "keyboard: Lost"))
    click(400, 200); click(*s["tile"]); time.sleep(.3); ok("a tap only explains", keys(), [])
def quit():
    s = allowed(); quit_app(s)
    ok("Quit in the editing window ends PointSlate and its access", (sh("pgrep -x pointslate"), portal("session")), ("", 0))
    panel(); s = where(); click(400, 200); click(*s["tile"]); time.sleep(1); ok("a new start has no access", (log("^access"), log("^tap"), keys()), ([], [NONE], [])); key("esc"); time.sleep(.6); keys()
    request("allow"); sh("pkill -9 -x pointslate"); time.sleep(1); ok("a crash ends the access too", portal("session"), 0)
def firefox():
    page = "<title>t</title><textarea autofocus style='width:98vw;height:80vh;font:28px monospace'></textarea><script>t=document.querySelector('textarea');t.focus();t.oninput=()=>fetch('/page-'+t.value);t.onblur=()=>fetch('/left')</script>"
    import base64
    sh("pkill -x pointslate; pkill -x receiver; pkill firefox; rm -rf ps/web ps/ffprofile; mkdir -p ps/web ps/ffprofile; echo " + base64.b64encode(page.encode()).decode() + " | base64 -d > ps/web/index.html; "
       "printf 'user_pref(\"browser.aboutwelcome.enabled\",false);user_pref(\"datareporting.policy.dataSubmissionEnabled\",false);user_pref(\"termsofuse.bypassNotification\",true);' > ps/ffprofile/user.js")
    start("python3 -m http.server 8099 --bind 127.0.0.1 --directory $HOME/ps/web", "$HOME/ps/web.log"); start("firefox --no-remote --profile $HOME/ps/ffprofile http://127.0.0.1:8099/", "/dev/null"); time.sleep(12)
    asked = lambda: [l.split()[6] for l in sh("grep -a 'GET /' ps/web.log").splitlines() if "GET /page" in l or "GET /left" in l]
    panel(); s = where(); request("allow"); click(400, 400); time.sleep(.4)
    key("x"); time.sleep(.4); before = asked(); ok("Firefox: a letter goes into the page", before[-1], "/page-x")
    click(*s["tile"]); time.sleep(.5); text("hello"); time.sleep(.6); shot(f"{OUT}/firefox-l.png")
    ok("Firefox: after one tap the page lost the caret, and typing went elsewhere", asked()[len(before):], ["/left"])
    sh("pkill firefox; pkill -f 'http.server 8099'; rm -rf ps/ffprofile ps/web")

parts = {"covered": covered, "permission": permission, "exact": exact, "held": held, "revoke": revoke, "quit": quit, "firefox": firefox}
if __name__ == "__main__":
    run(parts, sys.argv[1:])
