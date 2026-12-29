//! What a button of the panel looks like.
//!
//! A tile that can't act shows that in its words, its outline and a small icon, so never in its color alone.

use gtk::prelude::*;
use gtk::{graphene, gsk, pango};
use pointslate_core::placement::{GAP, PADDING, SCALES, TILE, full_size, size_at};
use pointslate_core::profile::{Action, Backdrop, Button, Icon};

use crate::chord::Problem;
use crate::icon::{self, Picture};
use crate::{images, paint};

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
            Self::Blocked(problem) => problem.hint(),
            Self::NoPlayer => "No player",
            Self::ChoosePlayer => "Choose player",
        }
    }
}

/// The line under a tile's name. A media button names its player, where it is known which that is.
fn hint(action: Action, trouble: Option<&Trouble>, player: Option<&str>) -> String {
    match (trouble, action) {
        (Some(trouble), _) => trouble.hint().to_owned(),
        (None, Action::Chord(chord)) => chord.to_string(),
        (None, Action::Media(_)) => player.unwrap_or("Media").to_owned(),
        (None, Action::Move) => "Drag".to_owned(),
    }
}

/// What a screen reader says for a tile: its name, and what it does or why it can't.
pub fn spoken(button: &Button, trouble: Option<&Trouble>, player: Option<&str>) -> String {
    format!("{}, {}", button.label.as_str(), hint(button.action, trouble, player))
}

/// A color or an image that something is drawn on, which can be see-through while the rest isn't.
struct Behind {
    root: gtk::Overlay,
    picture: gtk::Picture,
}

impl Behind {
    fn new(class: &str) -> Self {
        // The image covers all of it, whatever its shape is, and has no say in how large that is.
        let picture = gtk::Picture::builder()
            .content_fit(gtk::ContentFit::Cover)
            .can_shrink(true)
            .accessible_role(gtk::AccessibleRole::Presentation)
            .visible(false)
            .build();
        let root = gtk::Overlay::builder().css_classes([class]).accessible_role(gtk::AccessibleRole::Presentation).build();
        root.set_child(Some(&gtk::Box::builder().accessible_role(gtk::AccessibleRole::Presentation).build()));
        root.add_overlay(&picture);
        // Its corners are round.
        root.set_overflow(gtk::Overflow::Hidden);
        Self { root, picture }
    }

    /// Returns whether there is an image.
    fn show(&self, backdrop: &Backdrop, area: Option<images::Area>) -> bool {
        let image = backdrop.image.as_ref().and_then(|image| images::texture(image, area));
        self.picture.set_paintable(image.as_ref());
        self.picture.set_visible(image.is_some());
        self.root.set_opacity(f64::from(backdrop.opacity) / 100.0);
        image.is_some()
    }

    /// `above` on this, with a size of its own.
    fn under(&self, above: &impl IsA<gtk::Widget>, class: &[&str], role: gtk::AccessibleRole) -> gtk::Overlay {
        let whole = gtk::Overlay::builder().css_classes(class.to_vec()).accessible_role(role).child(&self.root).build();
        whole.add_overlay(above);
        whole.set_measure_overlay(above, true);
        whole
    }
}

/// A button lets so much through that its color doesn't count any more for the color of its words.
const BARE: u8 = 50;

pub struct TileView {
    pub root: gtk::Overlay,
    hint: gtk::Label,
    /// The hint, with the cue before it while there is trouble.
    line: gtk::Box,
    cue: Picture,
}

