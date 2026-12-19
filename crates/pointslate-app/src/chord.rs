//! Finds the keys that make a shortcut on the keyboard layout in use.

use std::fmt;

use xkbcommon::xkb::{self, Keycode, Keymap, Keysym};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// In lower case.
    Letter(char),
    Tab,
}

/// Ctrl, perhaps Shift, and a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chord {
    pub shift: bool,
    pub key: Key,
}

impl fmt::Display for Chord {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(if self.shift { "Ctrl+Shift+" } else { "Ctrl+" })?;
        match self.key {
            Key::Letter(letter) => write!(f, "{}", letter.to_ascii_uppercase()),
            Key::Tab => f.write_str("Tab"),
        }
    }
}

/// What the desktop last said about the keyboard, beyond its keymap.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keys {
    /// The layout in use, counted through the keymap. KWin only says so when it changes.
    pub group: Option<u32>,
    /// Modifiers held down or waiting for the next key, on any keyboard.
    pub held: u32,
    /// Modifiers that stay on, such as Caps Lock.
    pub locked: u32,
}

/// Why a shortcut can't be sent now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    /// No key on this layout gives the letter.
    NotOnLayout(String),
    /// The shortcut is on different keys in the user's layouts, and it isn't known which one is in use.
    UnknownLayout,
    /// The same, and this desktop never tells.
    UnreportedLayout,
    /// Other modifiers are on, and would turn this into another shortcut.
    Modifiers,
}

/// A sentence without its full stop.
impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::NotOnLayout(name) => write!(f, "The {name} layout has no key for it"),
            Self::UnknownLayout => f.write_str("Press Shift once on your keyboard, to show which layout is on"),
            Self::UnreportedLayout => f.write_str("Your Plasma version doesn't say which layout is on, and they differ here"),
            Self::Modifiers => f.write_str("Let go of the keyboard first"),
        }
    }
}

/// XKB counts keys from 8, and the kernel (and so EI) from 0.
const XKB_OFFSET: u32 = 8;

impl Chord {
    /// The kernel's codes of the keys to press, in order.
    pub fn keys(self, keymap: &Keymap, now: Keys) -> Result<Vec<u32>, Problem> {
        // Caps Lock and Num Lock don't change a shortcut on a real keyboard either.
        let harmless = mask(keymap, "Lock") | mask(keymap, "NumLock") | mask(keymap, "Mod2");
        if now.held != 0 || now.locked & !harmless != 0 {
            return Err(Problem::Modifiers);
        }
        match now.group {
            Some(group) => {
                self.on_layout(keymap, group, now.locked).ok_or_else(|| Problem::NotOnLayout(keymap.layout_get_name(group).to_owned()))
            }
            None => {
                // Fine if it makes no difference.
                let mut all = (0..keymap.num_layouts()).map(|group| self.on_layout(keymap, group, now.locked));
                let first = all.next().flatten().ok_or(Problem::UnknownLayout)?;
                if all.all(|keys| keys.as_ref() == Some(&first)) { Ok(first) } else { Err(Problem::UnknownLayout) }
            }
        }
    }

    /// The keys on one layout, if it has them all.
    fn on_layout(self, keymap: &Keymap, group: u32, locked: u32) -> Option<Vec<u32>> {
        let mut keys = vec![modifier(keymap, group, "Control", &[Keysym::Control_L, Keysym::Control_R])?];
        let mut held = mask(keymap, "Control");
        if self.shift {
            keys.push(modifier(keymap, group, "Shift", &[Keysym::Shift_L, Keysym::Shift_R])?);
            held |= mask(keymap, "Shift");
        }
        // What each key gives with these modifiers down: on some layouts, Ctrl moves the letters.
        let mut state = xkb::State::new(keymap);
        state.update_mask(held, 0, locked, 0, 0, group);
        let exact = match self.key {
            Key::Letter(letter) => Keysym::from_char(if self.shift { letter.to_ascii_uppercase() } else { letter }),
            Key::Tab => Keysym::Tab,
        };
        // The letter's case makes no difference to a shortcut, and Caps Lock changes it.
        let fits = |sym: Keysym| match self.key {
            Key::Letter(letter) => sym.key_char().is_some_and(|c| c.to_ascii_lowercase() == letter),
            Key::Tab => sym == Keysym::Tab || sym == Keysym::ISO_Left_Tab,
        };
        // A few layouts have two keys for the same letter. They mean the same to an app, so the first one will do.
        let gives = |code| state.key_get_one_sym(Keycode::new(code));
        keys.push(codes(keymap).find(|&code| gives(code) == exact).or_else(|| codes(keymap).find(|&code| fits(gives(code))))?);
        Some(keys.into_iter().map(|code| code - XKB_OFFSET).collect())
    }
}

fn codes(keymap: &Keymap) -> impl Iterator<Item = u32> {
    keymap.min_keycode().raw().max(XKB_OFFSET)..=keymap.max_keycode().raw()
}

