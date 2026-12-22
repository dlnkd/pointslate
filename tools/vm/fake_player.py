#!/usr/bin/env python3
"""A media player that plays nothing. It answers on the session bus the way MPRIS players do, and writes down everything
it is asked, so a check can say what PointSlate sent and what it read.

    fake_player.py NAME [--identity TEXT] [--no next,previous,play,pause,control] [--status Playing|Paused|Stopped]
                        [--leave-on Next] [--silent-on Next] [--refuse Next] [--slow SECONDS] [--queue] [--log FILE]

NAME is the last part of the bus name: "one" is org.mpris.MediaPlayer2.one. Each line of the log is one thing that was
asked, and the program that asked: "call Next @pointslate", "get CanGoNext @pointslate", "getall org.mpris.MediaPlayer2.Player
@plasmashell". The desktop asks players things too. In a Flatpak, PointSlate's questions come from "xdg-dbus-proxy". The title it
claims to play is TITLE below, which must never turn up anywhere in PointSlate.

While it runs, a check changes what it can do with:

    gdbus call --session --dest org.mpris.MediaPlayer2.NAME --object-path /org/mpris/MediaPlayer2 \
        --method com.dlnkd.Fake.Set CanGoNext false
"""
import argparse
import os
import sys
import time

import dbus
import dbus.mainloop.glib
import dbus.service
from gi.repository import GLib

ROOT = "org.mpris.MediaPlayer2"
PLAYER = "org.mpris.MediaPlayer2.Player"
PROPERTIES = "org.freedesktop.DBus.Properties"
FAKE = "com.dlnkd.Fake"
PATH = "/org/mpris/MediaPlayer2"
TITLE = "Zanzibar Quokka Serenade"

FLAGS = {"next": "CanGoNext", "previous": "CanGoPrevious", "play": "CanPlay", "pause": "CanPause", "control": "CanControl"}


