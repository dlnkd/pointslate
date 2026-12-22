"""T01 to T04 of the kit's release tests, as far as a VM allows (see drive.py). Usage: p04.py [t01|t02|t03|t04]...

For T03, install PointSlate freshly first. Both kinds of input are simulated, so this can't replace a real touchscreen.
"""
import base64, sys

from drive import *

SERVER = '''
import http.server
HOME = b"""<title>Home</title><textarea autofocus style='width:96vw;height:85vh;font:28px sans-serif'></textarea><script>
t=document.querySelector('textarea');ev=n=>fetch('/ev/'+n);t.focus();t.onblur=()=>ev('left');t.oninput=()=>ev('typed');
onkeydown=e=>{if(!['Control','Shift'].includes(e.key))ev('key-'+(e.ctrlKey?'ctrl-':'')+(e.shiftKey?'shift-':'')+e.key.toLowerCase()+(e.repeat?'-repeat':''))}</script>"""
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200); self.send_header("Content-Type", "text/html"); self.send_header("Cache-Control", "no-store"); self.end_headers()
        name = self.path.strip("/")
        self.wfile.write(HOME if not name else f"<title>{name}</title><h1>{name}</h1><script>fetch('/ev/open-{name}-'+document.visibilityState)</script>".encode())
    def log_message(self, *a):
        if self.path.startswith("/ev/"): print(self.path[4:], flush=True)
http.server.ThreadingHTTPServer(("127.0.0.1", 8099), H).serve_forever()
'''
URL = "http://127.0.0.1:8099/"
PAGE = (400, 400)
seen = 0
def new(file, pattern):
    """The lines that appeared in a log since the last call."""
    global seen
    lines = [l for l in sh(f"cat {file}").splitlines() if re.match(pattern, l)]; fresh_ones = lines[seen:]; seen = len(lines); return fresh_ones
def events(): return new("ps/web.log", "left|typed|key-|open-")
def keys(): return new("ps/receiver.log", "down |up ")
def chord(*names): return [f"down {n}" for n in names] + [f"up {n}" for n in reversed(names)]
CTRL_L, CTRL_SHIFT_T = chord("Control_L", "l"), chord("Control_L", "Shift_L", "T")

def arm(s):
    request("allow"); click(*PAGE); time.sleep(.3); click(*s["status"]); time.sleep(.3)

def close():
    # In calls of their own: pkill -f also matches the shell that runs it, if that mentions the same name.
    sh("pkill -x pointslate; pkill -x receiver; pkill firefox"); sh("pkill -f 'server[.]py'"); time.sleep(.5)

def t01():
    global seen
    close(); sh("rm -rf ps/ffprofile; mkdir -p ps/ffprofile; echo " + base64.b64encode(SERVER.encode()).decode() + " | base64 -d > ps/server.py; "
       "printf 'user_pref(\"browser.aboutwelcome.enabled\",false);user_pref(\"datareporting.policy.dataSubmissionEnabled\",false);user_pref(\"termsofuse.bypassNotification\",true);user_pref(\"browser.search.suggest.enabled\",false);' > ps/ffprofile/user.js")
    start("python3 ps/server.py", "$HOME/ps/web.log"); start(f"firefox --no-remote --profile $HOME/ps/ffprofile {URL}", "/dev/null"); time.sleep(12)
    plug(); seen = 0; panel(); s = where(); arm(s)
    def address(press, act, times):
        good = 0
        for n in range(times):
            press(PAGE); time.sleep(.25); sh("wl-copy nothing > /dev/null 2>&1"); events()
            act(); time.sleep(.35); key("ctrl", "c"); time.sleep(.2)
            # The page reports these two in separate requests, which may overtake each other.
            got = (sorted(events()), sh("wl-paste -n")); right = got == (["key-ctrl-l", "left"], URL); good += right
            if not right: print("      trial", n, got)
        return good
    def reopen(act, times, first):
        good = 0
        for n in range(first, first + times):
            key("ctrl", "t"); time.sleep(.5); text(f"127.0.0.1:8099/sample-{n}\n"); time.sleep(1.2); opened = [e for e in events() if e.startswith("open-")]
            key("ctrl", "w"); time.sleep(.7); events()
            act(); time.sleep(1.5); got = [e for e in events() if not e.startswith("key-")]
            right = opened == [f"open-sample-{n}-visible"] == got or (opened, got) == ([f"open-sample-{n}-visible"], [f"open-sample-{n}-visible", "left"]) or sorted(got) == sorted([f"open-sample-{n}-visible", "left"])
            good += right
            if not right: print("      trial", n, opened, got)
            key("ctrl", "w"); time.sleep(.6)
        return good
    mouse, finger_ = (lambda p: click(*p)), tap
    ok("real key presses, for comparison: 5 of 5 Ctrl+L select the address bar", address(mouse, lambda: key("ctrl", "l"), 5), 5)
    ok("real key presses, for comparison: 5 of 5 Ctrl+Shift+T reopen the tab", reopen(lambda: key("ctrl", "shift", "t"), 5, 10), 5)
    if not all(res[-2:]): print("      the test itself doesn't work, so the rest would mean nothing"); shot(f"{OUT}/t01.png"); return
    for name, press, first in (("mouse", mouse, 20), ("touch", finger_, 30)):
        ok(f"{name}: 25 of 25 Ctrl+L select the address bar, once each", address(press, lambda: press(s["tile"]), 25), 25)
        ok(f"{name}: 5 of 5 Reopen tab bring back exactly the closed tab", reopen(lambda: press(s["reopen"]), 5, first), 5)
    shot(f"{OUT}/t01.png"); print("     ", len(log("^tap.*Sent")), "taps sent;", len(log("^tap")) - len(log("^tap.*Sent")), "not sent")
    close()

