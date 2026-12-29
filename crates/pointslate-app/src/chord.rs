//! Finds the keys that make a shortcut on the keyboard layout in use.

use std::fmt;

use pointslate_core::profile::{Chord, Key, Letter, Named, Sign};
use xkbcommon::xkb::{self, Keycode, Keymap, Keysym};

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

impl Problem {
    /// A few words for a tile.
    pub const fn hint(&self) -> &'static str {
        match self {
            Self::UnknownLayout | Self::UnreportedLayout => "Which layout?",
            Self::NotOnLayout(_) | Self::Modifiers => "Not on this layout",
        }
    }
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

/// The kernel's codes of the keys to press for a shortcut, in order.
pub fn keys(chord: Chord, keymap: &Keymap, now: Keys) -> Result<Vec<u32>, Problem> {
    // Caps Lock and Num Lock don't change a shortcut on a real keyboard either.
    let harmless = mask(keymap, "Lock") | mask(keymap, "NumLock") | mask(keymap, "Mod2");
    if now.held != 0 || now.locked & !harmless != 0 {
        return Err(Problem::Modifiers);
    }
    // With one layout there is no question which one is on.
    match now.group.or((keymap.num_layouts() == 1).then_some(0)) {
        Some(group) => {
            on_layout(chord, keymap, group, now.locked).ok_or_else(|| Problem::NotOnLayout(keymap.layout_get_name(group).to_owned()))
        }
        None => {
            // Fine if it makes no difference.
            let mut all = (0..keymap.num_layouts()).map(|group| on_layout(chord, keymap, group, now.locked));
            let first = all.next().flatten().ok_or(Problem::UnknownLayout)?;
            if all.all(|keys| keys.as_ref() == Some(&first)) { Ok(first) } else { Err(Problem::UnknownLayout) }
        }
    }
}

/// The keys on one layout, if it has them all.
fn on_layout(chord: Chord, keymap: &Keymap, group: u32, locked: u32) -> Option<Vec<u32>> {
    let (mut keys, mut held) = (Vec::new(), 0);
    for (on, name, syms) in [
        (chord.meta, "Mod4", [Keysym::Super_L, Keysym::Super_R]),
        (chord.ctrl, "Control", [Keysym::Control_L, Keysym::Control_R]),
        (chord.alt, "Mod1", [Keysym::Alt_L, Keysym::Alt_R]),
        (chord.shift, "Shift", [Keysym::Shift_L, Keysym::Shift_R]),
    ] {
        if on {
            keys.push(modifier(keymap, group, name, &syms)?);
            held |= mask(keymap, name);
        }
    }
    let plain = |code| match keymap.key_get_syms_by_level(Keycode::new(code), group, 0) {
        [sym] => Some(*sym),
        _ => None,
    };
    keys.push(match chord.key {
        Key::Letter(letter) => {
            // What each key gives with these modifiers down: on some layouts, Ctrl moves the letters.
            let mut state = xkb::State::new(keymap);
            state.update_mask(held, 0, locked, 0, 0, group);
            let exact = Keysym::from_char(if chord.shift { letter.upper() } else { letter.lower() });
            // The letter's case makes no difference to a shortcut, and Caps Lock changes it.
            let fits = |sym: Keysym| sym.key_char().is_some_and(|c| c.to_ascii_uppercase() == letter.upper());
            // A few layouts have two keys for the same letter. They mean the same to an app, so the first one will do.
            let gives = |code| state.key_get_one_sym(Keycode::new(code));
            codes(keymap).find(|&code| gives(code) == exact).or_else(|| codes(keymap).find(|&code| fits(gives(code))))?
        }
        // These are known by what is on the key without any modifier.
        Key::Sign(sign) => codes(keymap).find(|&code| plain(code).and_then(Keysym::key_char) == Some(sign.char()))?,
        Key::Named(named) => codes(keymap).find(|&code| plain(code) == Some(sym(named)))?,
    });
    Some(keys.into_iter().map(|code| code - XKB_OFFSET).collect())
}

/// What the keymap has on a key with a name.
const fn sym(named: Named) -> Keysym {
    match named {
        Named::Tab => Keysym::Tab,
        Named::Enter => Keysym::Return,
        Named::Escape => Keysym::Escape,
        Named::Space => Keysym::space,
        Named::Backspace => Keysym::BackSpace,
        Named::Delete => Keysym::Delete,
        Named::Insert => Keysym::Insert,
        Named::Home => Keysym::Home,
        Named::End => Keysym::End,
        Named::PageUp => Keysym::Prior,
        Named::PageDown => Keysym::Next,
        Named::Up => Keysym::Up,
        Named::Down => Keysym::Down,
        Named::Left => Keysym::Left,
        Named::Right => Keysym::Right,
        Named::Menu => Keysym::Menu,
        Named::Print => Keysym::Print,
        Named::Pause => Keysym::Pause,
        Named::F1 => Keysym::F1,
        Named::F2 => Keysym::F2,
        Named::F3 => Keysym::F3,
        Named::F4 => Keysym::F4,
        Named::F5 => Keysym::F5,
        Named::F6 => Keysym::F6,
        Named::F7 => Keysym::F7,
        Named::F8 => Keysym::F8,
        Named::F9 => Keysym::F9,
        Named::F10 => Keysym::F10,
        Named::F11 => Keysym::F11,
        Named::F12 => Keysym::F12,
    }
}

