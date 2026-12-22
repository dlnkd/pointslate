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
    /// Not in this version of PointSlate.
    Unavailable,
}

impl Trouble {
    /// A few words for the tile itself.
    fn hint(&self) -> &'static str {
        match self {
            Self::Blocked(Problem::UnknownLayout | Problem::UnreportedLayout) => "Which layout?",
            Self::Blocked(_) => "Not on this layout",
            Self::Unavailable => "Not available yet",
        }
    }

    /// The same for a compact tile, which has no room for more. Its accessible name still has all of it.
    fn short_hint(&self) -> &'static str {
        match self {
            Self::Blocked(Problem::UnknownLayout | Problem::UnreportedLayout) => "Which layout?",
            Self::Blocked(_) => "Not on layout",
            Self::Unavailable => "Not yet",
        }
    }
}

/// The line under a tile's name.
fn hint(action: Action, trouble: Option<&Trouble>) -> String {
    match (trouble, action) {
        (Some(trouble), _) => trouble.hint().to_owned(),
        (None, Action::Chord(chord)) => chord.to_string(),
        (None, Action::Media(_)) => "Media".to_owned(),
    }
}

/// What a screen reader says for a tile: its name, and what it does or why it can't.
pub fn spoken(button: &Button, trouble: Option<&Trouble>) -> String {
    format!("{}, {}", button.label.as_str(), hint(button.action, trouble))
}

pub struct TileView {
    pub root: gtk::Box,
    picture: Picture,
    hint: gtk::Label,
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
        Self { root, picture, hint, cue }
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

    /// `off` means that the panel's mode lets no tile act.
    pub fn draw(&self, button: &Button, off: bool, pressed: bool, trouble: Option<&Trouble>, size: Size) {
        let blocked = matches!(trouble, Some(Trouble::Blocked(_)));
        let unavailable = matches!(trouble, Some(Trouble::Unavailable));
        for (class, wanted) in [("off", off && trouble.is_none()), ("pressed", pressed), ("blocked", blocked), ("unavailable", unavailable)]
        {
            if wanted { self.root.add_css_class(class) } else { self.root.remove_css_class(class) }
        }
        self.cue.set(if unavailable { icon::UNAVAILABLE } else { icon::WARNING });
        self.cue.area.set_visible(trouble.is_some());
        let hint = hint(button.action, trouble);
        self.root.update_property(&[gtk::accessible::Property::Label(&spoken(button, trouble))]);
        self.root.update_state(&[gtk::accessible::State::Disabled(off || trouble.is_some())]);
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
        let shown: Vec<_> = panel.buttons().iter().map(|button| (button.label.as_str(), hint(button.action, None))).collect();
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
            let shown = |trouble| hint(button.action, Some(&trouble));
            assert_eq!(shown(Trouble::Blocked(Problem::NotOnLayout("Russian".to_owned()))), "Not on this layout");
            assert_eq!(shown(Trouble::Blocked(Problem::UnknownLayout)), "Which layout?");
            assert_eq!(shown(Trouble::Unavailable), "Not available yet");
        }
    }
}
