"""The P17 checks, with T14: the media buttons ask one player, which the user has seen named or has chosen, and never another one
(see drive.py). Usage: p17.py [none|one|two|leaves|handover|cannot|real]...

The players are tools/vm/fake_player.py, which play nothing and write down what they are asked. "real" uses Elisa.
The panel is the Browser one with two of its buttons changed: Previous track, Next track and Play / pause are media buttons.
"""
import sys

import p10
import p13
from p13 import *

NO_PLAYER = "No media player is open. Open one, then tap again. Nothing was sent."
CHOOSE = "Choose the media player for these buttons first. Nothing was sent."
READY, PAUSED = "Ready. Pause the panel", "Paused. Arm the panel"
GONE = "The player that the media buttons were for has closed. Which one are they for now?"
TITLE = "Zanzibar"
def closed(name): return f"{name} has closed. Open a player or choose a different one. Nothing was sent."

def panel_file():
    """The Browser panel, with Next tab and Find made into Previous track and Next track."""
    spec = json.load(open(os.path.join(os.path.dirname(__file__), "../../crates/pointslate-core/presets/browser.json")))
    for slot, label, icon, command in ((1, "Previous track", "previous", "previous"), (3, "Next track", "next", "next")):
        spec["buttons"][slot].update(label=label, icon=icon, action={"type": "media", "command": command})
    return {"version": 1, "revision": 1, "active": 0, "panels": [spec]}
def player(name, *options, identity=None):
    """Starts a player, and waits until it is on the bus and PointSlate has asked its name."""
    title = f"--identity '{identity}' " if identity is not None else ""
    sh(f"rm -f /tmp/fake-player-{name}.log"); start(f"python3 $HOME/ps/fake_player.py {name} {title}" + " ".join(options), f"/tmp/fake-{name}.out")
    for _ in range(25):
        if sh(f"busctl --user status org.mpris.MediaPlayer2.{name} > /dev/null 2>&1 && echo up") == "up": break
        time.sleep(.2)
    time.sleep(.8)
def stop(name=""):
    # The dot in brackets keeps this from finding the shell that runs it.
    sh(f"pkill -f 'fake_player[.]py {name}'"); time.sleep(.8)
def asked(name, kind="call"):
    """What PointSlate asked a player since it started: its commands, or with "get" what it read. The desktop asks players too; in a Flatpak, PointSlate's questions come through a proxy."""
    lines = [line.rsplit(" @", 1) for line in sh(f"cat /tmp/fake-player-{name}.log 2>/dev/null").splitlines() if line.startswith(kind + " ")]
    return [line.split(" ", 1)[1] for line, who in lines if who in ("pointslate", "xdg-dbus-proxy")]
def others(name):
    """Who else asked the player anything."""
    return sorted({line.rsplit(" @", 1)[1] for line in sh(f"cat /tmp/fake-player-{name}.log 2>/dev/null").splitlines()} - {"pointslate", "xdg-dbus-proxy"})
def can(name, flag, value): sh(f"gdbus call --session --dest org.mpris.MediaPlayer2.{name} --object-path /org/mpris/MediaPlayer2 --method com.dlnkd.Fake.Set {flag} {value}"); time.sleep(.3)
def start_(*players, access=True):
    """Starts these players and then the panel. With access, the panel is armed afterwards."""
    one_screen(); sh(f"pkill -x pointslate; pkill -x receiver; pkill -x elisa; pkill -f 'fake_player[.]py'; sleep .5; rm -rf {STATE} {CONFIG}; mkdir -p {CONFIG}")
    sh(f"echo {base64.b64encode(json.dumps(panel_file()).encode()).decode()} | base64 -d > {CONFIG}/panels.json")
    subprocess.run(["scp", "-q", *SSH[1:-1], os.path.join(os.path.dirname(__file__), "fake_player.py"), f"{HOST}:ps/"], check=True)
    for args in players: player(*args[:1], *args[2:], identity=args[1] if len(args) > 1 else None)
    start("$HOME/ps/receiver", "$HOME/ps/receiver.log"); time.sleep(2.5); panel(); click(400, 200); time.sleep(.3); p13.count = 0; s = where()
    if access: request("allow"); click(400, 200); arm(s); keys()
    return s