def t02():
    global seen
    plug(); fresh(); seen = 0; s = where(); arm(s); base = recv(); A, R = s["tile"], s["reopen"]; l, t, r, b = s["box"]; keys()
    holds = [.05]*17 + [.62]*5 + [2.0]*3
    for name, press in (("mouse", lambda p, hold=.05: click(*p, hold=hold)), ("touch", tap)):
        for hold in holds: press(A, hold)
        time.sleep(.5); ok(f"{name}: 25 taps on Address, 17 short, five 620 ms, three 2 s: 25 exact chords", keys(), CTRL_L*25)
        for hold in (.05, .05, .05, .62, 2.0): press(R, hold)
        time.sleep(.5); ok(f"{name}: 5 taps on Reopen tab: 5 exact chords", keys(), CTRL_SHIFT_T*5)
        press(A); press(R); press(A); time.sleep(.5); ok(f"{name}: Address, Reopen tab, Address: in that order", keys(), CTRL_L + CTRL_SHIFT_T + CTRL_L)
    for a, b_ in ((A, R), (R, A)):
        for _ in range(5):
            move(*a); button(True); time.sleep(.05); move(*b_); time.sleep(.05); button(False); time.sleep(.05)
            finger("begin", 0, *a); time.sleep(.05); finger("move", 0, *b_); time.sleep(.05); finger("end", 0); time.sleep(.05)
    time.sleep(.3); ok("cancels: 10 mouse and 10 touch slides from one tile to the other: nothing", keys(), [])
    for order in ((0, 1), (1, 0)):
        finger("begin", 0, *A); time.sleep(.05); finger("begin", 1, *R); time.sleep(.05)
        for slot in order: finger("end", slot); time.sleep(.05)
    time.sleep(.3); ok("cancels: a finger on each tile: nothing", keys(), [])
    key("ctrl", "l"); key("ctrl", "shift", "t"); time.sleep(.3); ok("real key presses look exactly the same to the app", keys(), CTRL_L + CTRL_SHIFT_T)
    text("ab"); time.sleep(.3); ok("no key is stuck: letters typed afterwards are plain", keys(), chord("a") + chord("b"))
    ok("times the receiver lost (focus, caret)", (recv()["losses"]-base["losses"], recv()["caret_off"]-base["caret_off"]), (0, 0))

def t03():
    global seen
    print("      data from an earlier run:", sh("find ~/.var/app/com.dlnkd.PointSlate ~/.config/pointslate -type f 2>/dev/null | wc -l"), "files")
    fresh(); seen = 0; s = where(); tries = lambda: len(log("access requested"))
    for tile in ("tile", "reopen"): click(*s[tile]); time.sleep(.2)
    ok("preview works without access", (tries(), [line.split(": ")[1] for line in log("^tap")], keys()), (0, ["Ctrl+L goes to the address bar in Firefox. Nothing was sent. To use it, press Enable.", "Ctrl+Shift+T reopens the last closed tab in Firefox. Nothing was sent. To use it, press Enable."], []))
    request("deny"); ok("deny", (log("access")[-1], tries(), portal("session")), ("access refused: Denied", 1, 0)); shot(f"{OUT}/t03-denied.png")
    key("alt", "f4"); time.sleep(.5); click(*s["status"]); time.sleep(1.2); key("ret"); time.sleep(.8)
    ok("cancel setup with Not now: nothing is asked", (tries(), portal("request")), (1, 0))
    click(400, 200); time.sleep(.2); keys(); click(*s["tile"]); time.sleep(.3); ok("no key events without access", keys(), [])
    request("allow"); ok("approve once", (log("access")[-1], tries(), portal("session")), ("access granted", 2, 1))
    click(*s["edit"]); time.sleep(1.2); key("alt", "q"); time.sleep(1.5); ok("quit ends the access", (sh("pgrep -x pointslate"), portal("session")), ("", 0))
    panel(); s = where(); click(400, 200); time.sleep(.2); keys(); click(*s["tile"]); click(*s["status"]); time.sleep(1); key("ret"); time.sleep(.5)
    ok("a fresh start: no restored access, nothing asked, no key events", (tries(), portal("session"), portal("request"), keys()), (0, 0, 0, []))

def t04():
    global seen
    plug(); fresh(); seen = 0; s = where(); arm(s); keys(); click(*s["tile"]); time.sleep(.4); ok("before", keys(), CTRL_L)
    end_access(); shot(f"{OUT}/t04-lost.png")
    ok("End in Plasma's tray", (log("keyboard")[-1], portal("session")), ("keyboard: Lost", 0))
    click(*s["tile"]); click(*s["reopen"]); time.sleep(.3); ok("taps only explain", (keys(), len(log("access requested"))), ([], 1))
    request("allow"); click(*PAGE); time.sleep(.2); click(*s["tile"]); time.sleep(.3); ok("allowed again, not armed: nothing", keys(), [])
    click(*s["status"]); time.sleep(.2); ok("arming sends nothing", keys(), []); click(*s["reopen"]); time.sleep(.4); ok("armed: a new tap sends one chord", keys(), CTRL_SHIFT_T)
    finger("begin", 0, *s["tile"]); time.sleep(.2); sh("systemctl --user restart plasma-xdg-desktop-portal-kde"); time.sleep(2); finger("end", 0); time.sleep(.4)
    ok("access ends while a finger is down: its release sends nothing", (log("keyboard: Lost"), keys()), (["keyboard: Lost"]*2, []))

parts = {"t03": t03, "t01": t01, "t02": t02, "t04": t04}
run(parts, sys.argv[1:])
