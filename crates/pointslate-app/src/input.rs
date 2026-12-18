//! Turns GDK's mouse and touch events into the core's tap events.

use std::time::{Duration, Instant};

use gtk::gdk;
use pointslate_core::tap::{Contact, Event, Tile};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    Mouse,
    Touch,
}

/// The left mouse button. Touches use their sequence, which is never this.
const MOUSE: Contact = Contact(u64::MAX);

/// Returns None for events that can't be part of a tap, such as other mouse buttons. `tile_at` finds the tile at a
/// position on the window's surface.
pub fn translate(event: &gdk::Event, tile_at: impl Fn(f64, f64) -> Option<Tile>) -> Option<(Device, Event)> {
    use gdk::EventType as Type;
    let over = || event.position().and_then(|(x, y)| tile_at(x, y));
    let left = || event.downcast_ref::<gdk::ButtonEvent>().is_some_and(|button| button.button() == gdk::BUTTON_PRIMARY);
    let touch = || Contact(event.event_sequence().as_ptr() as usize as u64);
    Some(match event.event_type() {
        Type::ButtonPress if left() => (Device::Mouse, Event::Press(MOUSE, over())),
        Type::ButtonRelease if left() => (Device::Mouse, Event::Release(MOUSE, over())),
        Type::MotionNotify => (Device::Mouse, Event::Move(MOUSE, over())),
        Type::GrabBroken => (Device::Mouse, Event::Cancel(MOUSE)),
        Type::TouchBegin => (Device::Touch, Event::Press(touch(), over())),
        Type::TouchUpdate => (Device::Touch, Event::Move(touch(), over())),
        Type::TouchEnd => (Device::Touch, Event::Release(touch(), over())),
        Type::TouchCancel => (Device::Touch, Event::Cancel(touch())),
        _ => return None,
    })
}

/// Whether the mouse pointer is where the last event said it was.
///
/// The panel hangs from a corner of the screen, so a change of size moves its top left, which positions are measured
/// from. KWin 6.8 doesn't report the new position of a pointer that is resting on the panel, so a click there would
/// land on whatever used to be under it. Until the pointer moves again, or leaves and comes back, its clicks have to be
/// ignored.
#[derive(Clone, Copy, Debug)]
pub struct Pointer {
    /// When the panel last changed size, if the pointer hasn't been heard from since.
    resized: Option<Instant>,
}

impl Pointer {
    /// How long after a change of size a position may still be based on the old size.
    const SETTLE: Duration = Duration::from_millis(100);

    /// The position isn't known when the panel first appears either.
    pub fn new(now: Instant) -> Self {
        Self { resized: Some(now) }
    }

    pub fn resized(&mut self, now: Instant) {
        self.resized = Some(now);
    }

    /// The pointer moved on the panel or came onto it.
    pub fn moved(&mut self, now: Instant) {
        self.resized = self.resized.filter(|&then| now.duration_since(then) < Self::SETTLE);
    }

    pub fn is_known(&self) -> bool {
        self.resized.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pointer_is_unknown_until_it_moves_after_the_panel_settles() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut pointer = Pointer::new(start);
        assert!(!pointer.is_known());
        pointer.moved(at(99));
        assert!(!pointer.is_known(), "that position may be based on the old size");
        pointer.moved(at(100));
        assert!(pointer.is_known());
        pointer.resized(at(500));
        assert!(!pointer.is_known());
        pointer.resized(at(550));
        pointer.moved(at(620));
        assert!(!pointer.is_known(), "the last change of size counts");
        pointer.moved(at(650));
        assert!(pointer.is_known());
    }
}
