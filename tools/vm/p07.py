"""T08 and T09: failures, locking and sleep (see drive.py). Usage: p07.py [faults|killed|silent|lock|sleep|suspend|switch]...

Needs strace in the VM and the plain release build: strace makes single system calls of the real program fail.
"""
import sys

from drive import *

seen = 0
def keys():
    """Every key event that reached the receiver since the last call."""
    global seen
    lines = sh("grep -a '^down\\|^up' ps/receiver.log").splitlines(); new = lines[seen:]; seen = len(lines); return new
def chord(*names): return [f"down {n}" for n in names] + [f"up {n}" for n in reversed(names)]
CTRL_L, CTRL_SHIFT_T = chord("Control_L", "l"), chord("Control_L", "Shift_L", "T")
SEAT = "$(loginctl list-sessions --no-legend | awk '$4==\"seat0\"{print $1}')"
def status(): return log("^tap\\|^screen\\|^keyboard\\|^the computer")[-1]

def begin():
    global seen
    fresh(); seen = 0; s = where(); request("allow"); click(400, 200); click(*s["status"]); time.sleep(.3); keys(); return s
def strace(options):
    sh(f"sudo pkill strace; sleep .2; rm -f ps/st.log; sudo setsid nohup strace -f -o $HOME/ps/st.log {options} -p $(pgrep -x pointslate) > /dev/null 2>&1 < /dev/null &"); time.sleep(.6)
def connection():
    """The file descriptor of the EI connection: the one that a tap writes to seven times, for six key changes and the question whether all has arrived."""
    strace("-e trace=sendmsg"); click(*where()["reopen"]); time.sleep(.5); sh("sudo pkill strace"); keys()
    fds = re.findall(r"sendmsg\((\d+),", sh("sudo cat ps/st.log")); return max(set(fds), key=lambda fd: (fds.count(fd) == 7, fds.count(fd)))
def balanced(events):
    """Each key went down at most once, came up after that, and nothing else happened."""
    down = [e[5:] for e in events if e.startswith("down")]; up = [e[3:] for e in events if e.startswith("up")]
    return len(set(down)) == len(down) and sorted(k.lower() for k in down) == sorted(k.lower() for k in up) and down == ["Control_L", "Shift_L", "T"][:len(down)]
def typing_is_plain():
    click(400, 200); time.sleep(.2); keys(); text("ab"); time.sleep(.3); return keys() == chord("a") + chord("b")

def faults():
    for name, when in (("once", "{}"), ("from then on", "{}+")):
        for step in range(1, 8):
            s = begin(); fd = connection(); strace(f"-e trace=sendmsg --trace-fds={fd} -e inject=sendmsg:error=EPIPE:when=" + when.format(step))
            click(*s["reopen"]); time.sleep(.8); got = keys(); sh("sudo pkill strace"); said = status()
            # A fault in the first write means that nothing got through, and one in the last that all of it did.
            ok(f"write {step} of 7 fails {name}: {len([e for e in got if e.startswith('down')])} keys arrived, all came up", balanced(got), True)
            ok("   the panel says so, has given up its access, and typing is plain", ("may have been sent" in said or "may have been sent" in log("^tap")[-1], portal("session"), typing_is_plain()), (True, 0, True))
    request("allow"); click(400, 200); time.sleep(.3); ok("allowed again: nothing is repeated", keys(), [])
    click(*s["status"]); time.sleep(.3); click(*s["reopen"]); time.sleep(.4); ok("a new tap works", keys(), CTRL_SHIFT_T)

def killed():
    for step in range(1, 8):
        s = begin(); fd = connection(); strace(f"-e trace=sendmsg --trace-fds={fd} -e inject=sendmsg:signal=KILL:when={step}")
        click(*s["reopen"]); time.sleep(1); got = keys(); sh("sudo pkill strace")
        ok(f"killed at write {step} of 7: {len([e for e in got if e.startswith('down')])} keys arrived, all came up", (sh("pgrep -x pointslate"), balanced(got)), ("", True))
        ok("   the access is gone, and typing is plain", (portal("session"), typing_is_plain()), (0, True))
    panel(); s = where(); click(400, 200); time.sleep(.3); ok("a new start repeats nothing", (keys(), log("access")), ([], []))

def silent():
    s = begin(); fd = connection(); strace(f"-e trace=recvmsg,recvfrom --trace-fds={fd} -e inject=recvmsg:error=EAGAIN -e inject=recvfrom:error=EAGAIN")
    click(*s["reopen"]); click(*s["tile"]); time.sleep(.2); early = log("^tap")[-1]; time.sleep(1.5); sh("sudo pkill strace"); got = keys()
    ok("the desktop doesn't answer: a second tap is ignored", ("Still sending" in early, got), (True, CTRL_SHIFT_T))
    ok("after a second the panel gives up its access and says so", ("didn't confirm Ctrl+Shift+T" in log("^tap")[-1], portal("session")), (True, 0)); shot(f"{OUT}/t08-silent.png")
    time.sleep(1); ok("nothing follows, and typing is plain", (keys(), typing_is_plain()), ([], True))

