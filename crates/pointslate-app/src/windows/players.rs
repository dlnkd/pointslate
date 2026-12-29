//! The programs that play something, as Windows lists them for its own media controls: which ones there are, and one
//! command at a time for one of them.
//!
//! Many programs end what Windows knows as a player with every file, and begin another one. So a player here is the
//! program: if it was chosen, it still is when it plays something again, which is not so on Linux. A player is asked
//! what it is called, whether it can do what a button wants, and whether it is playing. It is never asked what it plays.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Poll, Waker};
use std::time::Duration;

use gtk::{gio, glib};
use pointslate_core::media::{PREFIX, Player};
use pointslate_core::profile::Media;
use pointslate_windows::media::{Can, Command, Media as Windows, Player as Session};

/// How long a player has for each answer.
const ANSWER: Duration = Duration::from_secs(2);

pub enum Change {
    /// A player started, or the list of those that were running already has it.
    Appeared(Player),
    /// The player with this name is gone.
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
    /// The player answered that it didn't do it.
    Refused,
    /// The command may have gone out, and what came back wasn't the player's answer. Windows doesn't tell this apart.
    #[cfg_attr(not(test), expect(dead_code, reason = "the panel has words for it"))]
    Failed,
}

/// The way to the players.
pub type Bus = Rc<Link>;

pub struct Link {
    windows: Windows,
    news: Arc<News>,
    /// The ones that were told about, with the names that they have here. No two have the same owner at a time.
    known: RefCell<Vec<(Player, Session)>>,
    count: Cell<u32>,
}

/// Whether anything changed since the list was last read, and who waits for that. Windows tells it on a thread of its own.
#[derive(Default)]
struct News(Mutex<(bool, Option<Waker>)>);

impl News {
    fn tell(&self) {
        let mut news = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        news.0 = true;
        if let Some(waker) = news.1.take() {
            waker.wake();
        }
    }

    async fn wait(&self) {
        std::future::poll_fn(|context| {
            let mut news = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            if std::mem::take(&mut news.0) {
                return Poll::Ready(());
            }
            news.1 = Some(context.waker().clone());
            Poll::Pending
        })
        .await;
    }
}

/// Asks Windows something that can take a while. None if that takes too long.
async fn ask<T: Send + 'static>(what: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    glib::future_with_timeout(ANSWER, gio::spawn_blocking(what)).await.ok()?.ok()
}

pub async fn connect() -> Result<Bus, String> {
    let news = Arc::new(News::default());
    let telling = news.clone();
    // Right after the user has signed in, this can take longer than an answer of a player.
    let windows = gio::spawn_blocking(move || Windows::new(move || telling.tell())).await;
    let windows = windows.map_err(|_| "it broke off".to_owned())??;
    Ok(Rc::new(Link { windows, news, known: RefCell::default(), count: Cell::default() }))
}

/// Tells about the players that are running, and then about every change. This never ends.
pub async fn watch(bus: &Bus, mut tell: impl FnMut(Change)) -> Result<(), String> {
    loop {
        let windows = bus.windows.clone();
        if let Some(now) = ask(move || windows.players()).await {
            for change in bus.compare(now) {
                tell(change);
            }
        }
        bus.news.wait().await;
    }
}

impl Link {
    /// What is different from the last time.
    fn compare(&self, now: Vec<Session>) -> Vec<Change> {
        let mut known = self.known.borrow_mut();
        let mut changes = Vec::new();
        known.retain(|(player, session)| {
            let stays = now.iter().any(|other| other.is(session));
            if !stays {
                changes.push(Change::Vanished(player.name.clone()));
            }
            stays
        });
        for session in now {
            if known.iter().any(|(_, other)| other.is(&session)) {
                continue;
            }
            self.count.set(self.count.get() + 1);
            // The program's own name says which one it is, also the next time. Only one more at the same time gets a number,
            // which no other ever has.
            let name = format!("{PREFIX}{}", session.app);
            let name = if known.iter().any(|(other, _)| other.name == name) { format!("{name} {}", self.count.get()) } else { name };
            if let Some(player) = Player::new(&name, &name, &session.title) {
                known.push((player.clone(), session));
                changes.push(Change::Appeared(player));
            }
        }
        changes
    }
}

/// Asks the player whether it takes the command now, and only then sends it. The answers take a moment, so `still` says
/// afterwards whether the command is still wanted.
pub async fn send(bus: &Bus, owner: &str, command: Media, still: impl Fn() -> bool) -> Outcome {
    let session = bus.known.borrow().iter().find(|(player, _)| player.owner == owner).map(|(_, session)| session.clone());
    let Some(session) = session else { return Outcome::Gone };
    let asked = session.clone();
    let can = match ask(move || asked.can()).await {
        Some(Some(can)) => can,
        Some(None) => return Outcome::Gone,
        None => return Outcome::Silent,
    };
    if !takes(can, command) {
        return Outcome::Cannot;
    }
    if !still() {
        return Outcome::Stopped;
    }
    let command = match command {
        Media::PlayPause => Command::PlayPause,
        Media::Next => Command::Next,
        Media::Previous => Command::Previous,
    };
    match ask(move || session.send(command)).await {
        Some(Some(true)) => Outcome::Sent,
        Some(Some(false)) => Outcome::Refused,
        Some(None) => Outcome::Left,
        None => Outcome::Unanswered,
    }
}

const fn takes(can: Can, command: Media) -> bool {
    match command {
        Media::PlayPause if can.playing => can.pause,
        Media::PlayPause => can.play,
        Media::Next => can.next,
        Media::Previous => can.previous,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_player_only_gets_what_it_can_do() {
        let paused = Can { play: true, next: true, ..Can::default() };
        let playing = Can { playing: true, ..paused };
        assert_eq!([Media::PlayPause, Media::Next, Media::Previous].map(|command| takes(paused, command)), [true, true, false]);
        assert_eq!([Media::PlayPause, Media::Next, Media::Previous].map(|command| takes(playing, command)), [false, true, false]);
    }
}
