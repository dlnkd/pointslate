//! Which player the media buttons are for, and that nothing ever takes a player's place by itself.

use pointslate_core::media::{Flags, NAME_LENGTH, Player, Players, State, choices, shown};
use pointslate_core::profile::Media;

/// A player on its first connection.
fn player(name: &str) -> Player {
    again(name, 1)
}

/// The program started for the nth time: the same bus name, on another connection.
fn again(name: &str, n: u8) -> Player {
    Player::new(&bus(name), &format!(":1.{name}{n}"), name).expect("a player's name")
}

fn bus(name: &str) -> String {
    format!("org.mpris.MediaPlayer2.{name}")
}

/// The name on the buttons, if a command would go anywhere.
fn ready(players: &Players) -> Option<&str> {
    match players.state() {
        State::Ready(player) => Some(&player.title),
        _ => None,
    }
}

#[test]
fn only_media_players_are_players() {
    assert!(Player::new("org.mpris.MediaPlayer2.vlc", ":1.7", "VLC").is_some());
    for name in
        ["org.mpris.MediaPlayer2.", "org.mpris.MediaPlayer2", "org.kde.plasmashell", "", ":1.42", "com.example.org.mpris.MediaPlayer2.vlc"]
    {
        assert_eq!(Player::new(name, ":1.7", "VLC"), None, "{name}");
    }
}

#[test]
fn a_name_from_another_program_is_made_safe_to_show() {
    assert_eq!(shown("Elisa", "elisa"), "Elisa");
    assert_eq!(shown("  VLC \n media\tplayer  ", "vlc"), "VLC media player");
    assert_eq!(shown("", "elisa"), "elisa");
    assert_eq!(shown(" \u{1b}\n ", "firefox.instance_1_23"), "firefox.instance_1_23");
    // Nothing that could run into the text next to it, or turn it around.
    assert_eq!(shown("A\u{0}B\u{1b}[31mC\u{202e}D\u{2066}E\u{7f}", "x"), "AB[31mCDE");
    let long = shown(&"é".repeat(60), "x");
    assert_eq!(long.chars().count(), NAME_LENGTH);
    assert!(long.ends_with('…'));
    assert_eq!(shown(&"a".repeat(NAME_LENGTH), "x"), "a".repeat(NAME_LENGTH));
    assert_eq!(shown("", ""), "");
    // A name of nothing that can be seen is no name.
    assert_eq!(shown("\u{200b}\u{200e}\u{feff}\u{2060}\u{ad}", "elisa"), "elisa");
    assert_eq!(shown("El\u{200b}isa\u{200f}", "x"), "Elisa");
}

#[test]
fn a_command_needs_the_player_to_say_it_can() {
    let all = Flags { control: true, next: true, previous: true, play: true, pause: true, playing: false };
    for &command in Media::ALL {
        assert!(all.allow(command));
        // A player that can't be controlled takes nothing, whatever else it says.
        assert!(!Flags { control: false, ..all }.allow(command));
        assert!(!Flags::default().allow(command));
    }
    assert!(!Flags { next: false, ..all }.allow(Media::Next));
    assert!(Flags { next: false, ..all }.allow(Media::Previous));
    assert!(!Flags { previous: false, ..all }.allow(Media::Previous));
    assert!(Flags { previous: false, ..all }.allow(Media::Next));
    // Play / pause is one or the other, by what the player is doing.
    assert!(Flags { pause: false, ..all }.allow(Media::PlayPause));
    assert!(!Flags { play: false, ..all }.allow(Media::PlayPause));
    assert!(Flags { play: false, playing: true, ..all }.allow(Media::PlayPause));
    assert!(!Flags { pause: false, playing: true, ..all }.allow(Media::PlayPause));
}

#[test]
fn with_no_player_there_is_nothing_to_use() {
    let players = Players::new();
    assert_eq!(players.state(), State::Nothing);
    assert_eq!(players.target(), None);
    assert!(players.running().is_empty());
}

#[test]
fn the_only_player_is_named_and_used() {
    let mut players = Players::new();
    players.appeared(player("elisa"));
    assert_eq!(ready(&players), Some("elisa"));
    assert_eq!(players.target(), Some(&player("elisa")));
}

