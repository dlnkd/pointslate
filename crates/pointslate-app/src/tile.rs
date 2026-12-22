//! What a button of the panel looks like.
//!
//! A tile that can't act shows that in its words, its outline and a small icon, so never in its color alone.

use gtk::pango;
use gtk::prelude::*;
use pointslate_core::placement::Size;
use pointslate_core::profile::{Action, Button};

use crate::chord::Problem;
use crate::icon::{self, Picture};

/// Why a tile can't act, whatever the panel's mode is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// Not on the keyboard layout in use. That can change at any time.
    Blocked(Problem),
    /// A media button with no player to ask: none is open, or the one it was for has closed.
    NoPlayer,
    /// A media button, while the user has to say which player it is for.
    ChoosePlayer,
}

impl Trouble {
    /// A few words for the tile itself.
    fn hint(&self) -> &'static str {
        match self {
            Self::Blocked(Problem::UnknownLayout | Problem::UnreportedLayout) => "Which layout?",
            Self::Blocked(_) => "Not on this layout",
            Self::NoPlayer => "No player",
            Self::ChoosePlayer => "Choose player",
        }
    }

    /// The same for a compact tile, which has no room for more. Its accessible name still has all of it.
    fn short_hint(&self) -> &'static str {
        match self {
            Self::Blocked(Problem::UnknownLayout | Problem::UnreportedLayout) => "Which layout?",
            Self::Blocked(_) => "Not on layout",
            Self::NoPlayer => "No player",
            Self::ChoosePlayer => "Which player?",
        }
    }
}

/// The line under a tile's name. A media button names its player, where it is known which that is.
fn hint(action: Action, trouble: Option<&Trouble>, player: Option<&str>) -> String {
    match (trouble, action) {
        (Some(trouble), _) => trouble.hint().to_owned(),
        (None, Action::Chord(chord)) => chord.to_string(),
        (None, Action::Media(_)) => player.unwrap_or("Media").to_owned(),
    }
}

/// What a screen reader says for a tile: its name, and what it does or why it can't.
pub fn spoken(button: &Button, trouble: Option<&Trouble>, player: Option<&str>) -> String {
    format!("{}, {}", button.label.as_str(), hint(button.action, trouble, player))
}

pub struct TileView {
    pub root: gtk::Box,
    picture: Picture,
    hint: gtk::Label,
    /// The hint, with the cue before it while there is trouble.
    line: gtk::Box,
    cue: Picture,
}

impl TileView {
    /// A tile that is a button for screen readers too.
    pub fn new(button: &Button) -> Self {
        Self::with_role(button, gtk::AccessibleRole::Button)
    }

    /// A tile inside something that has a role of its own gets [`gtk::AccessibleRole::Presentation`].
    pub fn with_role(button: &Button, role: gtk::AccessibleRole) -> Self {
        // The tiles decide how wide a name may be, and not the other way round.
        let name = gtk::Label::builder()
            .label(button.label.as_str())
            .css_classes(["name"])
            .justify(gtk::Justification::Center)
            .wrap(true)
            .wrap_mode(pango::WrapMode::WordChar)
            .lines(2)
            .ellipsize(pango::EllipsizeMode::End)
            .max_width_chars(1)
            .hexpand(true)
            .build();
        let cue = Picture::new(13, icon::WARNING);
        let hint = gtk::Label::new(None);
        let line = gtk::Box::builder().css_classes(["hint"]).spacing(4).halign(gtk::Align::Center).build();
        line.append(&cue.area);
        line.append(&hint);
        let content =
            gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(1).valign(gtk::Align::Center).vexpand(true).build();
        let picture = Picture::new(22, icon::of(button.icon));
        content.append(&picture.area);
        content.append(&name);
        content.append(&line);
        let color = format!("color-{}", button.color.name());
        let root = gtk::Box::builder().accessible_role(role).css_classes(["tile", &color]).build();
        root.append(&content);
        Self { root, picture, hint, line, cue }
    }

