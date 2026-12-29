//! Media players on the session bus, as MPRIS has them: which ones are running, and one command at a time for one of
//! them.
//!
//! A command goes to the connection that had the player's name when it was found. If that player closes, the command
//! fails: nothing that takes the name afterwards can get it. A player is asked what it calls itself, whether it can do
//! what a button wants, and whether it is playing. It is never asked what it plays.

use std::time::Duration;

use ashpd::zbus;
use futures_util::StreamExt;
use pointslate_core::media::{Flags, PREFIX, Player};
use pointslate_core::profile::Media;
use zbus::OwnedVariant;
use zbus::fdo;

const PATH: &str = "/org/mpris/MediaPlayer2";
const ROOT: &str = "org.mpris.MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

/// How long a player has for each answer.
const ANSWER: Duration = Duration::from_secs(2);

pub enum Change {
    /// A player started, the list of those that were running already has it, or its bus name went to another player.
    Appeared(Player),
    /// The player with this bus name is gone.
    Vanished(String),
}

/// How a command ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The player has it, and said so.
    Sent,
    /// The player says that it can't do this now. Nothing was sent.
    Cannot,
    /// The player closed before the command went out. Nothing was sent.
    Gone,
    /// The player didn't say in time what it can do. Nothing was sent.
    Silent,
    /// While the player was asked what it can do, the panel stopped being ready for this. Nothing was sent.
    Stopped,
    /// The command went out, and the player closed without an answer.
    Left,
    /// The command went out, and no answer came in time.
    Unanswered,
    /// The player answered the command with an error.
    Refused,
    /// The command may have gone out, and what came back wasn't the player's answer: something broke on the way.
    Failed,
}

/// The way to the players: the session bus.
pub type Bus = zbus::Connection;

pub async fn connect() -> zbus::Result<Bus> {
    zbus::connection::Builder::session().method_timeout(ANSWER).build().await
}

/// Tells about the players that are running, and then about every change, in the order they happened. This only ends
/// with the connection.
pub async fn watch(bus: &Bus, mut tell: impl FnMut(Change)) -> zbus::Result<()> {
    let names = fdo::DBusProxy::new(bus).await?;
    // Only news about media players, so that nothing else on the bus wakes PointSlate up. It is asked for before the
    // list, so that nothing between the two is missed. What is in both is told twice.
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender("org.freedesktop.DBus")
        .interface("org.freedesktop.DBus")
        .member("NameOwnerChanged")
        .arg0ns(PREFIX.trim_end_matches('.'))
        .build()?;
    let mut changes = zbus::MessageStream::for_match_rule(rule, bus, None).await?;
    for name in names.list_names().await? {
        if !name.as_str().starts_with(PREFIX) {
            continue;
        }
        // One that closed in the meantime has no owner, and isn't told about.
        if let Ok(owner) = names.get_name_owner(name.inner().clone()).await
            && let Some(change) = found(bus, name.as_str(), owner.as_str()).await
        {
            tell(change);
        }
    }
    while let Some(change) = changes.next().await {
        let Ok(change) = change else { continue };
        let body = change.body();
        // The name, who had it and who has it now. An empty one means nobody.
        let Ok((name, _, owner)) = body.deserialize::<(&str, &str, &str)>() else { continue };
        if !name.starts_with(PREFIX) {
            continue;
        }
        if owner.is_empty() {
            tell(Change::Vanished(name.to_owned()));
        } else if let Some(change) = found(bus, name, owner).await {
            tell(change);
        }
    }
    Ok(())
}

/// Asks a player what it calls itself. One that doesn't say is still a player, known by its bus name.
async fn found(bus: &zbus::Connection, name: &str, owner: &str) -> Option<Change> {
    let identity = match get(bus, owner, ROOT, "Identity").await {
        Ok(value) => String::try_from(value).unwrap_or_default(),
        Err(_) => String::new(),
    };
    Some(Change::Appeared(Player::new(name, owner, &identity)?))
}

