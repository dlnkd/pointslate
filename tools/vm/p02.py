"""The P02 checks, run in a test VM (see drive.py). Build with --release first. Usage: p02.py [mouse|editor|resized|touch|apps]..."""
import base64, sys

from drive import *

res = []
def ok(name, got, want):
    res.append(got == want)
    print("PASS" if got == want else "FAIL", name, "" if got == want else f"| got {got}, want {want}", flush=True)

def mouse():
    fresh(); s=spots(); T=s["tile"]
    base=recv(); lost=lambda: (recv()["losses"]-base["losses"], recv()["caret_off"]-base["caret_off"])
    click(*T); time.sleep(.2); ok("paused: a tap does nothing", taps(), 0)
    click(*s["status"]); time.sleep(.3); ok("panel keeps its size when armed", spots()["box"], s["box"])
    for i,h in enumerate([.05]*17+[.62]*5+[2.0]*3):
        click(*T,hold=h); text("abcdefghijklmnopqrstuvwxyz"[i])
    time.sleep(.4)
    ok("25 clicks: 17 short, five 620 ms, three 2 s", taps(), 25)
    ok("25 letters typed right after the taps all reached the receiver", recv()["keys"]-base["keys"], 25)
    ok("times the receiver lost (focus, caret)", lost(), (0,0))
    n=taps(); l,t,r,b=s["box"]; out=(l-150,t-100)
    def drag(*path):
        move(*path[0]); time.sleep(.05); button(True); time.sleep(.05)
        for p in path[1:]: move(*p); time.sleep(.05)
        button(False); time.sleep(.1)
    for name,path in [("drags off the panel",(T,out)),("drags out and back",(T,out,T)),("drags onto the status button",(T,s["status"])),
                      ("drags onto the status button and back",(T,s["status"],T)),("presses on the panel's edge, released on the tile",((l+5,(t+b)//2),T)),
                      ("presses on the status button, released on the tile",(s["status"],T))]:
        for _ in range(5): drag(*path)
        ok("5 "+name, taps()-n, 0)
    click(*T,which="right"); click(*T,which="middle"); ok("right and middle clicks", taps()-n, 0)
    click(*T); click(*T); time.sleep(.2); ok("two quick clicks after all that", taps()-n, 2); n=taps()
    click(*s["status"]); click(*T); time.sleep(.2); ok("paused again: a tap does nothing", taps()-n, 0)
    click(*s["status"]); time.sleep(.2); click(*s["grip"]); time.sleep(.5); h=box(); shot(f"{OUT}/collapsed.png")
    print("     handle", h, f"{h[2]-h[0]}x{h[3]-h[1]}")
    hc=((h[0]+h[2])//2,(h[1]+h[3])//2); click(*hc); time.sleep(.5); ok("handle brings the panel back where it was", spots()["box"], s["box"])
    click(*T); time.sleep(.2); ok("and it comes back paused", taps()-n, 0)
    text("z"); time.sleep(.3); ok("times the receiver lost (focus, caret), whole run", lost(), (0,0))
    click(*s["status"]); time.sleep(.2); click(*T); time.sleep(.3); ok("armed again: a tap counts", taps()-n, 1)
    shot(f"{OUT}/after-mouse.png")
def keys(): return recv()["keys"]
def editor():
    fresh(); s=spots(); T=s["tile"]
    click(*s["status"]); time.sleep(.2); click(*T); time.sleep(.3); ok("armed: a tap counts", taps(), 1)
    k=keys(); l0=recv()["losses"]; click(*s["edit"]); time.sleep(1.5); shot(f"{OUT}/editor.png")
    ok("the editor took the focus from the receiver", recv()["losses"]-l0, 1)
    click(*T); click(*s["status"]); click(*T); time.sleep(.2); ok("editing: taps and Arm do nothing", taps(), 1)
    text("abc"); time.sleep(.3); ok("typing doesn't reach the receiver while the editor is open", keys()-k, 0)
    click(300,150); time.sleep(.5); text("d"); time.sleep(.3); ok("clicking the receiver gives it the keyboard", keys()-k, 1)
    click(*T); time.sleep(.2); ok("still editing behind it: a tap does nothing", taps(), 1)
    click(*s["edit"]); time.sleep(1); text("ef"); time.sleep(.3); shot(f"{OUT}/editor2.png"); ok("Edit raises the same editor and gives it the keyboard", keys()-k, 1)
    key("alt","f4"); time.sleep(.8); shot(f"{OUT}/closed.png")
    click(*T); time.sleep(.2); ok("after closing it, the panel is paused", taps(), 1)
    click(*s["status"]); time.sleep(.2); click(*T); time.sleep(.2); ok("and works again once armed", taps(), 2)
    sh("$HOME/ps/pointslate"); ok("a second start leaves one copy running", sh("pgrep -x -c pointslate"), "1")
    click(*s["grip"]); time.sleep(.4); sh("$HOME/ps/pointslate"); time.sleep(.6); ok("a second start brings back a collapsed panel", spots()["box"], s["box"])
def resized():
    fresh(); s=spots(); n=0
    for _ in range(5):
        move(*s["grip"]); time.sleep(.2); click(*s["grip"]); time.sleep(.4); h=box(); hc=((h[0]+h[2])//2,(h[1]+h[3])//2)
        click(*hc); time.sleep(.5); button(True); time.sleep(.05); button(False); time.sleep(.4); b=box(); n+= b==s["box"]
    ok("5 times: handle clicked twice without moving, panel stays open", n, 5)
def apps():
    # The page shows its own text in the window title, so KWin can tell what arrived.
    page="<!doctype html><title>empty</title><body style='margin:0'><textarea style='width:99vw;height:90vh;font:28px monospace'></textarea><script>t=document.querySelector('textarea');t.focus();n=0;t.oninput=()=>document.title='got '+t.value+' blurs '+n;addEventListener('blur',()=>{n++;t.oninput()})</script>"
    sh("pkill -x receiver; pkill firefox; pkill kate; pkill -x pointslate; echo "+base64.b64encode(page.encode()).decode()+" | base64 -d > ps/page.html; rm -rf ps/ffprofile; mkdir ps/ffprofile; echo 'user_pref(\"browser.aboutwelcome.enabled\",false);user_pref(\"datareporting.policy.dataSubmissionEnabled\",false);user_pref(\"termsofuse.bypassNotification\",true);' > ps/ffprofile/user.js")
    start("firefox --no-remote --profile $HOME/ps/ffprofile file://$HOME/ps/page.html","/dev/null"); time.sleep(10)
    key("meta_l","pgup"); time.sleep(1); start("$HOME/ps/pointslate","$HOME/ps/panel.log"); time.sleep(2.5); s=spots(); click(400,400); time.sleep(.5)
    click(*s["status"]); time.sleep(.2)
    for ch in "abcdefghij": click(*s["tile"]); text(ch)
    time.sleep(.6); ok("Firefox: 10 taps counted", taps(), 10); shot(f"{OUT}/firefox.png")
    title=sh("""cat > ps/t.js <<'X'
for (const w of workspace.windowList()) if (w.resourceClass.toString().toLowerCase().includes("firefox")) print("PSTITLE " + w.caption + " | active=" + w.active);
X
id=$(busctl --user call org.kde.KWin /Scripting org.kde.kwin.Scripting loadScript s $PWD/ps/t.js | cut -d' ' -f2); busctl --user call org.kde.KWin /Scripting/Script$id org.kde.kwin.Script run; sleep .5; journalctl --user -n 60 --no-pager -o cat | grep PSTITLE | tail -1""")
    print("     ", title); ok("Firefox: 10 letters arrived and the page never lost the focus", "got abcdefghij blurs 0" in title and "active=true" in title, True)
    sh("pkill firefox; rm -rf ps/ffprofile")
def plug():
    try: qmp("device_add",{"driver":"virtio-multitouch-pci","id":"pstouch","bus":os.environ.get("PS_VM_BUS","pci.10")})
    except RuntimeError as e:
        if "Duplicate" not in str(e): raise
    time.sleep(2.5); print("touch device:", sh("grep -i -A0 'multitouch\\|Touch' /proc/bus/input/devices | head -2"))
def tap(p,hold=.05,slot=0):
    finger("begin",slot,*p); time.sleep(hold); finger("end",slot); time.sleep(.05)
def touch():
    plug(); fresh(); s=spots(); T=s["tile"]; base=recv(); l,t,r,b=s["box"]; out=(l-150,t-100)
    lost=lambda: (recv()["losses"]-base["losses"], recv()["caret_off"]-base["caret_off"])
    tap(T); time.sleep(.3); ok("touch, paused: a tap does nothing", taps(), 0)
    tap(s["status"]); time.sleep(.3)
    for i,h in enumerate([.05]*17+[.62]*5+[2.0]*3):
        tap(T,h); text("abcdefghijklmnopqrstuvwxyz"[i])
    time.sleep(.4); ok("25 touches: 17 short, five 620 ms, three 2 s", taps(), 25); print("     ", panel_log()[1])
    ok("25 letters typed right after the touches reached the receiver", recv()["keys"]-base["keys"], 25)
    ok("times the receiver lost (focus, caret)", lost(), (0,0)); n=taps()
    def drag(*path):
        finger("begin",0,*path[0]); time.sleep(.05)
        for p in path[1:]: finger("move",0,*p); time.sleep(.05)
        finger("end",0); time.sleep(.1)
    for name,path in [("drags off the panel",(T,out)),("drags out and back",(T,out,T)),("drags onto the status button and back",(T,s["status"],T)),("touches from the edge onto the tile",((l+5,(t+b)//2),T))]:
        for _ in range(5): drag(*path)
        ok("touch: 5 "+name, taps()-n, 0)
    T2=(T[0]+60,T[1])
    for order in ((0,1),(1,0)):
        for _ in range(5):
            finger("begin",0,*T); time.sleep(.05); finger("begin",1,*T2); time.sleep(.05)
            for slot in order: finger("end",slot); time.sleep(.05)
    ok("5 + 5 two-finger touches on the tile", taps()-n, 0)
    for _ in range(5):
        finger("begin",0,*T); time.sleep(.05); finger("begin",1,300,200); time.sleep(.05); finger("end",1); time.sleep(.05); finger("end",0); time.sleep(.05)
    time.sleep(.2); print("      second finger on another window, then release on the tile: counted", taps()-n, "of 5"); n=taps()
    move(*s["status"]); time.sleep(.2); finger("begin",0,*T); time.sleep(.2); click(*s["status"]); time.sleep(.2); finger("end",0); time.sleep(.2); ok("finger down, paused with a mouse already on the panel, finger up", taps()-n, 0)
    click(*s["status"]); time.sleep(.2); tap(T); tap(T); time.sleep(.2); ok("two separate touches after all that", taps()-n, 2)
    ok("times the receiver lost (focus, caret), whole run", (recv()["losses"]-base["losses"], 0), (0,0)); shot(f"{OUT}/after-touch.png"); print("     ", panel_log()[1])

parts = {"mouse": mouse, "editor": editor, "resized": resized, "touch": touch, "apps": apps}
install()
for part in sys.argv[1:] or parts:
    print(f"== {part}", flush=True); parts[part]()
sh("pkill -x pointslate; pkill -x receiver")
print(f"{sum(res)} of {len(res)} passed. Screenshots: {OUT}")
sys.exit(not all(res))