impl TileView {
    /// A tile of the panel is a button for screen readers too. One inside something that has a role of its own, or in
    /// a picture of a panel, gets [`gtk::AccessibleRole::Presentation`].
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
        let content = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(1)
            .valign(gtk::Align::Center)
            .css_classes(["words"])
            .build();
        if button.icon != Icon::Nothing {
            content.append(&Picture::new(22, icon::of(button.icon)).area);
        }
        content.append(&name);
        content.append(&line);
        let color = paint::class(button.color);
        let fill = Behind::new("fill");
        let root = fill.under(&content, &["tile", &color], role);
        // As large as the panel can be, on a screen at 200%.
        let most = 2 * SCALES.end() / 1000;
        let cells = i32::from(button.span.cells());
        let area = ((cells * (TILE.0 + GAP) - GAP) * most, TILE.1 * most);
        if fill.show(&button.fill, Some(area)) || button.fill.opacity < BARE {
            root.add_css_class("bare");
        }
        if let Some(ink) = button.ink {
            root.add_css_class(&format!("ink-{}", ink.name()));
        }
        Self { root, hint, line, cue }
    }

    /// Whether the mouse is over it.
    pub fn light(&self, on: bool) {
        if on { self.root.add_css_class("over") } else { self.root.remove_css_class("over") }
    }

    /// `off` means that the panel's mode lets no tile act. `player` is the media player that the panel's media buttons
    /// are for.
    pub fn draw(&self, button: &Button, off: bool, pressed: bool, trouble: Option<&Trouble>, player: Option<&str>) {
        let media = matches!(button.action, Action::Media(_));
        // The one that drags the panel works in every mode.
        let off = off && button.action != Action::Move;
        // What is wrong with a button is seen on every one.
        self.line.set_visible(button.hint || trouble.is_some());
        for (class, wanted) in [("off", off), ("pressed", pressed), ("blocked", trouble.is_some()), ("media", media)] {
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
        self.hint.set_label(&hint);
    }
}

/// Something that is drawn larger or smaller than it is laid out, with everything in it: a panel, or a picture of one.
pub struct Scaled {
    pub root: gtk::Fixed,
    /// The panel at 100%, with its background.
    pub slate: gtk::Overlay,
    /// The tiles, and whatever is added below them.
    pub content: gtk::Box,
    behind: Behind,
}

impl Scaled {
    pub fn new(tiles: &gtk::Grid, role: gtk::AccessibleRole) -> Self {
        let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
        content.append(tiles);
        let behind = Behind::new("backdrop");
        let slate = behind.under(&content, &["slate"], role);
        let root = gtk::Fixed::new();
        root.put(&slate, 0.0, 0.0);
        Self { root, slate, content, behind }
    }

    /// Shows what is behind the tiles.
    pub fn show(&self, background: &Backdrop) {
        self.behind.show(background, None);
    }

    /// `grid` is how many columns and rows of tiles are in it, and `padding` the space around them all.
    pub fn resize(&self, scale: i32, grid: (u8, u8), padding: i32) {
        if let Some(tiles) = self.content.first_child() {
            tiles.set_margin_top(padding);
            tiles.set_margin_bottom(padding);
            tiles.set_margin_start(padding);
            tiles.set_margin_end(padding);
        }
        let (width, height) = full_size(grid, padding);
        self.slate.set_size_request(width, height);
        let factor = scale as f32 / 1000.0;
        let transform = gsk::Transform::new().translate(&graphene::Point::zero()).scale(factor, factor);
        self.root.set_child_transform(&self.slate, Some(&transform));
        let (width, height) = size_at(scale, grid, padding);
        self.root.set_size_request(width, height);
    }
}

/// The scale of a picture of a panel in a window: small, and smaller for a panel with many buttons.
pub fn picture_scale(grid: (u8, u8)) -> i32 {
    let (width, height) = full_size(grid, PADDING);
    // In whole percents.
    10 * 77.min(PICTURE.0 * 100 / width).min(PICTURE.1 * 100 / height).max(40)
}

/// The most room that a picture takes.
pub const PICTURE: (i32, i32) = (340, 290);

/// Where a picture goes. One that is still too large scrolls.
pub fn picture_frame(picture: &Scaled) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .child(&picture.root)
        .propagate_natural_width(true)
        .propagate_natural_height(true)
        .max_content_width(PICTURE.0)
        .max_content_height(PICTURE.1)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Start)
        .build()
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
            #[cfg(target_os = "linux")]
            {
                assert_eq!(shown(Trouble::Blocked(Problem::NotOnLayout("Russian".to_owned()))), "Not on this layout");
                assert_eq!(shown(Trouble::Blocked(Problem::UnknownLayout)), "Which layout?");
            }
            #[cfg(windows)]
            assert_eq!(shown(Trouble::Blocked(Problem::NotOnLayout)), "Not on this layout");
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