#[test]
fn several_players_need_a_choice() {
    let mut players = Players::new();
    players.appeared(player("vlc"));
    players.appeared(player("elisa"));
    assert_eq!(players.state(), State::Choose);
    assert_eq!(players.running().iter().map(|player| player.title.as_str()).collect::<Vec<_>>(), ["elisa", "vlc"]);
    assert!(players.choose(&bus("vlc"), ":1.vlc1"));
    assert_eq!(ready(&players), Some("vlc"));
    // Later ones change nothing.
    players.appeared(player("haruna"));
    assert_eq!(ready(&players), Some("vlc"));
    assert!(players.choose(&bus("haruna"), ":1.haruna1"));
    assert_eq!(ready(&players), Some("haruna"));
}

#[test]
fn a_player_that_is_not_running_can_not_be_chosen() {
    let mut players = Players::new();
    players.appeared(player("elisa"));
    let before = players.clone();
    assert!(!players.choose(&bus("vlc"), ":1.vlc1"));
    assert!(!players.choose("elisa", ":1.elisa1"));
    // Not the one that had the name when the list was shown.
    assert!(!players.choose(&bus("elisa"), ":1.elisa2"));
    assert_eq!(players, before);
}

#[test]
fn a_second_player_before_the_first_was_used_asks() {
    let mut players = Players::new();
    players.appeared(player("elisa"));
    players.appeared(player("vlc"));
    assert_eq!(players.state(), State::Choose);
}

#[test]
fn a_second_player_after_the_first_was_used_changes_nothing() {
    let mut players = Players::new();
    players.appeared(player("elisa"));
    // Not by news of a command to somebody else.
    players.used(":1.vlc1");
    players.appeared(player("vlc"));
    assert_eq!(players.state(), State::Choose);
    let mut players = Players::new();
    players.appeared(player("elisa"));
    players.used(":1.elisa1");
    players.appeared(player("vlc"));
    assert_eq!(ready(&players), Some("elisa"));
}

#[test]
fn when_one_of_two_leaves_before_the_choice_the_other_is_not_taken() {
    let mut players = Players::new();
    players.appeared(player("elisa"));
    players.appeared(player("vlc"));
    players.vanished(&bus("elisa"));
    // The user may have been about to pick the one that left.
    assert_eq!(players.state(), State::Choose);
    assert_eq!(choices(players.running()), ["vlc"]);
    // Once nothing is left, it starts over.
    players.vanished(&bus("vlc"));
    assert_eq!(players.state(), State::Nothing);
    players.appeared(player("vlc"));
    assert_eq!(ready(&players), Some("vlc"));
}

#[test]
fn nothing_takes_the_place_of_a_player_that_left() {
    for used in [false, true] {
        let mut players = Players::new();
        players.appeared(player("elisa"));
        if used {
            players.used(":1.elisa1");
        }
        players.vanished(&bus("elisa"));
        assert_eq!(players.state(), State::Missing { title: "elisa", others: false }, "used: {used}");
        players.appeared(player("vlc"));
        assert_eq!(players.state(), State::Missing { title: "elisa", others: true }, "used: {used}");
        players.appeared(player("haruna"));
        players.vanished(&bus("vlc"));
        players.vanished(&bus("haruna"));
        assert_eq!(players.state(), State::Missing { title: "elisa", others: false }, "used: {used}");
        // Only the user changes it.
        players.appeared(player("vlc"));
        assert!(players.choose(&bus("vlc"), ":1.vlc1"));
        assert_eq!(ready(&players), Some("vlc"));
    }
}

#[test]
fn the_same_program_started_again_is_not_the_player_that_left() {
    for used in [false, true] {
        let mut players = Players::new();
        players.appeared(player("elisa"));
        if used {
            players.used(":1.elisa1");
        }
        players.vanished(&bus("elisa"));
        players.appeared(again("elisa", 2));
        assert_eq!(players.state(), State::Missing { title: "elisa", others: true }, "used: {used}");
        assert_eq!(choices(players.running()), ["elisa"]);
        assert!(!players.choose(&bus("elisa"), ":1.elisa1"), "the one that closed can't be chosen");
        assert!(players.choose(&bus("elisa"), ":1.elisa2"));
        assert_eq!(players.state(), State::Ready(&again("elisa", 2)));
    }
}

