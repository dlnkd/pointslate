"""T07: layouts and modifiers (see drive.py). On a Plasma that doesn't say which layout is on, each check has one layout at a time, and those that need several are left out. Usage: p06.py [compare|start|switch|held|list|firefox]..."""
import base64, sys

from drive import *

# Dvorak has all the letters in other places than US. T, F and L are in the same place on a French keyboard.
US, DVORAK, FR, RU = range(4)
seen = 0
def got():
    """The key events that reached the receiver since the last call, with the codes of the keys pressed."""
    global seen
    lines = sh("grep -a '^down\\|^up\\|^code' ps/receiver.log").splitlines(); new = lines[seen:]; seen = len(lines); return new
def chord(*names): return [f"down {n}" for n in names] + [f"up {n}" for n in reversed(names)]
def events(): return [l for l in got() if not l.startswith("code")]
CTRL_TAB, CTRL_L, CTRL_SHIFT_T = chord("Control_L", "Tab"), chord("Control_L", "l"), chord("Control_L", "Shift_L", "T")
def hold(code, down): send({"type": "key", "data": {"key": {"type": "qcode", "data": code}, "down": down}})
def begin(first=US, names="us,us(dvorak),fr,ru"):
    """Starts everything with one layout in use, and allows access."""
    global seen
    use(first, names); fresh(); seen = 0; s = where(); request("allow", french=first == FR); ok("access is granted", log("^access")[-1], "access granted"); click(400, 200); got(); return s

NAMES_ = ("us", "us(dvorak)", "fr", "ru")
def use(which, names="us,us(dvorak),fr,ru"):
    """Has this layout in use, out of all of them if Plasma says which one is on."""
    if tells(): layouts(names); layout(which)
    else: layouts(NAMES_[which])
def compare():
    s = begin()
    # Where L and T are on a real keyboard with each layout, named by the US letter printed there.
    for name, group, l, t in (("US", US, "l", "t"), ("Dvorak", DVORAK, "p", "k"), ("French", FR, "l", "t")):
        use(group); click(400, 200); got()
        for what, real, tile, want in (("Ctrl+L", ["ctrl", l], "tile", CTRL_L), ("Ctrl+Shift+T", ["ctrl", "shift", t], "reopen", CTRL_SHIFT_T), ("Ctrl+Tab", ["ctrl", "tab"], "next", CTRL_TAB)):
            key(*real); time.sleep(.4); typed = got(); click(*s[tile]); time.sleep(.4); tapped = got()
            ok(f"{name}: {what} is the same as on a real keyboard, key for key", (tapped == typed, [l for l in tapped if l[:4] != "code"]), (True, want))
    use(RU); got(); shot(f"{OUT}/t07-russian.png")
    for tile in ("new", "reopen", "find", "tile"): click(*s[tile])
    time.sleep(.4); ok("Russian: the four tiles with letters send nothing, and say why", (got(), log("^tap")[-1].split(": ")[1]), ([], "The Russian layout has no key for it. Nothing was sent."))
    use(US); click(400, 200); got(); click(*s["tile"]); time.sleep(.4); ok("back on US: Ctrl+L", events(), CTRL_L)

def start():
    for name, group in (("US", US), ("Dvorak", DVORAK), ("French", FR)):
        s = begin(group); click(*s["tile"]); time.sleep(.4); ok(f"started with {name} in use: the first tap is right", events(), CTRL_L)

def switch():
    if not tells(): print("      left out: this Plasma doesn't say which layout is on"); return
    plug(); s = begin(); U = s["tile"]
    move(U[0] + 2, U[1]); time.sleep(.1); move(*U); time.sleep(.1)
    for group in (DVORAK, US):
        button(True); time.sleep(.2); layout(group); button(False); time.sleep(.4); ok("the layout changes while the mouse holds a tile: nothing", got(), [])
        click(*U); time.sleep(.4); ok("the next tap is right for the new layout", events(), CTRL_L); time.sleep(.6)
        finger("begin", 0, *U); time.sleep(.2); layout(US if group == DVORAK else DVORAK); finger("end", 0); time.sleep(.4); ok("the same with a finger: nothing", got(), [])
        layout(group); tap(U); time.sleep(.4); ok("and the next one is right", events(), CTRL_L); time.sleep(.6); move(*U); time.sleep(.1)

