//! Finds the keys that make a shortcut on the keyboard layout in use.

use std::fmt;

use pointslate_core::profile::{Chord, Key, Letter, Named, Sign};
use pointslate_windows::keys::{Code, Layout};

/// Why a shortcut can't be sent now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    /// No key on this layout gives the sign.
    NotOnLayout,
    /// Windows only takes this one from a keyboard.
    Reserved,
}

impl Problem {
    /// A few words for a tile.
    pub const fn hint(&self) -> &'static str {
        match self {
            Self::NotOnLayout => "Not on this layout",
            Self::Reserved => "Only by hand",
        }
    }
}

/// A sentence without its full stop.
impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::NotOnLayout => "The keyboard layout that is on has no key for it",
            Self::Reserved => "Windows only takes this one from a real keyboard",
        })
    }
}

/// The keys to press for a shortcut, in order.
pub fn keys(chord: Chord, layout: Layout) -> Result<Vec<Code>, Problem> {
    let locks = chord.meta && chord.key == Key::Letter(Letter::new('L').expect("a capital"));
    if locks || chord.ctrl && chord.alt && chord.key == Key::Named(Named::Delete) {
        return Err(Problem::Reserved);
    }
    let held = [(chord.meta, Code::WIN), (chord.ctrl, Code::CTRL), (chord.alt, Code::ALT), (chord.shift, Code::SHIFT)];
    let mut keys: Vec<_> = held.into_iter().filter_map(|(on, key)| on.then_some(key)).collect();
    let key = match chord.key {
        Key::Letter(letter) => Code::of(letter.upper()),
        Key::Sign(sign) => Code::of(sign.char()).or_else(|| layout.sign(sign.char())),
        Key::Named(named) => Some(code(named)),
    };
    keys.push(key.ok_or(Problem::NotOnLayout)?);
    Ok(keys)
}

const fn code(named: Named) -> Code {
    match named {
        Named::Tab => Code::TAB,
        Named::Enter => Code::ENTER,
        Named::Escape => Code::ESCAPE,
        Named::Space => Code::SPACE,
        Named::Backspace => Code::BACKSPACE,
        Named::Delete => Code::DELETE,
        Named::Insert => Code::INSERT,
        Named::Home => Code::HOME,
        Named::End => Code::END,
        Named::PageUp => Code::PAGE_UP,
        Named::PageDown => Code::PAGE_DOWN,
        Named::Up => Code::UP,
        Named::Down => Code::DOWN,
        Named::Left => Code::LEFT,
        Named::Right => Code::RIGHT,
        Named::Menu => Code::MENU,
        Named::Print => Code::PRINT,
        Named::Pause => Code::PAUSE,
        Named::F1 => Code::function(1),
        Named::F2 => Code::function(2),
        Named::F3 => Code::function(3),
        Named::F4 => Code::function(4),
        Named::F5 => Code::function(5),
        Named::F6 => Code::function(6),
        Named::F7 => Code::function(7),
        Named::F8 => Code::function(8),
        Named::F9 => Code::function(9),
        Named::F10 => Code::function(10),
        Named::F11 => Code::function(11),
        Named::F12 => Code::function(12),
    }
}

/// The key for a shortcut that was recorded, from its number in Windows. None if a shortcut can't have it.
pub fn recorded(number: u32) -> Option<Key> {
    let key = Code::from_event(number);
    if let Some(&named) = Named::ALL.iter().find(|&&named| code(named) == key) {
        return Some(Key::Named(named));
    }
    let sign = key.sign(Layout::now())?;
    Letter::new(sign).map(Key::Letter).or_else(|| Sign::new(sign).map(Key::Sign))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shortcut_that_is_recorded_is_pressed_with_the_same_keys() {
        for number in 1..=0xfe {
            let Some(key) = recorded(number) else { continue };
            let plain = Chord { meta: false, ctrl: true, alt: false, shift: true, key };
            let keys = keys(plain, Layout::now()).unwrap_or_else(|why| panic!("{key} from {number:#x}: {why}"));
            assert_eq!(keys[..2], [Code::CTRL, Code::SHIFT]);
            assert_eq!(recorded(keys[2].number()), Some(key), "{number:#x}");
        }
        assert_eq!(recorded(0x41), Letter::new('A').map(Key::Letter));
        assert_eq!(recorded(0x67), Sign::new('7').map(Key::Sign), "on the number pad");
        assert_eq!(recorded(0x10), None, "Shift alone");
    }

    #[test]
    fn what_windows_keeps_for_itself_is_not_sent() {
        let chord = |meta, ctrl, alt, key| Chord { meta, ctrl, alt, shift: false, key };
        let l = Key::Letter(Letter::new('L').expect("a capital"));
        let delete = Key::Named(Named::Delete);
        assert_eq!(keys(chord(true, false, false, l), Layout::now()), Err(Problem::Reserved));
        assert_eq!(keys(chord(false, true, true, delete), Layout::now()), Err(Problem::Reserved));
        assert!(keys(chord(false, true, false, l), Layout::now()).is_ok());
        assert!(keys(chord(false, true, false, delete), Layout::now()).is_ok());
    }
}