#[test]
fn a_bus_name_that_goes_to_another_player_is_not_followed() {
    // Two of the same program: the second one waits for the name of the first, and gets it the moment the first leaves.
    for used in [false, true] {
        let mut players = Players::new();
        players.appeared(player("vlc"));
        if used {
            players.used(":1.vlc1");
        }
        let turn = players.turn();
        players.appeared(again("vlc", 2));
        assert_eq!(players.state(), State::Missing { title: "vlc", others: true }, "used: {used}");
        assert_ne!(players.turn(), turn, "a tap under way was for the one that left");
        assert_eq!(players.running(), [again("vlc", 2)]);
        // News of the command that went to the first one doesn't make the second one the choice.
        players.used(":1.vlc1");
        players.used(":1.vlc2");
        assert_eq!(players.state(), State::Missing { title: "vlc", others: true });
    }
}

#[test]
fn a_player_can_change_what_it_calls_itself() {
    let mut players = Players::new();
    players.appeared(player("elisa"));
    players.used(":1.elisa1");
    players.appeared(Player::new(&bus("elisa"), ":1.elisa1", "Elisa Music").expect("a player"));
    assert_eq!(players.running().len(), 1);
    assert_eq!(ready(&players), Some("Elisa Music"));
    players.vanished(&bus("elisa"));
    assert_eq!(players.state(), State::Missing { title: "Elisa Music", others: false });
}

#[test]
fn a_tap_that_began_before_a_change_can_be_told() {
    let mut players = Players::new();
    let mut last = players.turn();
    let mut turned = |players: &Players| {
        let turned = players.turn() != last;
        last = players.turn();
        turned
    };
    players.appeared(player("elisa"));
    assert!(turned(&players), "nothing to use, then a player");
    players.appeared(player("elisa"));
    assert!(!turned(&players), "the same again");
    players.used(":1.elisa1");
    assert!(!turned(&players), "using it");
    players.appeared(player("vlc"));
    assert!(!turned(&players), "another one, which changes nothing");
    players.vanished(&bus("vlc"));
    assert!(!turned(&players));
    players.vanished(&bus("elisa"));
    assert!(turned(&players), "the target left");
    players.appeared(player("vlc"));
    assert!(!turned(&players), "another one, while the target is missed");
    assert!(players.choose(&bus("vlc"), ":1.vlc1"));
    assert!(turned(&players), "a new target");
    assert!(players.choose(&bus("vlc"), ":1.vlc1"));
    assert!(!turned(&players), "the same target");
    assert!(!players.choose(&bus("elisa"), ":1.elisa1"));
    assert!(!turned(&players), "a choice that wasn't one");

    let mut players = Players::new();
    players.appeared(player("elisa"));
    let before = players.turn();
    players.appeared(player("vlc"));
    assert_ne!(players.turn(), before, "one to use, then two to pick from");
    let before = players.turn();
    players.vanished(&bus("elisa"));
    players.vanished(&bus("vlc"));
    assert_ne!(players.turn(), before, "something to pick from, then nothing");
}

#[test]
fn players_of_the_same_name_can_be_told_apart() {
    let vlc = |name: &str| Player::new(&bus(name), ":1.7", "VLC media player").expect("a player");
    assert_eq!(
        choices(&[vlc("vlc"), vlc("vlc.instance7389"), player("elisa")]),
        ["VLC media player (vlc)", "VLC media player (vlc.instance7389)", "elisa"]
    );
    assert_eq!(choices(&[player("elisa"), player("vlc")]), ["elisa", "vlc"]);
    assert_eq!(choices(&[]), Vec::<String>::new());
    // Long names differ at the end, so that is the part that is kept.
    let long = |n: u8| vlc(&format!("org.example.a.very.long.player.name.instance{n}"));
    assert_eq!(
        choices(&[long(1), long(2)]),
        ["VLC media player (…g.player.name.instance1)", "VLC media player (…g.player.name.instance2)"]
    );
}
