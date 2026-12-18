"""Drives a libvirt test VM: mouse, touch and keys through QEMU, programs over SSH, and screenshots.

It never touches the desktop it runs on. Settings come from the environment:
  PS_VM      the libvirt domain, with a Plasma session at 1280x800 and scale 1
  PS_VM_SSH  user@address, reachable with PS_VM_KEY, without a password
  PS_OUT     where screenshots go (default: a new temporary directory)
Needs virsh, ssh and Pillow. Make sure that nobody else is using the VM.
"""
import json, os, re, subprocess, tempfile, time

from PIL import Image

VM, HOST, KEY = os.environ["PS_VM"], os.environ["PS_VM_SSH"], os.environ["PS_VM_KEY"]
OUT = os.environ.get("PS_OUT") or tempfile.mkdtemp(prefix="pointslate-")
W, H = 1280, 800
SSH = ["ssh", "-o", "BatchMode=yes", "-i", KEY, HOST]
ENV = ("export XDG_RUNTIME_DIR=/run/user/$(id -u); export DBUS_SESSION_BUS_ADDRESS=unix:path=$XDG_RUNTIME_DIR/bus XDG_CURRENT_DESKTOP=KDE "
       "WAYLAND_DISPLAY=$(cd $XDG_RUNTIME_DIR && ls -d wayland-? | head -1); ")

def qmp(cmd, args=None):
    r = subprocess.run(["virsh", "-c", "qemu:///system", "qemu-monitor-command", VM, json.dumps({"execute": cmd, "arguments": args or {}})], capture_output=True, text=True)
    out = json.loads(r.stdout or "{}")
    if "error" in out or r.returncode: raise RuntimeError(r.stdout + r.stderr)
    return out.get("return")
def send(*events): qmp("input-send-event", {"events": list(events)})
def sh(cmd, env=True, check=False):
    r = subprocess.run(SSH + [(ENV if env else "") + cmd], capture_output=True, text=True)
    if check and r.returncode: raise RuntimeError(r.stdout + r.stderr)
    return (r.stdout + r.stderr).strip()
def start(cmd, log): sh(f"setsid nohup {cmd} > {log} 2>&1 < /dev/null &")
def axis(v, n): return max(0, min(32767, round(v * 32767 / (n - 1))))
def move(x, y): send({"type": "abs", "data": {"axis": "x", "value": axis(x, W)}}, {"type": "abs", "data": {"axis": "y", "value": axis(y, H)}})
def button(down, which="left"): send({"type": "btn", "data": {"button": which, "down": down}})
def click(x, y, hold=0.05, which="left"):
    move(x, y); time.sleep(0.05); button(True, which); time.sleep(hold); button(False, which); time.sleep(0.05)
def key(*codes):
    for c in codes: send({"type": "key", "data": {"key": {"type": "qcode", "data": c}, "down": True}})
    for c in reversed(codes): send({"type": "key", "data": {"key": {"type": "qcode", "data": c}, "down": False}})
    time.sleep(0.03)
def text(s):
    for ch in s: key({" ": "spc", "\n": "ret"}.get(ch, ch))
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

def panel_log(): return sh("grep -a '^tap' ps/panel.log | wc -l; grep -a '^tap' ps/panel.log | tail -1").splitlines()
def taps(): return int(panel_log()[0])
def recv():
    s=sh("grep -a -c 'caret off' ps/receiver.log; grep -a 'window active' ps/receiver.log | tail -1; grep -a 'key presses' ps/receiver.log | tail -1")
    return {"caret_off":int(s.splitlines()[0]),"losses":int(re.search(r'losses=(\d+)',s).group(1)),"keys":int((re.search(r'presses=(\d+)',s) or [0,0])[1])}
def install():
    """Copies the release build to the VM."""
    target = os.path.join(os.path.dirname(__file__), "../../target/release")
    sh("mkdir -p ps; pkill -x pointslate; pkill -x receiver; sleep .5")
    subprocess.run(["scp", "-q", *SSH[1:-1], f"{target}/pointslate", f"{target}/receiver", f"{HOST}:ps/"], check=True)
def panel():
    start("$HOME/ps/pointslate", "$HOME/ps/panel.log"); time.sleep(2.5)
def fresh():
    """Starts the receiver with the keyboard focus, and then the panel."""
    sh("pkill -x pointslate; pkill -x receiver; sleep .5"); start("$HOME/ps/receiver", "$HOME/ps/receiver.log"); time.sleep(2.5)
    panel(); click(400, 200); time.sleep(.3)
def box():
    """Finds the panel and its tile on screen by colour."""
    im=Image.open(shot(f"{OUT}/box.png")).convert("RGB"); px=im.load()
    pts=[(x,y) for x in range(600,1280,2) for y in range(300,752,2) if px[x,y]==(0x18,0x26,0x3b)]
    return (min(p[0] for p in pts),min(p[1] for p in pts),max(p[0] for p in pts)+2,max(p[1] for p in pts)+2)
def spots():
    l,t,r,b=box()
    im=Image.open(f"{OUT}/box.png").convert("RGB"); tile=im.getpixel((l+20,b-30))
    assert tile in ((0x8f,0x8a,0xb0),(0xcd,0xc3,0xff)), f"something covers the panel: {tile}"
    return {"box":(l,t,r,b),"grip":(l+36,t+36),"edit":(r-36,t+36),"status":((l+36+r-36)//2,t+36),"tile":((l+r)//2,b-60)}