def arm(s): click(*s["status"]); time.sleep(.4)
def tap_(s, tile): click(*s[tile]); time.sleep(.6)
def media():
    """What the three media tiles say, as a screen reader has them, and whether they can be used."""
    got = p10.read(); return [got["tiles"][n] for n in (1, 3, 5)], [got["usable"][n] for n in (1, 3, 5)]
def note(): return p10.read()["note"]
def status(): return p10.read()["status"][0]
def all_say(hint): return ([f"{name}, {hint}" for name in ("Previous track", "Next track", "Play / pause")])
def chooser():
    """The window that asks for a player: its first line, its players and which of them is marked, and whether it can be confirmed. None if it isn't open."""
    nodes = tree(); at = [i for i, n in enumerate(nodes) if n[0] in WINDOWS] + [len(nodes)]
    for a, b in zip(at, at[1:]):
        if nodes[a][2] == "Media player":
            inside = nodes[a:b]; marked = sh("echo " + base64.b64encode(MARKED.encode()).decode() + " | base64 -d | python3 -").split("|")
            return next(n[2] for n in inside if n[0] == "label"), [n[2] for n in inside if n[0] == "radio button"], [m for m in marked if m], [n[1] for n in inside if n[2] == "Use this player" and n[0] == "button"]
MARKED = """import gi; gi.require_version('Atspi', '2.0'); from gi.repository import Atspi; Atspi.set_timeout(800, 800)
def walk(o):
    yield o
    for n in range(o.get_child_count()): yield from walk(o.get_child_at_index(n))
desk = Atspi.get_desktop(0)
print('|'.join(o.get_name() for n in range(desk.get_child_count()) if desk.get_child_at_index(n).get_name() == 'pointslate' for o in walk(desk.get_child_at_index(n)) if o.get_role_name() == 'radio button' and o.get_state_set().contains(Atspi.StateType.CHECKED)))"""
def mark(name):
    """Marks a player in the list, with the keyboard: up to the first one, down to this one, and Space."""
    rows = chooser()[1]
    for _ in rows: key("up"); time.sleep(.05)
    for _ in range(rows.index(name)): key("down"); time.sleep(.05)
    key("spc"); time.sleep(.4)
def secret():
    """Whether what a player claims to play turns up anywhere: on the screen for screen readers, in the log, or in a file."""
    return TITLE in " ".join(names()), sh(f"grep -a -c {TITLE} ps/panel.log; grep -r -l {TITLE} {STATE} {CONFIG} 2>/dev/null | wc -l").split()

def none():
    """T14, no player: an explanation, and nothing is sent, not even a key."""
    s = start_(access=False); ok("no player: the media tiles say so", media(), (all_say("No player"), [False] * 3))
    tap_(s, "play"); ok("preview: a tap says what it would do", note(), "This would ask a media player to play or pause. Nothing was sent. To use it, press Enable.")
    request("allow"); click(400, 200); arm(s); keys(); shot(f"{OUT}/p17-1-none.png")
    for tile, _ in (("play", 0), ("next", 0), ("find", 0)): tap_(s, tile); ok(f"ready, {tile}: the tap explains", (note(), status()), (NO_PLAYER, READY))
    tap_(s, "tile"); ok("no key was pressed in its place, and the next tile works", keys(), CTRL_L)
    ok("no window opened", chooser(), None)