    /// Changes what style.css can't.
    pub fn resize(&self, size: Size) {
        let (picture, cue) = match size {
            Size::Compact => (18, 11),
            Size::Standard => (22, 13),
            Size::Large => (30, 16),
        };
        self.picture.resize(picture);
        self.cue.resize(cue);
    }

    /// `off` means that the panel's mode lets no tile act. `player` is the media player that the panel's media buttons
    /// are for.
    pub fn draw(&self, button: &Button, off: bool, pressed: bool, trouble: Option<&Trouble>, player: Option<&str>, size: Size) {
        let media = matches!(button.action, Action::Media(_));
        for (class, wanted) in [("off", off && trouble.is_none()), ("pressed", pressed), ("blocked", trouble.is_some()), ("media", media)] {
            if wanted { self.root.add_css_class(class) } else { self.root.remove_css_class(class) }
        }
        self.cue.area.set_visible(trouble.is_some());
        // A player's name can be longer than the tile is wide. It gets the width of the tile and no more, like the name
        // of the button. Shortcuts and the words for trouble are PointSlate's own, and are shown whole.
        let named = media && trouble.is_none() && player.is_some();
        self.line.set_halign(if named { gtk::Align::Fill } else { gtk::Align::Center });
        self.hint.set_hexpand(named);
        self.hint.set_max_width_chars(if named { 1 } else { -1 });
        self.hint.set_ellipsize(if named { pango::EllipsizeMode::End } else { pango::EllipsizeMode::None });
        if named {
            self.root.add_css_class("named")
        } else {
            self.root.remove_css_class("named")
        }
        let hint = hint(button.action, trouble, player);
        self.root.update_property(&[gtk::accessible::Property::Label(&spoken(button, trouble, player))]);
        // A tap on a tile that needs a player to be chosen opens that choice.
        let stuck = trouble.is_some_and(|trouble| *trouble != Trouble::ChoosePlayer);
        self.root.update_state(&[gtk::accessible::State::Disabled(off || stuck)]);
        match trouble {
            Some(trouble) if size == Size::Compact => self.hint.set_label(trouble.short_hint()),
            _ => self.hint.set_label(&hint),
        }
    }
}

#[cfg(test)]
mod tests {
    use pointslate_core::profile::Profile;

    use super::*;

    #[test]
    fn the_browser_panel_shows_what_each_tile_does() {
        let panel = Profile::browser();
        let shown: Vec<_> = panel.buttons().iter().map(|button| (button.label.as_str(), hint(button.action, None, None))).collect();
        let want = [
            ("New tab", "Ctrl+T"),
            ("Next tab", "Ctrl+Tab"),
            ("Reopen tab", "Ctrl+Shift+T"),
            ("Find", "Ctrl+F"),
            ("Address", "Ctrl+L"),
            ("Play / pause", "Media"),
        ];
        assert_eq!(shown, want.map(|(name, hint)| (name, hint.to_owned())));
    }

    #[test]
    fn trouble_takes_the_place_of_the_action() {
        for button in Profile::browser().buttons() {
            let shown = |trouble| hint(button.action, Some(&trouble), Some("Elisa"));
            assert_eq!(shown(Trouble::Blocked(Problem::NotOnLayout("Russian".to_owned()))), "Not on this layout");
            assert_eq!(shown(Trouble::Blocked(Problem::UnknownLayout)), "Which layout?");
            assert_eq!(shown(Trouble::NoPlayer), "No player");
            assert_eq!(shown(Trouble::ChoosePlayer), "Choose player");
        }
    }

    #[test]
    fn a_media_tile_names_its_player() {
        let panel = Profile::browser();
        let shown: Vec<_> = panel.buttons().iter().map(|button| hint(button.action, None, Some("Elisa"))).collect();
        assert_eq!(shown, ["Ctrl+T", "Ctrl+Tab", "Ctrl+Shift+T", "Ctrl+F", "Ctrl+L", "Elisa"]);
        assert_eq!(spoken(&panel.buttons()[5], None, Some("Elisa")), "Play / pause, Elisa");
        assert_eq!(spoken(&panel.buttons()[5], Some(&Trouble::NoPlayer), None), "Play / pause, No player");
    }
}