def held():
    s = begin(FR)
    for name, code, sym in (("Shift", "shift", "Shift_L"), ("Ctrl", "ctrl", "Control_L"), ("Alt", "alt", "Alt_L"), ("AltGr", "alt_r", "ISO_Level3_Shift")):
        hold(code, True); time.sleep(.3); down = events(); click(*s["tile"]); time.sleep(.4); during = got(); hold(code, False); time.sleep(.3); up = events()
        ok(f"{name} held on a real keyboard: nothing is sent, and it isn't released", (down, during, up), ([f"down {sym}"], [], [f"up {sym}"]))
        click(400, 200); got(); click(*s["tile"]); time.sleep(.4); ok(f"after {name}: works again", events(), CTRL_L)
    key("caps_lock"); time.sleep(.3); got(); click(*s["tile"]); time.sleep(.4); tapped = got(); key("ctrl", "l"); time.sleep(.3); typed = got(); key("caps_lock"); time.sleep(.3)
    ok("Caps Lock on: the same as on a real keyboard", (tapped == typed, len(tapped)), (True, 6)); got()
    text("sb"); time.sleep(.3); ok("nothing is stuck: plain letters", events(), chord("s") + chord("b"))

def last_moment():
    s = begin(DVORAK); bad = []
    for n in range(20):
        click(400, 200); move(s["tile"][0] + 2, s["tile"][1]); time.sleep(.1); move(*s["tile"]); time.sleep(.1); got()
        # As fast as the VM takes them.
        hold("alt", True); button(True); button(False); time.sleep(.3); hold("alt", False); time.sleep(.2)
        keys = events()
        if keys != chord("Alt_L"): bad.append(keys)
    ok("Alt goes down right before the click, 20 times: never sent", bad, [])

def early():
    """Shift goes down before there is access, and stays down."""
    global seen
    use(DVORAK, "us,us(dvorak)"); fresh(); seen = 0; s = where(); click(*s["tile"]); time.sleep(1.2); key("tab"); key("ret"); time.sleep(2.5)
    # "Allow" or "Approve" is in one of these places, depending on the question.
    hold("shift", True); time.sleep(.1); click(717, 446); click(786, 452); click(722, 450); time.sleep(1.8); click(400, 200); got()
    # The VM loses a key press now and then, so make sure that Shift is down.
    key("a"); time.sleep(.3); ok("access is granted, and Shift is still held", (log("^access")[-1], events()), ("access granted", ["down A", "up A"])); click(*s["tile"]); time.sleep(.4)
    ok("the first tap with Shift still held: nothing", (events(), log("^tap")[-1].split(": ")[1]), ([], "Let go of the keyboard first. Nothing was sent.")); hold("shift", False); time.sleep(.3); got()
    click(*s["tile"]); time.sleep(.4); ok("after Shift is released: Ctrl+L", events(), CTRL_L)

def idle():
    """Once, the panel sometimes spun after the first keyboard events."""
    worst = 0
    for _ in range(4):
        s = begin(); click(*s["tile"]); key("shift"); click(*s["tile"]); time.sleep(.5)
        worst = max(worst, int(sh("p=$(pgrep -x pointslate); a=$(awk '{print $14+$15}' /proc/$p/stat); sleep 10; b=$(awk '{print $14+$15}' /proc/$p/stat); echo $((b-a))").splitlines()[-1]))
    print(f"      at most {worst * 10} ms of processor time in 10 s"); ok("after use, it needs less than 1% of a processor", worst < 10, True)

