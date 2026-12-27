//! Where the panel is, how large it is, and the file that remembers it.
//!
//! This stays on this computer: panel files never have any of it.

use crate::profile::{Tree, named};

/// Space between the panel and the edges of the screen, in logical pixels like all sizes here.
pub const MARGIN: i32 = 16;

/// Room for the desktop's own panel at the bottom of the screen. Plasma's normal one takes 46.
pub const TASKBAR: i32 = 56;

/// The largest file, in bytes. Nothing written here comes close.
pub const MAX_SIZE: usize = 4096;

named!(Corner { TopLeft = "top-left", TopRight = "top-right", BottomLeft = "bottom-left", BottomRight = "bottom-right" });

/// The width and height of a button at 100%, the space between two of them, and the space around them all, where the panel
/// is dragged and resized. The sizes in style.css are these too.
pub const TILE: (i32, i32) = (130, 92);
pub const GAP: i32 = 6;
pub const PADDING: i32 = 16;

/// How small and how large the user can make the panel, in percent. The words on its buttons can still be read at the
/// least.
pub const SCALES: std::ops::RangeInclusive<i32> = 70..=300;
/// A panel with too many buttons for its screen gets smaller than that, so that all of them can be reached. But not
/// smaller than this.
const LEAST: i32 = 25;

/// The width and height of a panel with this many columns and rows, at 100%.
pub const fn full_size((columns, rows): (u8, u8)) -> (i32, i32) {
    let (columns, rows) = (columns as i32, rows as i32);
    (2 * PADDING + columns * (TILE.0 + GAP) - GAP, 2 * PADDING + rows * (TILE.1 + GAP) - GAP)
}

/// The same at another scale. Everything on the panel gets larger and smaller together.
pub const fn size_at(scale: i32, grid: (u8, u8)) -> (i32, i32) {
    let (width, height) = full_size(grid);
    ((width * scale + 99) / 100, (height * scale + 99) / 100)
}

/// The scale up to this one at which all of a panel is on a screen.
pub fn fit(scale: i32, grid: (u8, u8), (width, height): (i32, i32)) -> i32 {
    let full = full_size(grid);
    scale.min(width * 100 / full.0).min(height * 100 / full.1).max(LEAST)
}

/// The edges of the panel that the user took hold of: one, or two that meet in a corner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Edges {
    pub left: bool,
    pub right: bool,
    pub top: bool,
    pub bottom: bool,
}

impl Edges {
    /// How far in from the panel's edge that is, at 100%. The rest of the space around the buttons drags the panel.
    const DEEP: f64 = 8.0;
    /// How far along the edges a corner goes.
    const CORNER: f64 = 20.0;

    /// The edges at a position on a panel of this size, or none.
    pub fn at((x, y): (f64, f64), scale: i32, (width, height): (i32, i32)) -> Option<Self> {
        let scale = f64::from(scale) / 100.0;
        let (right, bottom) = (f64::from(width) - x, f64::from(height) - y);
        let deep = Self::DEEP * scale;
        if x.min(y).min(right).min(bottom) >= deep {
            return None;
        }
        // Next to one edge, the other one of a corner counts from further away.
        let near = Self::CORNER * scale;
        let edges = Self { left: x < near, right: right < near, top: y < near, bottom: bottom < near };
        Some(edges)
    }

    /// The scale and the place of a panel after one of its edges or corners was pulled by this much. The other side stays
    /// where it is, and all of the panel stays on its screen. `at` and `size` are from before.
    pub fn pull(self, by: (f64, f64), grid: (u8, u8), at: (i32, i32), size: (i32, i32), screen: (i32, i32)) -> (i32, (i32, i32)) {
        let full = full_size(grid);
        let pulled = |size: i32, by: f64, back: bool| f64::from(size) + if back { -by } else { by };
        let (width, height) = (pulled(size.0, by.0, self.left), pulled(size.1, by.1, self.top));
        let (w, h) = (f64::from(full.0), f64::from(full.1));
        let wanted = match (self.left || self.right, self.top || self.bottom) {
            (true, false) => width / w,
            (false, _) => height / h,
            // The nearest point on the way that the corner can go.
            (true, true) => (width * w + height * h) / (w * w + h * h),
        };
        let end = (at.0 + size.0, at.1 + size.1);
        let room = (if self.left { end.0 } else { screen.0 - at.0 }, if self.top { end.1 } else { screen.1 - at.1 });
        let scale = ((wanted * 100.0).round() as i32).clamp(*SCALES.start(), *SCALES.end());
        let scale = fit(scale, grid, room);
        let size = size_at(scale, grid);
        (scale, (if self.left { end.0 - size.0 } else { at.0 }, if self.top { end.1 - size.1 } else { at.1 }))
    }