/// The bit of a modifier, or 0 if the keymap doesn't have it.
fn mask(keymap: &Keymap, name: &str) -> u32 {
    1u32.checked_shl(keymap.mod_get_index(name)).unwrap_or(0)
}

/// The kernel's code of a Shift key.
pub fn shift(keymap: &Keymap) -> Option<u32> {
    modifier(keymap, 0, "Shift", &[Keysym::Shift_L, Keysym::Shift_R]).map(|code| code - XKB_OFFSET)
}

/// A key that holds exactly this modifier while it is down. There are often two, and either will do.
fn modifier(keymap: &Keymap, group: u32, name: &str, syms: &[Keysym]) -> Option<u32> {
    codes(keymap).find(|&code| {
        let code = Keycode::new(code);
        let [sym] = keymap.key_get_syms_by_level(code, group, 0) else { return false };
        syms.contains(sym) && {
            let mut state = xkb::State::new(keymap);
            state.update_key(code, xkb::KeyDirection::Down);
            state.serialize_mods(xkb::STATE_MODS_DEPRESSED) == mask(keymap, name)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // From linux/input-event-codes.h. They name places on the keyboard by what a US layout has there.
    const TAB: u32 = 15;
    const LEFT_CTRL: u32 = 29;
    const LEFT_SHIFT: u32 = 42;
    const CAPS: u32 = 58;
    const L: u32 = 38;
    const P: u32 = 25;
    const T: u32 = 20;
    const W: u32 = 17;
    const Y: u32 = 21;
    const Z: u32 = 44;

    fn keymap(layouts: &str, variants: &str, options: &str) -> Keymap {
        let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        Keymap::new_from_names(&context, "", "pc105", layouts, variants, Some(options.to_owned()), xkb::KEYMAP_COMPILE_NO_FLAGS)
            .unwrap_or_else(|| panic!("xkeyboard-config has no {layouts} {variants} {options}"))
    }

    fn ctrl(letter: char) -> Chord {
        Chord { shift: false, key: Key::Letter(letter) }
    }

    fn on(group: u32) -> Keys {
        Keys { group: Some(group), ..Keys::default() }
    }

    #[test]
    fn us_shortcuts() {
        let us = keymap("us", "", "");
        assert_eq!(ctrl('l').keys(&us, on(0)), Ok(vec![LEFT_CTRL, L]));
        assert_eq!(Chord { shift: true, key: Key::Letter('t') }.keys(&us, on(0)), Ok(vec![LEFT_CTRL, LEFT_SHIFT, T]));
        assert_eq!(Chord { shift: false, key: Key::Tab }.keys(&us, on(0)), Ok(vec![LEFT_CTRL, TAB]));
        assert_eq!(Chord { shift: true, key: Key::Tab }.keys(&us, on(0)), Ok(vec![LEFT_CTRL, LEFT_SHIFT, TAB]));
    }

    #[test]
    fn letters_are_found_where_the_layout_has_them() {
        let german = keymap("de", "", "");
        assert_eq!(ctrl('z').keys(&german, on(0)), Ok(vec![LEFT_CTRL, Y]));
        assert_eq!(ctrl('y').keys(&german, on(0)), Ok(vec![LEFT_CTRL, Z]));
        assert_eq!(ctrl('z').keys(&keymap("fr", "", ""), on(0)), Ok(vec![LEFT_CTRL, W]));
        assert_eq!(ctrl('l').keys(&keymap("us", "dvorak", ""), on(0)), Ok(vec![LEFT_CTRL, P]));
    }

    #[test]
    fn two_keys_for_the_same_letter_are_fine() {
        assert_eq!(ctrl('z').keys(&keymap("us", "colemak_dh", ""), on(0)), Ok(vec![LEFT_CTRL, 48]));
        assert_eq!(Chord { shift: false, key: Key::Tab }.keys(&keymap("de", "neo", ""), on(0)), Ok(vec![LEFT_CTRL, TAB]));
    }

    #[test]
    fn caps_lock_makes_no_difference() {
        let us = keymap("us", "", "");
        let caps = Keys { locked: mask(&us, "Lock"), ..on(0) };
        for chord in [ctrl('l'), Chord { shift: true, key: Key::Letter('t') }, Chord { shift: true, key: Key::Tab }] {
            assert_eq!(chord.keys(&us, caps), chord.keys(&us, on(0)), "{chord}");
        }
    }

    #[test]
    fn only_the_layout_in_use_counts() {
        let all = keymap("us,de,ru", ",,", "");
        assert_eq!(ctrl('z').keys(&all, on(0)), Ok(vec![LEFT_CTRL, Z]));
        assert_eq!(ctrl('z').keys(&all, on(1)), Ok(vec![LEFT_CTRL, Y]));
        assert_eq!(ctrl('l').keys(&all, on(2)), Err(Problem::NotOnLayout("Russian".into())));
        assert_eq!(Chord { shift: false, key: Key::Tab }.keys(&all, on(2)), Ok(vec![LEFT_CTRL, TAB]), "every layout has Tab");
    }

    #[test]
    fn an_unknown_layout_only_allows_what_is_the_same_on_all() {
        let unknown = Keys::default();
        let both = keymap("us,de", ",", "");
        assert_eq!(ctrl('l').keys(&both, unknown), Ok(vec![LEFT_CTRL, L]));
        assert_eq!(ctrl('z').keys(&both, unknown), Err(Problem::UnknownLayout));
        assert_eq!(ctrl('z').keys(&keymap("de", "", ""), unknown), Ok(vec![LEFT_CTRL, Y]), "there is only one");
        assert_eq!(ctrl('l').keys(&keymap("us,ru", ",", ""), unknown), Err(Problem::UnknownLayout));
        assert_eq!(ctrl('l').keys(&keymap("ru,us", ",", ""), unknown), Err(Problem::UnknownLayout));
    }

    #[test]
    fn other_modifiers_get_in_the_way() {
        let us = keymap("us", "", "");
        let with = |held, locked| ctrl('l').keys(&us, Keys { group: Some(0), held, locked });
        for name in ["Shift", "Control", "Mod1", "Mod4", "Mod5"] {
            assert_eq!(with(mask(&us, name), 0), Err(Problem::Modifiers), "{name} held");
            assert_eq!(with(0, mask(&us, name)), Err(Problem::Modifiers), "{name} locked, as sticky keys do");
        }
        assert_eq!(with(mask(&us, "Lock"), mask(&us, "Lock")), Err(Problem::Modifiers), "Caps Lock being pressed");
        for name in ["Lock", "Mod2"] {
            assert_eq!(with(0, mask(&us, name)), Ok(vec![LEFT_CTRL, L]), "{name} is on");
        }
    }

    #[test]
    fn keyboard_options_are_followed() {
        // Ctrl and Caps Lock swapped: the key left of A is Ctrl now.
        assert_eq!(ctrl('l').keys(&keymap("us", "", "ctrl:swapcaps"), on(0)), Ok(vec![CAPS, L]));
        assert_eq!(ctrl('l').keys(&keymap("us", "", "ctrl:nocaps"), on(0)), Ok(vec![LEFT_CTRL, L]), "two Ctrl keys are fine");
    }

    #[test]
    fn names() {
        assert_eq!(ctrl('l').to_string(), "Ctrl+L");
        assert_eq!(Chord { shift: true, key: Key::Letter('t') }.to_string(), "Ctrl+Shift+T");
        assert_eq!(Chord { shift: false, key: Key::Tab }.to_string(), "Ctrl+Tab");
    }

    /// Not a check but a survey: cargo test --release survey -- --ignored --nocapture
    #[test]
    #[ignore = "reads the system's list of layouts"]
    fn survey() {
        let list = std::fs::read_to_string("/usr/share/X11/xkb/rules/evdev.lst").expect("xkeyboard-config is installed");
        let section = |name: &str| {
            list.split(&format!("! {name}\n")).nth(1).map(|s| s.split("\n!").next().unwrap_or("").to_owned()).unwrap_or_default()
        };
        let mut all: Vec<(String, String)> =
            section("layout").lines().filter_map(|l| Some((l.split_whitespace().next()?.to_owned(), String::new()))).collect();
        all.extend(section("variant").lines().filter_map(|l| {
            let mut words = l.split_whitespace();
            Some((words.next().map(str::to_owned), words.next()?.trim_end_matches(':').to_owned())).map(|(v, l)| (l, v.unwrap_or_default()))
        }));
        let (mut full, mut none, mut some, mut broken) = (0, Vec::new(), Vec::new(), Vec::new());
        for (layout, variant) in &all {
            let name = format!("{layout}({variant})");
            let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
            let Some(keymap) = Keymap::new_from_names(&context, "", "pc105", layout, variant, None, xkb::KEYMAP_COMPILE_NO_FLAGS) else {
                broken.push(name);
                continue;
            };
            let missing: String = ('a'..='z').filter(|&c| ctrl(c).keys(&keymap, on(0)).is_err()).collect();
            match missing.len() {
                0 => full += 1,
                26 => none.push(name),
                _ => some.push(format!("{name}:{missing}")),
            }
            assert!(Chord { shift: false, key: Key::Tab }.keys(&keymap, on(0)).is_ok(), "{layout} {variant} has no Tab");
        }
        println!(
            "{} layouts. All letters: {full}. None: {}. Some missing: {}. Can't be read: {broken:?}",
            all.len(),
            none.len(),
            some.len()
        );
        println!("{}", some.join("\n"));
        println!("None: {}", none.join(" "));
    }
}