async fn get(bus: &zbus::Connection, owner: &str, interface: &str, name: &str) -> zbus::Result<OwnedVariant> {
    bus.call_method(Some(owner), PATH, Some(PROPERTIES), "Get", &(interface, name)).await?.body().deserialize()
}

/// Asks the player at this connection whether it takes the command now, and only then sends it. The answers take a
/// moment, so `still` says afterwards whether the command is still wanted.
pub async fn send(bus: &Bus, owner: &str, command: Media, still: impl Fn() -> bool) -> Outcome {
    let flags = match can(bus, owner, command).await {
        Ok(flags) => flags,
        Err(outcome) => return outcome,
    };
    if !flags.allow(command) {
        return Outcome::Cannot;
    }
    if !still() {
        return Outcome::Stopped;
    }
    let method = match command {
        Media::PlayPause => "PlayPause",
        Media::Next => "Next",
        Media::Previous => "Previous",
    };
    match bus.call_method(Some(owner), PATH, Some(PLAYER), method, &()).await {
        Ok(_) => Outcome::Sent,
        // The bus had nobody to give it to.
        Err(error) if is_gone(&error) => Outcome::Gone,
        Err(error) if is_left(&error) => Outcome::Left,
        Err(error) if is_late(&error) => Outcome::Unanswered,
        Err(zbus::Error::MethodError(..) | zbus::Error::FDO(_)) => Outcome::Refused,
        Err(_) => Outcome::Failed,
    }
}

/// Reads what the command depends on, and nothing else.
async fn can(bus: &zbus::Connection, owner: &str, command: Media) -> Result<Flags, Outcome> {
    let mut flags = Flags { control: flag(bus, owner, "CanControl").await?, ..Flags::default() };
    if !flags.control {
        return Ok(flags);
    }
    match command {
        Media::Next => flags.next = flag(bus, owner, "CanGoNext").await?,
        Media::Previous => flags.previous = flag(bus, owner, "CanGoPrevious").await?,
        Media::PlayPause => {
            let status = read(bus, owner, "PlaybackStatus").await?.and_then(|value| String::try_from(value).ok());
            match status.as_deref() {
                Some("Playing") => {
                    flags.playing = true;
                    flags.pause = flag(bus, owner, "CanPause").await?;
                }
                Some("Paused" | "Stopped") => flags.play = flag(bus, owner, "CanPlay").await?,
                // Without knowing what the player is doing, there is no telling what this would do to it.
                _ => {}
            }
        }
    }
    Ok(flags)
}

/// A player that doesn't have the flag, or has something else under its name, can't.
async fn flag(bus: &zbus::Connection, owner: &str, name: &str) -> Result<bool, Outcome> {
    Ok(read(bus, owner, name).await?.and_then(|value| bool::try_from(value).ok()).unwrap_or(false))
}

/// None if the player has no such thing to read.
async fn read(bus: &zbus::Connection, owner: &str, name: &str) -> Result<Option<OwnedVariant>, Outcome> {
    match get(bus, owner, PLAYER, name).await {
        Ok(value) => Ok(Some(value)),
        Err(error) if is_gone(&error) || is_left(&error) => Err(Outcome::Gone),
        Err(error) if is_late(&error) => Err(Outcome::Silent),
        Err(_) => Ok(None),
    }
}

/// The bus knows nobody at that address.
fn is_gone(error: &zbus::Error) -> bool {
    matches!(error, zbus::Error::FDO(error) if matches!(**error, fdo::Error::ServiceUnknown(_) | fdo::Error::NameHasNoOwner(_)))
}

/// The one who was asked closed without an answer, which the bus tells in its place.
fn is_left(error: &zbus::Error) -> bool {
    matches!(error, zbus::Error::FDO(error) if matches!(**error, fdo::Error::NoReply(_)))
}

fn is_late(error: &zbus::Error) -> bool {
    match error {
        zbus::Error::InputOutput(error) => error.kind() == std::io::ErrorKind::TimedOut,
        zbus::Error::FDO(error) => matches!(**error, fdo::Error::TimedOut(_) | fdo::Error::Timeout(_)),
        _ => false,
    }
}