def lock():
    plug(); s = begin(); T = s["tile"]
    def until(locked): sh(f"loginctl {'lock' if locked else 'unlock'}-session {SEAT}"); time.sleep(3)
    finger("begin", 0, *T); time.sleep(.2); until(True); shot(f"{OUT}/t09-locked.png"); finger("end", 0); time.sleep(.2); click(*T); tap(T); time.sleep(.3)
    ok("locked during a press: the panel knows", log("^screen")[-1], "screen: locked"); until(False); shot(f"{OUT}/t09-unlocked.png")
    ok("after unlocking: nothing was sent", (log("^screen")[-1], keys()), ("screen: unlocked", []))
    click(400, 200); time.sleep(.2); click(*T); time.sleep(.4); ok("the panel is paused: a tap does nothing", keys(), [])
    click(*s["status"]); time.sleep(.3); ok("arming sends nothing", keys(), []); click(*T); time.sleep(.4); ok("armed again: one shortcut", keys(), CTRL_L)
    click(*s["status"]); time.sleep(.2); until(True); until(False); click(400, 200); click(*s["status"]); time.sleep(.3); click(*T); time.sleep(.4); ok("locked while paused: works again once armed", keys(), CTRL_L)

def press(spot):
    move(spot[0] + 2, spot[1]); time.sleep(.1); move(*spot); time.sleep(.1); button(True); time.sleep(.2)

# Start the VM afresh before each: after the first sleep, and with a device plugged in, a VM may wake up again at once.
WAYS = (("sleep without a lock", "rtcwake -m mem -s 8"), ("sleep the usual way", "rtcwake -m no -s 12; systemctl suspend"))
def sleep(ways):
    """Needs a VM that can sleep and wake up: <suspend-to-mem enabled='yes'/>, and graphics that survive it. virtio's don't; bochs' do."""
    def asleep():
        """For how many seconds the VM has been asleep since it started, or None while it can't be reached."""
        out = sh("python3 -c 'import time; print(time.clock_gettime(time.CLOCK_BOOTTIME) - time.clock_gettime(time.CLOCK_MONOTONIC))'")
        return float(out) if re.fullmatch(r"[\d.e-]+", out) else None
    # Otherwise the key presses that the test has just made wake it again at once.
    sh("echo disabled | sudo tee /sys/devices/platform/i8042/serio0/power/wakeup")
    for name, how in ways:
        s = begin(); T = s["tile"]; before = asleep(); press(T)
        sh(f"sudo setsid nohup sh -c 'sleep 1; {how}' > /dev/null 2>&1 < /dev/null &"); time.sleep(16)
        for _ in range(40):
            if (asleep() or 0) > before + 1: break
            time.sleep(1)
        ok(f"{name}: it really slept, for {asleep() - before:.0f} s", asleep() - before > 4, True)
        button(False); time.sleep(.5); print("      the panel heard:", log("^the computer\\|^screen") or "nothing yet"); sh(f"loginctl unlock-session {SEAT}"); time.sleep(3)
        ok("   letting go afterwards sends nothing", [k for k in keys() if "WakeUp" not in k], [])
        click(400, 200); time.sleep(.2); click(*T); time.sleep(.4); ok("   the panel is paused: a tap does nothing", keys(), []); shot(f"{OUT}/t09-slept.png"); print("      the panel heard:", log("^the computer\\|^screen"))
        click(*s["status"]); time.sleep(.3); click(*T); time.sleep(.4); ok("   armed again: one shortcut", keys(), CTRL_L)

def switch():
    """Leaving for a text console. The system then reports the mouse button as released, so a tap can end as the desktop is left. Nothing may follow after that."""
    s = begin(); T = s["tile"]; here = sh("sudo fgconsole"); press(T); key("ctrl", "alt", "f5"); time.sleep(2); away = sh("sudo fgconsole"); left = keys(); button(False); time.sleep(.3); sh(f"sudo chvt {here}"); time.sleep(3)
    print("      as the desktop was left:", log("^tap"), left or "no keys arrived"); ok("switched to a text console and back during a press: nothing is sent after coming back", (away, keys()), ("5", []))
    click(400, 200); time.sleep(.2); keys(); click(*T); time.sleep(.4); ok("the panel is paused: a tap does nothing", keys(), [])
    text("a"); time.sleep(.3); ok("typing is plain", keys(), chord("a")); click(*s["status"]); time.sleep(.3); click(*T); time.sleep(.4); ok("armed again: one shortcut", keys(), CTRL_L)

if __name__ == "__main__": run({"faults": faults, "killed": killed, "silent": silent, "lock": lock, "sleep": lambda: sleep(WAYS[:1]), "suspend": lambda: sleep(WAYS[1:]), "switch": switch}, sys.argv[1:])
