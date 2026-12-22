//! Which media player a button's command goes to, and whether it may go.
//!
//! A command only ever goes to a player whose name the user has seen on the buttons or picked from a list. When that
//! player goes away, nothing takes its place by itself, not even the same program started again: the buttons stop
//! until the user picks. Nothing here is saved, and nothing but a player's name is ever looked at: not what it plays.

use crate::profile::{Media, is_unsafe};

/// What every player's name on the session bus starts with.
pub const PREFIX: &str = "org.mpris.MediaPlayer2.";

/// The most characters of a player's name that are shown.
pub const NAME_LENGTH: usize = 24;

/// A media player that is running.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Player {
    /// Its name on the bus, which tells running players apart: "org.mpris.MediaPlayer2.elisa".
    pub name: String,
    /// Its connection to the bus, such as ":1.42". The bus never gives the same one twice, so this is what tells a
    /// player from one that has its name later.
    pub owner: String,
    /// What it calls itself, made safe to show: see [`shown`].
    pub title: String,
}

impl Player {
    /// None unless `name` is the bus name of a media player.
    pub fn new(name: &str, owner: &str, identity: &str) -> Option<Self> {
        let rest = name.strip_prefix(PREFIX)?;
        (!rest.is_empty()).then(|| Self { name: name.to_owned(), owner: owner.to_owned(), title: shown(identity, rest) })
    }

    fn is(&self, other: &Self) -> bool {
        self.name == other.name && self.owner == other.owner
    }
}

/// Characters that take no room, which could make a name look empty or like another one.
const fn is_invisible(c: char) -> bool {
    matches!(c, '\u{ad}' | '\u{61c}' | '\u{200b}'..='\u{200f}' | '\u{2060}'..='\u{2064}' | '\u{feff}')
}

/// A player's name as PointSlate shows it. It comes from another program, so it is cut to one short line of ordinary
/// characters. A player that calls itself nothing gets the part of its bus name that says which one it is.
pub fn shown(identity: &str, rest: &str) -> String {
    let mut name = clean(identity);
    if name.is_empty() {
        name = clean(rest);
    }
    if name.chars().count() > NAME_LENGTH {
        name = name.chars().take(NAME_LENGTH - 1).chain(['…']).collect();
    }
    name
}

