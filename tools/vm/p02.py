"""The P02 checks, run in a test VM (see drive.py). Build with --release first. Usage: p02.py [mouse|editor|hidden|touch]..."""
import sys

from drive import *

def ready():
    """Starts the panel with keyboard access, and gives the receiver the keyboard."""
    fresh(); request("allow"); click(400, 200); time.sleep(.3); return where()
def letters(since):
    """Key presses in the receiver that PointSlate didn't send: each of its shortcuts has two."""
    return recv()["keys"] - since["keys"] - 2 * taps()

def mouse():
    s=ready(); T=s["tile"]
    base=recv(); lost=lambda: (recv()["losses"]-base["losses"], recv()["caret_off"]-base["caret_off"])
    for i,h in enumerate([.05]*17+[.62]*5+[2.0]*3):
        click(*T,hold=h); text("abcdefghijklmnopqrstuvwxyz"[i])
    time.sleep(.4)
    ok("25 clicks: 17 short, five 620 ms, three 2 s", taps(), 25)
    ok("25 letters typed right after the taps all reached the receiver", letters(base), 25)
    ok("times the receiver lost (focus, caret)", lost(), (0,0))
    n=taps(); l,t,r,b=s["box"]; out=(l-150,t-100)
    def drag(*path):
        move(*path[0]); time.sleep(.05); button(True); time.sleep(.05)
        for p in path[1:]: move(*p); time.sleep(.05)
        button(False); time.sleep(.1)
    for name,path in [("drags off the panel",(T,out)),("drags out and back",(T,out,T)),("drags onto the space around the buttons",(T,s["edge"])),
                      ("drags onto another button and back",(T,s["reopen"],T)),("drags from another button",(s["reopen"],T)),("presses beside the panel, released on the tile",((l-20,(t+b)//2),T))]:
        for _ in range(5): drag(*path)
        ok("5 "+name, taps()-n, 0)
    click(*T,which="middle"); ok("middle click", taps()-n, 0); ok("the panel is where it was", where()["box"], s["box"])
    click(*T); click(*T); time.sleep(.2); ok("two quick clicks after all that", taps()-n, 2); n=taps()
    text("y"); time.sleep(.3); ok("times the receiver lost (focus, caret), up to here", lost(), (0,0))
    toggle(); click(*T); time.sleep(.2); ok("hidden: a click there does nothing", taps()-n, 0); click(400,200); toggle(); ok("and it comes back where it was", where()["box"], s["box"])
    click(*T); time.sleep(.3); ok("a tap counts at once", taps()-n, 1)
    shot(f"{OUT}/after-mouse.png")
def editor():
    s=ready(); T=s["tile"]; base=recv(); click(*T); time.sleep(.3); ok("a tap counts", taps(), 1)
    l0=recv()["losses"]; menu(); shot(f"{OUT}/editor.png"); ok("the editing window took the focus from the receiver", recv()["losses"]-l0, 1)
    n=recv()["keys"]; click(*T); time.sleep(.3); ok("a tap does nothing while it is open", (taps(), recv()["keys"]-n), (1, 0))
    text("zz"); time.sleep(.3); ok("typing doesn't reach the receiver", recv()["keys"]-n, 0)
    menu(); ok("a second start leaves one copy running, and one window", (sh("pgrep -x -c pointslate"), [n for role, _, n in tree() if role == "frame"].count("Edit slates")), ("1", 1))
    key("alt","f4"); time.sleep(.8); click(400,200); click(*T); time.sleep(.3); ok("after closing it, a tap counts at once", taps(), 2)
    toggle(); sh(RUN); time.sleep(1); ok("a second start brings back a hidden panel", where()["box"], s["box"])
def hidden():
    s=ready(); n=0
    for _ in range(5): toggle(); toggle(); n+=box()==s["box"]
    ok("5 times: hidden and shown again, in the same place", n, 5)
def touch():
    plug(); s=ready(); T=s["tile"]; base=recv(); l,t,r,b=s["box"]; out=(l-150,t-100)
    lost=lambda: (recv()["losses"]-base["losses"], recv()["caret_off"]-base["caret_off"])
    for i,h in enumerate([.05]*17+[.62]*5+[2.0]*3):
        tap(T,h); text("abcdefghijklmnopqrstuvwxyz"[i])
    time.sleep(.4); ok("25 touches: 17 short, five 620 ms, three 2 s", taps(), 25); print("     ", log("^tap")[-1])
    ok("25 letters typed right after the touches reached the receiver", letters(base), 25)
    ok("times the receiver lost (focus, caret)", lost(), (0,0)); n=taps()
    def drag(*path):
        finger("begin",0,*path[0]); time.sleep(.05)
        for p in path[1:]: finger("move",0,*p); time.sleep(.05)
        finger("end",0); time.sleep(.1)
    for name,path in [("drags off the panel",(T,out)),("drags out and back",(T,out,T)),("drags onto another button and back",(T,s["reopen"],T)),("touches from beside the panel onto the tile",((l-20,(t+b)//2),T))]:
        for _ in range(5): drag(*path)
        ok("touch: 5 "+name, taps()-n, 0)
    T2=(T[0]+45,T[1])
    for order in ((0,1),(1,0)):
        for _ in range(5):
            finger("begin",0,*T); time.sleep(.05); finger("begin",1,*T2); time.sleep(.05)
            for slot in order: finger("end",slot); time.sleep(.05)
    ok("5 + 5 two-finger touches on the tile", taps()-n, 0)
    for _ in range(5):
        finger("begin",0,*T); time.sleep(.05); finger("begin",1,300,200); time.sleep(.05); finger("end",1); time.sleep(.05); finger("end",0); time.sleep(.05)
    time.sleep(.2); print("      second finger on another window, then release on the tile: counted", taps()-n, "of 5"); n=taps()
    finger("begin",0,*T); time.sleep(.2); toggle(); finger("end",0); time.sleep(.2); toggle(); ok("finger down, hidden, finger up", taps()-n, 0)
    tap(T); tap(T); time.sleep(.2); ok("two separate touches after all that", taps()-n, 2)
    ok("times the receiver lost (focus, caret), whole run", (recv()["losses"]-base["losses"], 0), (0,0)); shot(f"{OUT}/after-touch.png"); print("     ", log("^tap")[-1])

parts = {"mouse": mouse, "editor": editor, "hidden": hidden, "touch": touch}
run(parts, sys.argv[1:])
