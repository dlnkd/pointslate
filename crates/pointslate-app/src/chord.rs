//! Finds the keys that make a shortcut on a given keyboard layout.

use std::fmt;

use xkbcommon::xkb::{Keycode, Keymap, Keysym};

/// Ctrl, perhaps Shift, and a letter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chord {
    pub shift: bool,
    /// In lower case.
    pub letter: char,
}

impl fmt::Display for Chord {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Ctrl+{}{}", if self.shift { "Shift+" } else { "" }, self.letter.to_ascii_uppercase())
    }
}

/// XKB counts keys from 8, and the kernel (and so EI) from 0.
const XKB_OFFSET: u32 = 8;

impl Chord {
    /// The kernel's codes of the keys to press, in order, or None if the layout can't type this shortcut. `group` is
    /// the layout in use, of those in the keymap.
    pub fn keys(self, keymap: &Keymap, group: u32) -> Option<Vec<u32>> {
        let find = |keysym| {
            let codes = keymap.min_keycode().raw().max(XKB_OFFSET)..=keymap.max_keycode().raw();
            codes
                .into_iter()
                .find(|&code| keymap.key_get_syms_by_level(Keycode::new(code), group, 0) == [keysym])
                .map(|code| code - XKB_OFFSET)
        };
        let mut keys = vec![find(Keysym::Control_L)?];
        if self.shift {
            keys.push(find(Keysym::Shift_L)?);
        }
        keys.push(find(Keysym::from_char(self.letter))?);
        Some(keys)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xkbcommon::xkb;

    // From linux/input-event-codes.h. They name places on the keyboard by what a US layout has there.
    const LEFT_CTRL: u32 = 29;
    const LEFT_SHIFT: u32 = 42;
    const L: u32 = 38;
    const T: u32 = 20;
    const Y: u32 = 21;
    const Z: u32 = 44;
    const P: u32 = 25;

    fn keymap(layouts: &str, variants: &str) -> Keymap {
        let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        Keymap::new_from_names(&context, "", "pc105", layouts, variants, None, xkb::KEYMAP_COMPILE_NO_FLAGS)
            .expect("xkeyboard-config has it")
    }

    fn ctrl(letter: char) -> Chord {
        Chord { shift: false, letter }
    }

    #[test]
    fn us_shortcuts() {
        let us = keymap("us", "");
        assert_eq!(ctrl('l').keys(&us, 0), Some(vec![LEFT_CTRL, L]));
        assert_eq!(Chord { shift: true, letter: 't' }.keys(&us, 0), Some(vec![LEFT_CTRL, LEFT_SHIFT, T]));
    }

    #[test]
    fn letters_are_found_where_the_layout_has_them() {
        let german = keymap("de", "");
        assert_eq!(ctrl('z').keys(&german, 0), Some(vec![LEFT_CTRL, Y]));
        assert_eq!(ctrl('y').keys(&german, 0), Some(vec![LEFT_CTRL, Z]));
        assert_eq!(ctrl('l').keys(&keymap("us", "dvorak"), 0), Some(vec![LEFT_CTRL, P]));
    }

    #[test]
    fn only_the_layout_in_use_counts() {
        let both = keymap("us,de,ru", ",,");
        assert_eq!(ctrl('z').keys(&both, 0), Some(vec![LEFT_CTRL, Z]));
        assert_eq!(ctrl('z').keys(&both, 1), Some(vec![LEFT_CTRL, Y]));
        assert_eq!(ctrl('l').keys(&both, 2), None, "a Russian layout has no L");
    }

    #[test]
    fn names() {
        assert_eq!(ctrl('l').to_string(), "Ctrl+L");
        assert_eq!(Chord { shift: true, letter: 't' }.to_string(), "Ctrl+Shift+T");
    }
}