def list_():
    if not tells(): print("      left out: this Plasma doesn't say which layout is on"); return
    s = begin(US, "us,us(dvorak)"); layouts("us(dvorak),us"); time.sleep(.5); shot(f"{OUT}/t07-unknown.png"); got()
    click(*s["tile"]); time.sleep(.4); first = events(); note = log("^tap")[-1].split(": ")[1]
    print("      Address right after that:", first or "nothing", "|", note); ok("it is either right or refused, and the panel says how to go on", first == CTRL_L or (first == [] and note.startswith("Press Shift once")), True)
    click(*s["next"]); time.sleep(.4); ok("Next tab is on the same keys in both layouts, so it works", events(), CTRL_TAB)
    key("shift"); time.sleep(.4); got(); click(*s["tile"]); time.sleep(.4); ok("after Shift was pressed once: Address is right", events(), CTRL_L)
    layouts("us"); time.sleep(.5); got(); click(*s["tile"]); time.sleep(.4); ok("only one layout left: no question which one", events(), CTRL_L)

def firefox():
    page = "<title>{0}</title><textarea style='width:90vw;height:60vh;font:28px sans-serif'></textarea><script>t=document.querySelector('textarea');ev=n=>fetch('/ev-{0}-'+n);t.focus();t.oninput=()=>ev('text-'+t.value.length);t.onblur=()=>ev('left');document.onvisibilitychange=()=>ev(document.visibilityState)</script>"
    sh("pkill -x pointslate; pkill -x receiver; pkill firefox"); sh("pkill -f 'http[.]server 8097'"); sh("rm -rf ps/web ps/ffprofile; mkdir -p ps/web ps/ffprofile")
    for name in ("a", "b"): sh(f"echo {base64.b64encode(page.format(name).encode()).decode()} | base64 -d > ps/web/{name}.html")
    sh("printf 'user_pref(\"browser.aboutwelcome.enabled\",false);user_pref(\"datareporting.policy.dataSubmissionEnabled\",false);user_pref(\"termsofuse.bypassNotification\",true);user_pref(\"browser.ctrlTab.sortByRecentlyUsed\",false);' > ps/ffprofile/user.js")
    use(DVORAK, "us,us(dvorak)")
    start_("python3 -m http.server 8097 --bind 127.0.0.1 --directory $HOME/ps/web", "$HOME/ps/web.log"); start_("firefox --no-remote --profile $HOME/ps/ffprofile http://127.0.0.1:8097/a.html http://127.0.0.1:8097/b.html", "/dev/null"); time.sleep(12)
    count = 0
    def news():
        nonlocal count
        lines = re.findall(r"GET /ev-(\S+)", sh("grep -a 'GET /ev' ps/web.log")); new = lines[count:]; count = len(lines); return new
    panel(); s = where(); request("allow"); click(400, 400); time.sleep(.3); news()
    shown = []
    for _ in range(4): click(*s["next"]); time.sleep(.7); shown.append(sorted(n for n in news() if n.endswith(("visible", "hidden"))))
    ok("Firefox: Next tab goes back and forth between two tabs", all(len(n) == 2 and n != shown[i-1] for i, n in enumerate(shown) if i) and sorted(sum(shown, [])) == sorted(["a-visible", "a-hidden", "b-visible", "b-hidden"] * 2), True)
    click(400, 400); time.sleep(.3); news(); click(*s["find"]); time.sleep(.7); ok("Firefox, Dvorak: Find moves the caret out of the page", [n[2:] for n in news()], ["left"]); shot(f"{OUT}/t07-find.png"); key("esc"); time.sleep(.5)
    click(400, 400); time.sleep(.3); news(); click(*s["new"]); time.sleep(1); ok("Firefox: New tab covers the page", "hidden" in [n[2:] for n in news()], True); shot(f"{OUT}/t07-new.png")
    sh("pkill firefox"); sh("pkill -f 'http[.]server 8097'"); sh("rm -rf ps/web ps/ffprofile")

import drive
start_ = drive.start
parts = {"compare": compare, "start": start, "switch": switch, "held": held, "last": last_moment, "early": early, "idle": idle, "list": list_, "firefox": firefox}
run(parts, sys.argv[1:])