def one():
    """T14, one player: it is named before use, and asked only what the button needs."""
    s = start_(("one", "Fake One")); ok("one player, running before PointSlate: the tiles name it", media(), (all_say("Fake One"), [True] * 3)); shot(f"{OUT}/p17-2-one.png")
    before = asked("one", "get"); ok("to show it, only its name was read", before, ["Identity"])
    tap_(s, "play"); ok("Play / pause asks it", (note(), asked("one"), status()), ("Asked Fake One to play or pause.", ["PlayPause"], READY))
    ok("after asking whether it can, and nothing else", asked("one", "get")[1:], ["CanControl", "PlaybackStatus", "CanPlay"])
    tap_(s, "play"); ok("again: it is playing now, so the question is whether it can pause", (asked("one"), asked("one", "get")[4:]), (["PlayPause"] * 2, ["CanControl", "PlaybackStatus", "CanPause"]))
    tap_(s, "find"); tap_(s, "next"); ok("Next and Previous", (asked("one")[2:], asked("one", "get")[7:], note()), (["Next", "Previous"], ["CanControl", "CanGoNext", "CanControl", "CanGoPrevious"], "Asked Fake One for the previous track."))
    ok("it was never asked for everything at once, or what it plays", (asked("one", "getall"), "Metadata" in asked("one", "get"), secret()), ([], False, (False, ["0", "0"])))
    tap_(s, "tile"); ok("no key went with any of it, and shortcuts work as before", keys(), CTRL_L)
    arm(s); tap_(s, "play"); ok("paused: nothing is asked", (len(asked("one")), status()), (4, PAUSED)); arm(s)
    # One that starts later.
    s = start_(); ok("no player yet", media()[0], all_say("No player")); player("late", identity="  Late\tComer\n")
    ok("a player that starts later is named, in one tidy line", media(), (all_say("Late Comer"), [True] * 3)); tap_(s, "play"); ok("and asked", (asked("late"), note()), (["PlayPause"], "Asked Late Comer to play or pause."))
    s = start_(("quiet", "")); ok("a player without a name of its own goes by its bus name", (media()[0], asked("quiet", "get")), (all_say("quiet"), ["Identity"]))
    s = start_(("long", "A Player With A Very Long Name Indeed")); ok("a long name is cut", media()[0], all_say("A Player With A Very Lo…")); h = seen(shot(f"{OUT}/p17-2-long.png"))
    ok("and doesn't make the panel wider", (h[2] - h[0], h[3] - h[1]), (426, 312)); print("      others that asked a player:", others("long"), flush=True)
    choose("Compact"); h = seen(shot(f"{OUT}/p17-2-long-compact.png")); ok("the smallest panel keeps its size with it too", (media()[0], h[2] - h[0], h[3] - h[1]), (all_say("A Player With A Very Lo…"), 336, 268)); choose("Standard"); arm(s)
    stop("long"); tap_(s, "play"); h = seen(shot(f"{OUT}/p17-2-long-closed.png")); ok("nor does the sentence with its name make it higher", (note(), h[2] - h[0], h[3] - h[1]), (closed("A Player With A Very Lo…"), 426, 312))
    s = start_(("one", "Fake One"), access=False); tap_(s, "find"); ok("preview names the player and sends nothing", (note(), asked("one")), ("This would ask Fake One for the next track. Nothing was sent. To use it, press Enable.", []))

