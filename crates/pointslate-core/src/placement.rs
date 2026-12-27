//! Where the panel is, how large it is, and the file that remembers it.
//!
//! This stays on this computer: panel files never have any of it.

use crate::profile::{COLUMNS, ROWS, Tree, named};

/// Space between the panel and the edges of the screen, in logical pixels like all sizes here.
pub const MARGIN: i32 = 16;

/// Room for the desktop's own panel at the bottom of the screen. Plasma's normal one takes 46.
pub const TASKBAR: i32 = 56;

/// The largest file, in bytes. Nothing written here comes close.
pub const MAX_SIZE: usize = 4096;

named!(Corner { TopLeft = "top-left", TopRight = "top-right", BottomLeft = "bottom-left", BottomRight = "bottom-right" });
named!(Size { Compact = "compact", Standard = "standard", Large = "large" });

/// Where the panel is on its screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Next to a corner. The bottom right one is where the panel is until the user drags it. The others only come from
    /// files of PointSlate 0.1.0, where the panel had no other places.
    Corner(Corner),
    /// Where the user dragged it: the distance of its top left from the screen's.
    At(i32, i32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placement {
    pub place: Place,
    /// What the user chose. On a small screen the panel can be smaller: see [`Size::fit`].
    pub size: Size,
    /// The connector of the screen that the user chose, such as "DP-1". Without one, the desktop decides. The name stays
    /// while that screen is unplugged, so that the panel goes back to it later.
    pub screen: Option<String>,
}

impl Default for Placement {
    fn default() -> Self {
        Self { place: Place::Corner(Corner::BottomRight), size: Size::Standard, screen: None }
    }
}

impl Corner {
    pub const fn is_top(self) -> bool {
        matches!(self, Self::TopLeft | Self::TopRight)
    }

    pub const fn is_left(self) -> bool {
        matches!(self, Self::TopLeft | Self::BottomLeft)
    }
}

impl Place {
    /// Where the top left of a panel of this size goes on a screen of that size. All of the panel is on the screen,
    /// whatever screen it was put on: one that is dragged can't be lost, and neither can one whose screen got smaller.
    pub fn on(self, screen: (i32, i32), panel: (i32, i32)) -> (i32, i32) {
        let room = (screen.0 - panel.0, screen.1 - panel.1);
        let (x, y) = match self {
            Self::At(x, y) => (x, y),
            Self::Corner(corner) => {
                (if corner.is_left() { MARGIN } else { room.0 - MARGIN }, if corner.is_top() { MARGIN } else { room.1 - MARGIN - TASKBAR })
            }
        };
        (x.min(room.0).max(0), y.min(room.1).max(0))
    }
}

impl Size {
    /// The width and height of a tile.
    pub const fn tile(self) -> (i32, i32) {
        match self {
            Self::Compact => (100, 72),
            Self::Standard => (130, 92),
            Self::Large => (164, 116),
        }
    }

    /// The space between two tiles, and between the rows of the panel.
    pub const fn gap(self) -> i32 {
        match self {
            Self::Compact | Self::Standard => 6,
            Self::Large => 8,
        }
    }

    /// The width and height of the whole panel. The sizes in style.css have to add up to this.
    pub const fn panel(self) -> (i32, i32) {
        const PADDING: i32 = 12;
        let (columns, rows) = (COLUMNS as i32, ROWS as i32);
        let (width, height) = self.tile();
        let (buttons, note) = match self {
            Self::Compact => (48, 34),
            Self::Standard => (48, 38),
            Self::Large => (56, 44),
        };
        let gap = self.gap();
        (2 * PADDING + columns * width + (columns - 1) * gap, 2 * PADDING + buttons + rows * (height + gap) + gap + note)
    }

    /// The largest size up to this one that has room on a screen. If none has, it is the smallest.
    pub fn fit(self, (width, height): (i32, i32)) -> Self {
        let fits = |size: &Self| {
            let panel = size.panel();
            panel.0 + 2 * MARGIN <= width && panel.1 + 2 * MARGIN + TASKBAR <= height
        };
        let mut smaller = Self::ALL.iter().copied().rev().skip_while(|&size| size != self);
        smaller.find(fits).unwrap_or(Self::Compact)
    }
}

impl Placement {
    pub fn to_json(&self) -> String {
        let screen = serde_json::Value::from(self.screen.as_deref().unwrap_or_default());
        let place = match self.place {
            Place::Corner(corner) => format!("\"corner\":\"{}\"", corner.name()),
            Place::At(x, y) => format!("\"x\":{x},\"y\":{y}"),
        };
        format!("{{\"version\":2,{place},\"size\":\"{}\",\"screen\":{screen}}}\n", self.size.name())
    }

    /// Returns None for anything that neither [`Self::to_json`] nor PointSlate 0.1.0 writes. The panel then goes to its
    /// normal place.
    pub fn from_json(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > MAX_SIZE {
            return None;
        }
        let tree = || Tree::parse(bytes).ok().filter(Tree::is_clean);
        let is = |version: &Tree, wanted: i64| version.int() == Some(wanted);
        let build = |place: Place, size: Tree, screen: Tree| {
            let screen = Some(screen.text()?).filter(|name| !name.is_empty());
            Some(Self { place, size: size.one_of(Size::ALL, Size::name)?, screen })
        };
        if let Some([version, x, y, size, screen]) = tree()?.fields(["version", "x", "y", "size", "screen"]) {
            // Nobody has a screen that is larger. What doesn't fit on this one is put right by [`Place::on`].
            let part = |number: &Tree| number.int().and_then(|n| i32::try_from(n).ok()).filter(|n| (0..=100_000).contains(n));
            let place = Place::At(part(&x)?, part(&y)?);
            return is(&version, 2).then(|| build(place, size, screen))?;
        }
        if let Some([version, corner, size, screen]) = tree()?.fields(["version", "corner", "size", "screen"]) {
            let place = Place::Corner(corner.one_of(Corner::ALL, Corner::name)?);
            return is(&version, 2).then(|| build(place, size, screen))?;
        }
        // From 0.1.0, which could also shrink the panel to a handle. There is no such thing any more: it is shown.
        let [version, corner, size, shown, screen] = tree()?.fields(["version", "corner", "size", "shown", "screen"])?;
        shown.text().filter(|shown| shown == "panel" || shown == "handle")?;
        let place = Place::Corner(corner.one_of(Corner::ALL, Corner::name)?);
        is(&version, 1).then(|| build(place, size, screen))?
    }
}
