//! Sends shortcuts to the window that has the keyboard. Windows asks for no permission for that.

use std::cell::{Cell, RefCell};
use std::task::{Poll, Waker};

use pointslate_core::panel::Job;
use pointslate_core::profile::Chord;
use pointslate_windows::keys::{self, Layout, Obstacle, Pressed};

use crate::chord::{self, Problem};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Everything was handed over. [`Notice::Done`] follows.
    Sending,
    /// Nothing was sent.
    Unavailable(String),
    /// Windows only took a part of it.
    Uncertain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    /// Windows has everything that belongs to this action. What the app made of it isn't known.
    Done(Job),
}

#[derive(Default)]
pub struct Keyboard {
    notices: RefCell<Vec<Notice>>,
    waker: RefCell<Option<Waker>>,
    ended: Cell<bool>,
}

impl Keyboard {
    /// Passes on what happens, until [`Self::hang_up`].
    pub async fn watch(&self, notify: impl Fn(Notice)) {
        std::future::poll_fn(|context| {
            for notice in self.notices.take() {
                notify(notice);
            }
            self.waker.replace(Some(context.waker().clone()));
            if self.ended.get() { Poll::Ready(()) } else { Poll::Pending }
        })
        .await;
    }

    /// Nothing is heard here before [`Self::watch`] tells it.
    pub fn take_notices(&self) -> Vec<Notice> {
        Vec::new()
    }

    pub fn hang_up(&self) {
        self.ended.set(true);
        self.wake();
    }

    fn wake(&self) {
        if let Some(waker) = self.waker.take() {
            waker.wake();
        }
    }

    /// Why a shortcut can't be sent to the window that has the keyboard now, if so.
    pub fn layout_problem(&self, chord: Chord) -> Option<Problem> {
        chord::keys(chord, Layout::now()).err()
    }

    pub fn send(&self, chord: Chord, job: Job) -> Outcome {
        let layout = Layout::now();
        let codes = match chord::keys(chord, layout) {
            Ok(codes) => codes,
            Err(problem) => return Outcome::Unavailable(problem.to_string()),
        };
        match keys::press(&codes, layout) {
            Ok(Pressed::All) => {
                self.notices.borrow_mut().push(Notice::Done(job));
                self.wake();
                Outcome::Sending
            }
            Ok(Pressed::Part) => Outcome::Uncertain,
            Err(obstacle) => Outcome::Unavailable(why(obstacle).to_owned()),
        }
    }
}

/// A sentence without its full stop.
const fn why(obstacle: Obstacle) -> &'static str {
    match obstacle {
        Obstacle::NoWindow => "No window has the keyboard. Click the one that the shortcut is for",
        Obstacle::Administrator => "That program runs as administrator, and Windows lets no other program press keys in it",
        Obstacle::Held => "Let go of the keyboard first",
        Obstacle::Refused => "Windows didn't take it",
    }
}