def two():
    """T14, two players: the user has to choose, and can change the choice."""
    s = start_(("one", "Fake One"), ("two", "Fake Two")); ok("two players: the tiles ask for a choice", media()[0], all_say("Choose player"))
    tap_(s, "play"); time.sleep(.8); shot(f"{OUT}/p17-3-choose.png")
    ok("a tap asks which, and sends nothing", (chooser(), asked("one"), asked("two"), keys()), (("Which player are the media buttons for?", ["Fake One", "Fake Two"], [], [False]), [], [], []))
    ok("the panel says why", note(), CHOOSE)
    mark("Fake Two"); ok("marking one makes it possible to confirm", chooser()[2:], (["Fake Two"], [True])); act("Use this player"); time.sleep(.8)
    ok("chosen: the tiles name it, and the panel waits to be armed", (chooser(), media()[0], status()), (None, all_say("Fake Two"), PAUSED))
    arm(s); tap_(s, "play"); tap_(s, "find"); ok("commands go to the chosen one only", (asked("two"), asked("one"), note()), (["PlayPause", "Next"], [], "Asked Fake Two for the next track."))
    player("three", identity="Fake Three"); tap_(s, "play"); ok("a third player changes nothing", (media()[0], asked("two"), asked("three")), (all_say("Fake Two"), ["PlayPause", "Next", "PlayPause"], []))
    act("Panel settings"); time.sleep(1.2); ok("the panel's own window says which player it is", "Media buttons are for Fake Two." in names(), True)
    act("Media player…"); time.sleep(1); ok("and leads to the choice, with the one in use marked", chooser(), ("Which player are the media buttons for?", ["Fake One", "Fake Three", "Fake Two"], ["Fake Two"], [True]))
    mark("Fake One"); act("Use this player"); time.sleep(.8); ok("another choice shows there at once", "Media buttons are for Fake One." in names(), True); act("Close"); time.sleep(.6)
    arm(s); tap_(s, "next"); ok("and the buttons follow it", (media()[0], asked("one"), len(asked("two"))), (all_say("Fake One"), ["Previous"], 3))
    act("Panel settings"); time.sleep(1.2); act("Media player…"); time.sleep(1); mark("Fake Three"); act("Cancel"); time.sleep(.6); act("Close"); time.sleep(.6)
    ok("Cancel changes nothing", media()[0], all_say("Fake One"))
    # A second one before the first was used, and after.
    s = start_(("one", "Fake One")); player("two", identity="Fake Two"); ok("a second player before the first was used: a choice", media()[0], all_say("Choose player"))
    stop("two"); ok("when it leaves again, the one that is left isn't taken for the answer", media()[0], all_say("Choose player"))
    tap_(s, "play"); time.sleep(.8); ok("the list has what is there", chooser()[1], ["Fake One"]); act("Cancel"); time.sleep(.6)
    s = start_(("one", "Fake One")); tap_(s, "play"); player("two", identity="Fake Two"); tap_(s, "play"); ok("a second player after the first was used: nothing changes", (media()[0], asked("one"), asked("two")), (all_say("Fake One"), ["PlayPause"] * 2, []))
    s = start_(("vlc", "Same Name"), ("vlc.instance7", "Same Name")); tap_(s, "play"); time.sleep(.8); ok("two of the same name can be told apart", chooser()[1], ["Same Name (vlc)", "Same Name (vlc.instance7)"]); act("Cancel")