class Player(dbus.service.Object):
    def __init__(self, bus, args):
        super().__init__(bus, PATH)
        self.bus, self.args, self.who = bus, args, {}
        self.root = {"Identity": args.identity, "CanQuit": False, "CanRaise": False, "HasTrackList": False, "DesktopEntry": "fake", "SupportedUriSchemes": dbus.Array([], signature="s"), "SupportedMimeTypes": dbus.Array([], signature="s")}
        self.player = {
            "PlaybackStatus": args.status,
            "Rate": 1.0,
            "Metadata": dbus.Dictionary({"xesam:title": TITLE, "mpris:trackid": dbus.ObjectPath("/fake/1")}, signature="sv"),
            "Volume": 1.0,
            "Position": dbus.Int64(0),
            "MinimumRate": 1.0,
            "MaximumRate": 1.0,
            "CanSeek": False,
            **{name: key not in args.no for key, name in FLAGS.items()},
        }

    def note(self, line, sender):
        if sender not in self.who:
            try:
                pid = self.bus.get_object("org.freedesktop.DBus", "/org/freedesktop/DBus").GetConnectionUnixProcessID(sender, dbus_interface="org.freedesktop.DBus")
                self.who[sender] = open(f"/proc/{int(pid)}/comm").read().strip()
            except Exception:
                self.who[sender] = "unknown"
        with open(self.args.log, "a") as log:
            log.write(f"{line} @{self.who[sender]}\n")

    def call(self, name, sender):
        self.note(f"call {name}", sender)
        if name == self.args.leave_on:
            # Gone in the middle of the command, with no answer.
            os._exit(0)
        if name == self.args.refuse:
            raise dbus.exceptions.DBusException("Not now", name="org.mpris.MediaPlayer2.Player.Error.Failed")
        if name == "PlayPause":
            self.set("PlaybackStatus", "Paused" if self.player["PlaybackStatus"] == "Playing" else "Playing")
        elif name == "Play":
            self.set("PlaybackStatus", "Playing")
        elif name in ("Pause", "Stop"):
            self.set("PlaybackStatus", "Paused" if name == "Pause" else "Stopped")

    def set(self, name, value):
        self.player[name] = value
        self.PropertiesChanged(PLAYER, {name: value}, [])

    def answer(self, name, sender, reply, error):
        self.call(name, sender)
        if name != self.args.silent_on:
            reply()
        # Otherwise the answer never comes, and the one who asked is left waiting.

    @dbus.service.method(PLAYER, sender_keyword="sender", async_callbacks=("reply", "error"))
    def Next(self, reply, error, sender=None):
        self.answer("Next", sender, reply, error)

    @dbus.service.method(PLAYER, sender_keyword="sender", async_callbacks=("reply", "error"))
    def Previous(self, reply, error, sender=None):
        self.answer("Previous", sender, reply, error)

    @dbus.service.method(PLAYER, sender_keyword="sender", async_callbacks=("reply", "error"))
    def PlayPause(self, reply, error, sender=None):
        self.answer("PlayPause", sender, reply, error)

    @dbus.service.method(PLAYER, sender_keyword="sender", async_callbacks=("reply", "error"))
    def Play(self, reply, error, sender=None):
        self.answer("Play", sender, reply, error)

    @dbus.service.method(PLAYER, sender_keyword="sender", async_callbacks=("reply", "error"))
    def Pause(self, reply, error, sender=None):
        self.answer("Pause", sender, reply, error)

    @dbus.service.method(PLAYER, sender_keyword="sender", async_callbacks=("reply", "error"))
    def Stop(self, reply, error, sender=None):
        self.answer("Stop", sender, reply, error)

    @dbus.service.method(PROPERTIES, in_signature="ss", out_signature="v", sender_keyword="sender")
    def Get(self, interface, name, sender=None):
        self.note(f"get {name}", sender)
        if interface == PLAYER:
            # Nothing else is answered meanwhile, as with a player that is busy.
            time.sleep(self.args.slow)
        return {ROOT: self.root, PLAYER: self.player}[interface][name]

    @dbus.service.method(PROPERTIES, in_signature="s", out_signature="a{sv}", sender_keyword="sender")
    def GetAll(self, interface, sender=None):
        self.note(f"getall {interface}", sender)
        return {ROOT: self.root, PLAYER: self.player}[interface]

    @dbus.service.signal(PROPERTIES, signature="sa{sv}as")
    def PropertiesChanged(self, interface, changed, invalidated):
        pass

    @dbus.service.method(FAKE, in_signature="ss")
    def Set(self, name, value):
        """For the check, and not written down: it isn't something PointSlate asked."""
        self.set(name, {"true": True, "false": False}.get(value, value))


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("name")
    parser.add_argument("--identity")
    parser.add_argument("--no", default="", type=lambda text: [part for part in text.split(",") if part])
    parser.add_argument("--status", default="Paused", choices=["Playing", "Paused", "Stopped"])
    parser.add_argument("--leave-on")
    parser.add_argument("--silent-on")
    parser.add_argument("--refuse")
    parser.add_argument("--log")
    parser.add_argument("--slow", type=float, default=0, help="seconds to take for each answer about what it can do")
    parser.add_argument("--queue", action="store_true", help="wait for the name if another player has it, as a second copy of a player does")
    args = parser.parse_args()
    if args.identity is None:
        args.identity = args.name
    args.log = args.log or f"/tmp/fake-player-{args.name}.log"
    for flag in args.no:
        if flag not in FLAGS:
            sys.exit(f"--no takes {', '.join(FLAGS)}")

    dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
    bus = dbus.SessionBus()
    # Kept until the end: letting go of it gives the name up.
    name = dbus.service.BusName(f"{ROOT}.{args.name}", bus, do_not_queue=not args.queue)
    player = Player(bus, args)
    open(args.log, "a").close()
    GLib.MainLoop().run()
    del name, player


if __name__ == "__main__":
    main()