    /// The name of the pointer for them.
    pub const fn cursor(self) -> &'static str {
        match self {
            Self { left: true, top: true, .. } | Self { right: true, bottom: true, .. } => "nwse-resize",
            Self { left: true, bottom: true, .. } | Self { right: true, top: true, .. } => "nesw-resize",
            Self { left: true, .. } | Self { right: true, .. } => "ew-resize",
            _ => "ns-resize",
        }
    }
}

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
    /// In percent, as the user left it. On a small screen the panel can be smaller: see [`fit`].
    pub scale: i32,
    /// The connector of the screen that the user chose, such as "DP-1". Without one, the desktop decides. The name stays
    /// while that screen is unplugged, so that the panel goes back to it later.
    pub screen: Option<String>,
}

impl Default for Placement {
    fn default() -> Self {
        Self { place: Place::Corner(Corner::BottomRight), scale: 100, screen: None }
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

impl Placement {
    pub fn to_json(&self) -> String {
        let screen = serde_json::Value::from(self.screen.as_deref().unwrap_or_default());
        let place = match self.place {
            Place::Corner(corner) => format!("\"corner\":\"{}\"", corner.name()),
            Place::At(x, y) => format!("\"x\":{x},\"y\":{y}"),
        };
        format!("{{\"version\":3,{place},\"scale\":{},\"screen\":{screen}}}\n", self.scale)
    }

    /// Returns None for anything that no version of PointSlate writes. The panel then goes to its normal place.
    pub fn from_json(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > MAX_SIZE {
            return None;
        }
        let tree = || Tree::parse(bytes).ok().filter(Tree::is_clean);
        let is = |version: &Tree, wanted: i64| version.int() == Some(wanted);
        let build = |place: Place, scale: i32, screen: Tree| {
            let screen = Some(screen.text()?).filter(|name| !name.is_empty());
            Some(Self { place, scale, screen })
        };
        let scale = |scale: &Tree| scale.int().and_then(|n| i32::try_from(n).ok()).filter(|n| (LEAST..=*SCALES.end()).contains(n));
        let corner = |corner: Tree| corner.one_of(Corner::ALL, Corner::name).map(Place::Corner);
        // Nobody has a screen that is larger. What doesn't fit on this one is put right by [`Place::on`].
        let part = |number: &Tree| number.int().and_then(|n| i32::try_from(n).ok()).filter(|n| (0..=100_000).contains(n));
        if let Some([version, x, y, size, screen]) = tree()?.fields(["version", "x", "y", "scale", "screen"]) {
            return is(&version, 3).then(|| build(Place::At(part(&x)?, part(&y)?), scale(&size)?, screen))?;
        }
        if let Some([version, place, size, screen]) = tree()?.fields(["version", "corner", "scale", "screen"]) {
            return is(&version, 3).then(|| build(corner(place)?, scale(&size)?, screen))?;
        }
        // The three sizes that there were before.
        let old = |size: &Tree| match size.as_str()? {
            "compact" => Some(77),
            "standard" => Some(100),
            "large" => Some(126),
            _ => None,
        };
        // From a test build before 0.2.0.
        if let Some([version, x, y, size, screen]) = tree()?.fields(["version", "x", "y", "size", "screen"]) {
            return is(&version, 2).then(|| build(Place::At(part(&x)?, part(&y)?), old(&size)?, screen))?;
        }
        if let Some([version, place, size, screen]) = tree()?.fields(["version", "corner", "size", "screen"]) {
            return is(&version, 2).then(|| build(corner(place)?, old(&size)?, screen))?;
        }
        // From 0.1.0, which could also shrink the panel to a handle. There is no such thing any more:
        // it is shown.
        let [version, place, size, shown, screen] = tree()?.fields(["version", "corner", "size", "shown", "screen"])?;
        shown.text().filter(|shown| shown == "panel" || shown == "handle")?;
        is(&version, 1).then(|| build(corner(place)?, old(&size)?, screen))?
    }
}