def leaves():
    """T14, the chosen player closes: nothing takes its place, also in the middle of a command."""
    s = start_(("one", "Fake One"), ("two", "Fake Two")); tap_(s, "play"); time.sleep(.8); mark("Fake One"); act("Use this player"); time.sleep(.8); arm(s); tap_(s, "play")
    ok("before: Fake One is chosen and used", (media()[0], asked("one"), asked("two")), (all_say("Fake One"), ["PlayPause"], []))
    stop("one"); ok("it closes: the tiles ask for a choice, and the panel stays ready", (media()[0], status()), (all_say("Choose player"), READY)); shot(f"{OUT}/p17-4-left.png")
    tap_(s, "find"); time.sleep(.8); ok("a tap sends nothing to the other player and no key, and asks", (asked("two"), keys(), chooser(), note()), ([], [], (GONE, ["Fake Two"], [], [False]), closed("Fake One")))
    act("Cancel"); time.sleep(.6); arm(s); ok("without an answer it stays that way", media()[0], all_say("Choose player"))
    stop("two"); ok("nothing is left: the tiles say so", media(), (all_say("No player"), [False] * 3)); tap_(s, "play"); ok("and a tap explains", (note(), chooser()), (closed("Fake One"), None))
    player("one", identity="Fake One"); ok("the same program started again isn't taken for the one that closed", media()[0], all_say("Choose player"))
    tap_(s, "find"); time.sleep(.8); ok("it has to be chosen again, and gets nothing before that", (chooser(), asked("one")), ((GONE, ["Fake One"], [], [False]), []))
    mark("Fake One"); act("Use this player"); time.sleep(.8); arm(s); tap_(s, "find"); ok("then it is asked", (media()[0], asked("one")), (all_say("Fake One"), ["Next"]))
    stop("one"); player("two", identity="Fake Two"); ok("another player alone isn't taken either", media()[0], all_say("Choose player"))
    tap_(s, "play"); time.sleep(.8); mark("Fake Two"); act("Use this player"); time.sleep(.8); arm(s); tap_(s, "play"); ok("until the user chooses it", (media()[0], asked("two")), (all_say("Fake Two"), ["PlayPause"]))
    # In the middle of a command.
    s = start_(("one", "Fake One", "--leave-on Next"), ("two", "Fake Two")); tap_(s, "play"); time.sleep(.8); mark("Fake One"); act("Use this player"); time.sleep(.8); arm(s)
    tap_(s, "find"); time.sleep(.6); ok("it closes on getting Next: said so, with nothing for the other player and no key", (note(), asked("one"), asked("two"), keys()), ("Fake One closed before it answered. It may not have done it.", ["Next"], [], []))
    ok("and the tiles ask for a choice", (media()[0], status()), (all_say("Choose player"), READY))
    tap_(s, "tile"); ok("shortcuts go on working", keys(), CTRL_L)
    # Between pressing and letting go.
    s = start_(("one", "Fake One")); move(*s["play"]); time.sleep(.2); button(True); time.sleep(.2); stop("one"); player("two", identity="Fake Two"); button(False); time.sleep(.6)
    ok("the player is replaced while the button is held: letting go does nothing", (asked("two"), chooser(), media()[0]), ([], None, all_say("Choose player")))
    s = start_(("one", "Fake One")); move(*s["play"]); time.sleep(.2); button(True); time.sleep(.2); player("two", identity="Fake Two"); button(False); time.sleep(.6)
    ok("a second player arrives while the button is held: the same", (asked("one"), asked("two"), chooser(), media()[0]), ([], [], None, all_say("Choose player")))