/// The key for a shortcut that was recorded, from what is on it without any modifier. None if a shortcut can't have it.
pub fn recorded(plain: u32) -> Option<Key> {
    // The number pad's keys count as the ordinary ones that do the same.
    let plain = match Keysym::new(plain) {
        Keysym::KP_Enter => Keysym::Return,
        Keysym::KP_Home => Keysym::Home,
        Keysym::KP_End => Keysym::End,
        Keysym::KP_Prior => Keysym::Prior,
        Keysym::KP_Next => Keysym::Next,
        Keysym::KP_Up => Keysym::Up,
        Keysym::KP_Down => Keysym::Down,
        Keysym::KP_Left => Keysym::Left,
        Keysym::KP_Right => Keysym::Right,
        Keysym::KP_Insert => Keysym::Insert,
        Keysym::KP_Delete => Keysym::Delete,
        Keysym::ISO_Left_Tab => Keysym::Tab,
        plain => plain,
    };
    let named = Named::ALL.iter().find(|&&named| sym(named) == plain).map(|&named| Key::Named(named));
    named.or_else(|| {
        let sign = plain.key_char()?;
        Letter::new(sign.to_ascii_uppercase()).map(Key::Letter).or_else(|| Sign::new(sign).map(Key::Sign))
    })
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

    fn ctrl(name: char) -> Chord {
        Chord::ctrl(false, letter(name))
    }

    fn letter(name: char) -> Key {
        Key::Letter(Letter::new(name.to_ascii_uppercase()).expect("a letter"))
    }

    fn on(group: u32) -> Keys {
        Keys { group: Some(group), ..Keys::default() }
    }

    #[test]
    fn us_shortcuts() {
        let us = keymap("us", "", "");
        assert_eq!(keys(ctrl('l'), &us, on(0)), Ok(vec![LEFT_CTRL, L]));
        assert_eq!(keys(Chord::ctrl(true, letter('t')), &us, on(0)), Ok(vec![LEFT_CTRL, LEFT_SHIFT, T]));
        assert_eq!(keys(Chord::ctrl(false, Key::TAB), &us, on(0)), Ok(vec![LEFT_CTRL, TAB]));
        assert_eq!(keys(Chord::ctrl(true, Key::TAB), &us, on(0)), Ok(vec![LEFT_CTRL, LEFT_SHIFT, TAB]));
    }

    #[test]
    fn letters_are_found_where_the_layout_has_them() {
        let german = keymap("de", "", "");
        assert_eq!(keys(ctrl('z'), &german, on(0)), Ok(vec![LEFT_CTRL, Y]));
        assert_eq!(keys(ctrl('y'), &german, on(0)), Ok(vec![LEFT_CTRL, Z]));
        assert_eq!(keys(ctrl('z'), &keymap("fr", "", ""), on(0)), Ok(vec![LEFT_CTRL, W]));
        assert_eq!(keys(ctrl('l'), &keymap("us", "dvorak", ""), on(0)), Ok(vec![LEFT_CTRL, P]));
    }

    #[test]
    fn two_keys_for_the_same_letter_are_fine() {
        assert_eq!(keys(ctrl('z'), &keymap("us", "colemak_dh", ""), on(0)), Ok(vec![LEFT_CTRL, 48]));
        assert_eq!(keys(Chord::ctrl(false, Key::TAB), &keymap("de", "neo", ""), on(0)), Ok(vec![LEFT_CTRL, TAB]));
    }

    #[test]
    fn caps_lock_makes_no_difference() {
        let us = keymap("us", "", "");
        let caps = Keys { locked: mask(&us, "Lock"), ..on(0) };
        for chord in [ctrl('l'), Chord::ctrl(true, letter('t')), Chord::ctrl(true, Key::TAB)] {
            assert_eq!(keys(chord, &us, caps), keys(chord, &us, on(0)), "{chord}");
        }
    }

    #[test]
    fn only_the_layout_in_use_counts() {
        let all = keymap("us,de,ru", ",,", "");
        assert_eq!(keys(ctrl('z'), &all, on(0)), Ok(vec![LEFT_CTRL, Z]));
        assert_eq!(keys(ctrl('z'), &all, on(1)), Ok(vec![LEFT_CTRL, Y]));
        assert_eq!(keys(ctrl('l'), &all, on(2)), Err(Problem::NotOnLayout("Russian".into())));
        assert_eq!(keys(Chord::ctrl(false, Key::TAB), &all, on(2)), Ok(vec![LEFT_CTRL, TAB]), "every layout has Tab");
    }

    #[test]
    fn an_unknown_layout_only_allows_what_is_the_same_on_all() {
        let unknown = Keys::default();
        let both = keymap("us,de", ",", "");
        assert_eq!(keys(ctrl('l'), &both, unknown), Ok(vec![LEFT_CTRL, L]));
        assert_eq!(keys(ctrl('z'), &both, unknown), Err(Problem::UnknownLayout));
        assert_eq!(keys(ctrl('z'), &keymap("de", "", ""), unknown), Ok(vec![LEFT_CTRL, Y]), "there is only one");
        assert_eq!(keys(ctrl('l'), &keymap("us,ru", ",", ""), unknown), Err(Problem::UnknownLayout));
        assert_eq!(keys(ctrl('l'), &keymap("ru", "", ""), unknown), Err(Problem::NotOnLayout("Russian".into())));
        assert_eq!(keys(ctrl('l'), &keymap("ru,us", ",", ""), unknown), Err(Problem::UnknownLayout));
    }

    #[test]
    fn other_modifiers_get_in_the_way() {
        let us = keymap("us", "", "");
        let with = |held, locked| keys(ctrl('l'), &us, Keys { group: Some(0), held, locked });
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
        assert_eq!(keys(ctrl('l'), &keymap("us", "", "ctrl:swapcaps"), on(0)), Ok(vec![CAPS, L]));
        assert_eq!(keys(ctrl('l'), &keymap("us", "", "ctrl:nocaps"), on(0)), Ok(vec![LEFT_CTRL, L]), "two Ctrl keys are fine");
    }

    #[test]
    fn every_modifier_and_key() {
        let us = keymap("us", "", "");
        let all = |key| Chord { meta: true, ctrl: true, alt: true, shift: true, key };
        let alone = |key| Chord { meta: false, ctrl: false, alt: false, shift: false, key };
        let sign = |sign| Key::Sign(Sign::new(sign).expect("a sign"));
        assert_eq!(keys(all(letter('t')), &us, on(0)), Ok(vec![125, LEFT_CTRL, 56, LEFT_SHIFT, T]));
        assert_eq!(keys(Chord { ctrl: false, ..Chord { alt: true, ..alone(Key::Named(Named::F4)) } }, &us, on(0)), Ok(vec![56, 62]));
        for (sign_, code) in [('1', 2), ('0', 11), ('-', 12), ('/', 53), ('`', 41)] {
            assert_eq!(keys(alone(sign(sign_)), &us, on(0)), Ok(vec![code]));
            assert_eq!(keys(Chord::ctrl(true, sign(sign_)), &us, on(0)), Ok(vec![LEFT_CTRL, LEFT_SHIFT, code]), "Shift is only held");
        }
        // Digits need Shift on a French keyboard, so its first key is known by its other sign.
        let french = keymap("fr", "", "");
        assert_eq!(keys(Chord::ctrl(false, sign('&')), &french, on(0)), Ok(vec![LEFT_CTRL, 2]));
        assert_eq!(keys(Chord::ctrl(false, sign('1')), &french, on(0)), Err(Problem::NotOnLayout("French".into())));
        // Every named key is on every layout, and is what is recorded when it is pressed.
        for &named in Named::ALL {
            for layout in ["us", "de", "fr", "ru", "jp"] {
                assert!(keys(all(Key::Named(named)), &keymap(layout, "", ""), on(0)).is_ok(), "{layout} {named:?}");
            }
            assert_eq!(recorded(sym(named).raw()), Some(Key::Named(named)));
        }
        assert_eq!(recorded(Keysym::t.raw()), Some(letter('t')));
        assert_eq!(recorded(Keysym::KP_7.raw()), Some(sign('7')));
        assert_eq!(recorded(Keysym::KP_Enter.raw()), Some(Key::Named(Named::Enter)));
        for none in [Keysym::XF86_AudioPlay, Keysym::Control_L, Keysym::dead_acute, Keysym::NoSymbol] {
            assert_eq!(recorded(none.raw()), None, "{none:?}");
        }
    }

    #[test]
    fn names() {
        assert_eq!(ctrl('l').to_string(), "Ctrl+L");
        assert_eq!(Chord::ctrl(true, letter('t')).to_string(), "Ctrl+Shift+T");
        assert_eq!(Chord::ctrl(false, Key::TAB).to_string(), "Ctrl+Tab");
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
            let missing: String = ('a'..='z').filter(|&c| keys(ctrl(c), &keymap, on(0)).is_err()).collect();
            match missing.len() {
                0 => full += 1,
                26 => none.push(name),
                _ => some.push(format!("{name}:{missing}")),
            }
            assert!(keys(Chord::ctrl(false, Key::TAB), &keymap, on(0)).is_ok(), "{layout} {variant} has no Tab");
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