/// One line of what can be seen.
fn clean(text: &str) -> String {
    let plain: String = text.chars().filter(|&c| c.is_whitespace() || !(is_unsafe(c) || is_invisible(c))).collect();
    plain.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What a player says it can do, and whether it is playing, read right before a command.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flags {
    pub control: bool,
    pub next: bool,
    pub previous: bool,
    pub play: bool,
    pub pause: bool,
    pub playing: bool,
}

impl Flags {
    /// Whether the player takes this command now. One that says no is never sent it, and nothing else instead.
    pub const fn allow(self, command: Media) -> bool {
        self.control
            && match command {
                Media::Next => self.next,
                Media::Previous => self.previous,
                // What this does depends on what the player is doing.
                Media::PlayPause => {
                    if self.playing {
                        self.pause
                    } else {
                        self.play
                    }
                }
            }
    }
}

/// What the media buttons can do at the moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State<'a> {
    /// No player is running, and none is missed.
    Nothing,
    /// The buttons show this player's name, and a command goes to it.
    Ready(&'a Player),
    /// The user has to pick one of the players that are running.
    Choose,
    /// The player that the buttons were for is gone. `others` says whether there is anything to pick instead, which
    /// can be the same program, started again.
    Missing { title: &'a str, others: bool },
}

/// The players that are running, and the one that the buttons are for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Players {
    /// In the order of their bus names.
    running: Vec<Player>,
    target: Option<Player>,
    /// Whether the user picked the target or sent it a command. Until then it is only the one player there was.
    confirmed: bool,
    /// Set once there was more than one to pick from. After that, a single one that is left isn't taken for the answer:
    /// the user may be about to pick the other.
    asked: bool,
    /// Goes up whenever a tap that is under way could now mean something else.
    turn: u64,
}

impl Players {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn running(&self) -> &[Player] {
        &self.running
    }

    pub fn state(&self) -> State<'_> {
        match &self.target {
            Some(target) => match self.running.iter().find(|player| player.is(target)) {
                Some(player) => State::Ready(player),
                None => State::Missing { title: &target.title, others: !self.running.is_empty() },
            },
            None if self.running.is_empty() => State::Nothing,
            None => State::Choose,
        }
    }

    /// The player that the buttons are for, running or not.
    pub fn target(&self) -> Option<&Player> {
        self.target.as_ref()
    }

    /// A number that is different after anything changed that a tap depends on. A tap that began before the change
    /// must not be carried out after it.
    pub const fn turn(&self) -> u64 {
        self.turn
    }

    /// A player started, one that is known has a new name for itself, or its bus name went to another player.
    pub fn appeared(&mut self, player: Player) {
        let before = self.picture();
        self.running.retain(|other| other.name != player.name);
        let at = self.running.partition_point(|other| other.name < player.name);
        self.running.insert(at, player);
        self.settle();
        self.changed(&before);
    }

    /// A player is gone. Nothing takes its place.
    pub fn vanished(&mut self, name: &str) {
        let before = self.picture();
        self.running.retain(|player| player.name != name);
        self.settle();
        self.changed(&before);
    }

    /// The user picked a player from the list: the one that had this bus name and this connection when the list was
    /// shown. False if that one isn't running any more, also if another has its name now, and then nothing changes.
    pub fn choose(&mut self, name: &str, owner: &str) -> bool {
        let Some(player) = self.running.iter().find(|player| player.name == name && player.owner == owner) else { return false };
        let before = self.picture();
        self.target = Some(player.clone());
        (self.confirmed, self.asked) = (true, false);
        self.changed(&before);
        true
    }

    /// A command went to the player at this connection, which the user saw named on the button. If that is still the
    /// target, it is their choice from now on.
    pub fn used(&mut self, owner: &str) {
        if matches!(self.state(), State::Ready(player) if player.owner == owner) {
            self.confirmed = true;
        }
    }

    /// Works out the target after the players changed, where the rules allow one without asking.
    fn settle(&mut self) {
        match &self.target {
            // The one player there was got company before it was used: now the user has to say which.
            Some(target) if !self.confirmed && self.running.len() > 1 && self.running.iter().any(|player| player.is(target)) => {
                self.target = None;
            }
            // A target that is gone stays the target: the buttons wait for the user.
            Some(_) => {}
            None => {}
        }
        if self.target.is_none() {
            match self.running.as_slice() {
                [] => self.asked = false,
                // The only player, with nothing else that the user could have meant.
                [only] if !self.asked => self.target = Some(only.clone()),
                _ => self.asked = true,
            }
        }
        // The name that is shown follows what the target calls itself now.
        if let Some(target) = &mut self.target
            && let Some(player) = self.running.iter().find(|player| player.is(target))
        {
            target.title.clone_from(&player.title);
        }
    }

    /// What a tap depends on: which player a command would go to and whether it would go.
    fn picture(&self) -> (Option<(String, String)>, bool, bool) {
        let ready = matches!(self.state(), State::Ready(_));
        let target = self.target.as_ref().map(|target| (target.name.clone(), target.owner.clone()));
        (target, ready, self.target.is_none() && !self.running.is_empty())
    }

    fn changed(&mut self, before: &(Option<(String, String)>, bool, bool)) {
        if *before != self.picture() {
            self.turn += 1;
        }
    }
}

/// The players as a list to pick from: their names, with the part of the bus name that tells two of the same name apart.
pub fn choices(players: &[Player]) -> Vec<String> {
    players
        .iter()
        .map(|player| {
            let twice = players.iter().filter(|other| other.title == player.title).count() > 1;
            let rest = clean(player.name.strip_prefix(PREFIX).unwrap_or(&player.name));
            // Such names differ at the end.
            let count = rest.chars().count();
            let rest: String =
                if count > NAME_LENGTH { ['…'].into_iter().chain(rest.chars().skip(count + 1 - NAME_LENGTH)).collect() } else { rest };
            if twice && rest != player.title { format!("{} ({rest})", player.title) } else { player.title.clone() }
        })
        .collect()
}