def handover():
    """T14: a second copy of a player gets the first one's bus name when that closes. It isn't taken for the first."""
    s = start_(("vlc", "First Copy")); tap_(s, "play"); ok("before: the first copy is used", (media()[0], asked("vlc")), (all_say("First Copy"), ["PlayPause"]))
    sh("rm -f /tmp/fake-player-second.log"); start("python3 $HOME/ps/fake_player.py vlc --identity 'Second Copy' --queue --log /tmp/fake-player-second.log", "/tmp/fake-vlc2.out")
    for _ in range(25):
        if sh("busctl --user call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus ListQueuedOwners s org.mpris.MediaPlayer2.vlc | grep -o ':[0-9.]*' | wc -l") == "2": break
        time.sleep(.2)
    ok("a second copy waits for the name", (media()[0], sh("busctl --user call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus ListQueuedOwners s org.mpris.MediaPlayer2.vlc | grep -o ':[0-9.]*' | wc -l")), (all_say("First Copy"), "2"))
    move(*s["play"]); time.sleep(.2); button(True); time.sleep(.2); sh("pkill -f 'fake_player[.]py vlc --identity First'"); time.sleep(1.2); button(False); time.sleep(.6)
    ok("the first closes while a button is held: the second has the name, and gets nothing", (sh("pgrep -f -c 'fake_player[.]py vlc'"), asked("second"), media()[0], chooser()), ("1", [], all_say("Choose player"), None))
    tap_(s, "play"); time.sleep(.8); ok("a tap asks, and sends nothing", (chooser(), asked("second")), ((GONE, ["Second Copy"], [], [False]), []))
    mark("Second Copy"); act("Use this player"); time.sleep(.8); arm(s); tap_(s, "play"); ok("once chosen, the second copy is asked", (media()[0], asked("second"), asked("vlc")), (all_say("Second Copy"), ["PlayPause"], ["PlayPause"]))

    # With the list open and the first copy marked in it.
    s = start_(("vlc", "Same Name")); tap_(s, "play"); act("Panel settings"); time.sleep(1.2); act("Media player…"); time.sleep(1); ok("the player in use is marked in the list", chooser()[1:], (["Same Name"], ["Same Name"], [True]))
    start("python3 $HOME/ps/fake_player.py vlc --identity 'Same Name' --queue --log /tmp/fake-player-second.log", "/tmp/fake-vlc2.out"); time.sleep(1.5); sh("pkill -o -f 'fake_player[.]py vlc --identity Same'"); time.sleep(1.5)
    ok("its name goes to a copy that looks the same: the mark is gone, and nothing can be confirmed", (sh("pgrep -f -c 'fake_player[.]py vlc'"), chooser()), ("1", (GONE, ["Same Name"], [], [False])))
    act("Cancel"); time.sleep(.5); act("Close"); time.sleep(.5)
    # The list by keyboard, when a player starts while it is open.
    s = start_(); act("Panel settings"); time.sleep(1.2); act("Media player…"); time.sleep(1); ok("no player: the list is empty", chooser(), ("No media player is open. Open one, and it will be listed here.", [], [], [False]))
    player("one", identity="Fake One"); key("shift", "tab"); time.sleep(.2); key("spc"); time.sleep(.4); ok("one starts: the keyboard reaches it from the buttons", chooser(), ("Which player are the media buttons for?", ["Fake One"], ["Fake One"], [True])); act("Cancel"); time.sleep(.5); act("Close")

def cannot():
    """T14, a command the player doesn't take: it isn't sent, and nothing else is."""
    s = start_(("one", "Fake One", "--no next")); tap_(s, "find"); shot(f"{OUT}/p17-5-cannot.png")
    ok("Next on a player that can't: said so, and not sent", (note(), asked("one"), keys(), status()), ("Fake One can't go to the next track right now. Nothing was sent.", [], [], READY))
    tap_(s, "next"); tap_(s, "play"); ok("what it can do still works", asked("one"), ["Previous", "PlayPause"])
    can("one", "CanGoNext", "true"); tap_(s, "find"); ok("it is asked each time: once it can, Next is sent", (asked("one")[2:], note()), (["Next"], "Asked Fake One for the next track."))
    can("one", "CanGoPrevious", "false"); tap_(s, "next"); ok("and Previous isn't, once it can't", (asked("one")[3:], note()), ([], "Fake One can't go to the previous track right now. Nothing was sent."))
    s = start_(("one", "Fake One", "--no control")); tap_(s, "play"); tap_(s, "find"); tap_(s, "next")
    ok("a player that can't be controlled gets nothing", (asked("one"), note()), ([], "Fake One can't go to the previous track right now. Nothing was sent."))
    s = start_(("one", "Fake One", "--no pause", "--status Playing")); tap_(s, "play"); ok("playing, and can't pause: not sent", (asked("one"), note()), ([], "Fake One can't play or pause right now. Nothing was sent."))
    s = start_(("one", "Fake One", "--no play", "--status Playing")); tap_(s, "play"); ok("playing, and can pause: sent", asked("one"), ["PlayPause"])
    s = start_(("one", "Fake One", "--refuse Previous")); tap_(s, "next"); ok("a player that answers with an error", (note(), status()), ("Fake One answered with an error. It may not have done it.", READY))
    s = start_(("one", "Fake One", "--silent-on Next")); click(*s["find"]); time.sleep(.5); click(*s["play"]); time.sleep(3)
    ok("a player that doesn't answer: a tap in the meantime is ignored", (asked("one"), [line.split(": ", 1)[1] for line in log("^tap ")][-2:]), (["Next"], ["Still sending the last one. This tap was ignored.", "Fake One didn't answer. It may not have done it."]))
    ok("after two seconds the panel says so", (note(), status()), ("Fake One didn't answer. It may not have done it.", READY)); tap_(s, "play"); ok("and goes on", asked("one"), ["Next", "PlayPause"])
    tap_(s, "tile"); ok("no key in any of it", keys(), CTRL_L)
    # A player that takes a second for each answer, and a panel that is paused before it has answered.
    last = lambda: [line.split(": ", 1)[1] for line in log("^tap ")][-1]
    s = start_(("one", "Fake One", "--slow 1")); click(*s["find"]); time.sleep(.5); arm(s); time.sleep(3)
    ok("paused while the player was still asked what it can do: not sent", (asked("one"), last(), status()), ([], "The panel stopped being ready before this could go out. Nothing was sent.", PAUSED)); arm(s)
    click(*s["find"]); time.sleep(.4); arm(s); arm(s); time.sleep(3); ok("paused and armed again in that time: still not sent", (asked("one"), last(), status()), ([], "The panel stopped being ready before this could go out. Nothing was sent.", READY))
    tap_(s, "find"); time.sleep(2.5); ok("left alone, the slow player gets it", (asked("one"), last()), (["Next"], "Asked Fake One for the next track."))

def real():
    """A real player: Elisa, with a tone to play."""
    s = start_(); sh("python3 -c \"import wave,struct,math; w=wave.open('/tmp/p17-tone.wav','w'); w.setnchannels(1); w.setsampwidth(2); w.setframerate(8000); w.writeframes(b''.join(struct.pack('<h', int(3000*math.sin(i/6))) for i in range(8000*120))); w.close()\"")
    start("elisa /tmp/p17-tone.wav", "/tmp/p17-elisa.out"); time.sleep(8); click(400, 200); time.sleep(.5); shot(f"{OUT}/p17-6-elisa.png"); ok("the panel is still ready with Elisa's window open", status(), READY)
    state = lambda: sh("busctl --user get-property org.mpris.MediaPlayer2.elisa /org/mpris/MediaPlayer2 org.mpris.MediaPlayer2.Player PlaybackStatus").strip()
    ok("Elisa is named on the tiles", media()[0], all_say("Elisa")); before = state(); print("      Elisa before:", before, flush=True)
    tap_(s, "play"); time.sleep(1.2); after = state(); print("      Elisa after:", after, "|", note(), flush=True)
    ok("Play / pause changes what Elisa does, or says that Elisa can't", (note() == "Asked Elisa to play or pause." and after != before) or (note() == "Elisa can't play or pause right now. Nothing was sent." and after == before), True)
    tap_(s, "play"); time.sleep(1.2); print("      Elisa after a second one:", state(), "|", note(), flush=True)
    tap_(s, "find"); time.sleep(.8); print("      Next:", note(), flush=True); ok("Next is sent or refused by what Elisa says it can do", note() in ("Asked Elisa for the next track.", "Elisa can't go to the next track right now. Nothing was sent."), True)
    sh("pkill -x elisa"); time.sleep(1.5); ok("Elisa closes: the tiles stop", media(), (all_say("No player"), [False] * 3)); tap_(s, "play"); ok("and a tap explains", note(), closed("Elisa"))
    ok("no key in any of it", keys(), [])

parts = {"none": none, "one": one, "two": two, "leaves": leaves, "handover": handover, "cannot": cannot, "real": real}
__all__ = exports(parts)
if __name__ == "__main__":
    try: run(parts, sys.argv[1:])
    # Its panel isn't the one that other checks expect to find.
    finally: sh(f"pkill -x elisa; pkill -f 'fake_player[.]py'; pkill -x pointslate; rm -rf {CONFIG}"); one_screen()
