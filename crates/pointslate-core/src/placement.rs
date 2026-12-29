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
/// is dragged and, at its corners, resized. The sizes in style.css are these too.
pub const TILE: (i32, i32) = (130, 92);
pub const GAP: i32 = 6;
/// As much as the user wants it to be, and this much until they say. It gets larger and smaller with the rest.
pub const PADDING: i32 = 16;
pub const PADDINGS: std::ops::RangeInclusive<i32> = 4..=80;

/// A scale is in tenths of a percent, so 1000 is the normal size. In whole percents the panel would jump by several pixels
/// at a time while a corner is pulled.
///
/// This is how small and how large the user can make the panel. The words on its buttons can still be read at the least.
pub const SCALES: std::ops::RangeInclusive<i32> = 700..=3000;
/// A panel with too many buttons for its screen gets smaller than that, so that all of them can be reached. But not
/// smaller than this.
const LEAST: i32 = 250;

/// The width and height of a panel with this many columns and rows, and this much space around them, at 100%.
pub const fn full_size((columns, rows): (u8, u8), padding: i32) -> (i32, i32) {
    let (columns, rows) = (columns as i32, rows as i32);
    (2 * padding + columns * (TILE.0 + GAP) - GAP, 2 * padding + rows * (TILE.1 + GAP) - GAP)
}

/// The same at another scale. Everything on the panel gets larger and smaller together.
pub const fn size_at(scale: i32, grid: (u8, u8), padding: i32) -> (i32, i32) {
    let (width, height) = full_size(grid, padding);
    ((width * scale + 999) / 1000, (height * scale + 999) / 1000)
}

/// The scale up to this one at which all of a panel is on a screen.
pub fn fit(scale: i32, grid: (u8, u8), padding: i32, (width, height): (i32, i32)) -> i32 {
    let full = full_size(grid, padding);
    scale.min(width * 1000 / full.0).min(height * 1000 / full.1).max(LEAST)
}

/// What a scale comes to where everything is this much larger, in percent. For a desktop that leaves that to its apps.
pub const fn enlarged(scale: i32, percent: i32) -> i32 {
    (scale * percent + 50) / 100
}

/// The other way: the scale to keep. Enlarged again, it is as near as a kept one can be, and then always the same.
pub fn reduced(scale: i32, percent: i32) -> i32 {
    if percent == 100 { scale } else { ((scale * 100 + percent / 2) / percent).clamp(*SCALES.start(), *SCALES.end()) }
}

/// The corner of the panel that the user took hold of, to make the panel larger or smaller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grip {
    pub left: bool,
    pub top: bool,
}

impl Grip {
    /// How far a corner goes along both edges, at 100%. The rest of the space around the buttons drags the panel.
    const LONG: f64 = 24.0;

    /// The corner at a position on a panel of this size, if it is in one.
    pub fn at((x, y): (f64, f64), scale: i32, (width, height): (i32, i32)) -> Option<Self> {
        let long = Self::LONG * f64::from(scale) / 1000.0;
        let (left, top) = (x < long, y < long);
        ((left || f64::from(width) - x < long) && (top || f64::from(height) - y < long)).then_some(Self { left, top })
    }

    /// The scale and the place of a panel after this corner was pulled by this much. The opposite corner stays where it is,
    /// and all of the panel stays on its screen. `at` and `size` are from before.
    pub fn pull(
        self,
        by: (f64, f64),
        (grid, padding): ((u8, u8), i32),
        at: (i32, i32),
        size: (i32, i32),
        screen: (i32, i32),
    ) -> (i32, (i32, i32)) {
        let full = full_size(grid, padding);
        let pulled = |size: i32, by: f64, back: bool| f64::from(size) + if back { -by } else { by };
        let (width, height) = (pulled(size.0, by.0, self.left), pulled(size.1, by.1, self.top));
        let (w, h) = (f64::from(full.0), f64::from(full.1));
        // The nearest point on the way that the corner can go.
        let wanted = (width * w + height * h) / (w * w + h * h);
        let end = (at.0 + size.0, at.1 + size.1);
        let room = (if self.left { end.0 } else { screen.0 - at.0 }, if self.top { end.1 } else { screen.1 - at.1 });
        let scale = ((wanted * 1000.0).round() as i32).clamp(*SCALES.start(), *SCALES.end());
        let scale = fit(scale, grid, padding, room);
        (scale, self.held(at, size, size_at(scale, grid, padding)))
    }

    /// Where the top left of the panel goes when it gets another size and the opposite corner stays where it is. `at` and
    /// `size` are from before.
    pub const fn held(self, at: (i32, i32), size: (i32, i32), new: (i32, i32)) -> (i32, i32) {
        (if self.left { at.0 + size.0 - new.0 } else { at.0 }, if self.top { at.1 + size.1 - new.1 } else { at.1 })
    }

    /// The name of the pointer for it.
    pub const fn cursor(self) -> &'static str {
        if self.left == self.top { "nwse-resize" } else { "nesw-resize" }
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
    /// As the user left it. On a small screen the panel can be smaller: see [`fit`].
    pub scale: i32,
    /// The space around the buttons, in pixels at 100%.
    pub padding: i32,
    /// The connector of the screen that the user chose, such as "DP-1". Without one, the desktop decides. The name stays
    /// while that screen is unplugged, so that the panel goes back to it later.
    pub screen: Option<String>,
}

impl Default for Placement {
    fn default() -> Self {
        Self { place: Place::Corner(Corner::BottomRight), scale: 1000, padding: PADDING, screen: None }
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
        format!("{{\"version\":5,{place},\"scale\":{},\"padding\":{},\"screen\":{screen}}}\n", self.scale, self.padding)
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
            Some(Self { place, scale, padding: PADDING, screen })
        };
        // Since version 5 in tenths of a percent, and before that in whole percents.
        let unit = |version: &Tree| match version.int()? {
            5 => Some(1),
            4 => Some(10),
            _ => None,
        };
        let scale = |scale: &Tree, tenths: i32| {
            let scale = scale.int().and_then(|n| i32::try_from(n).ok())?.checked_mul(tenths)?;
            (LEAST..=*SCALES.end()).contains(&scale).then_some(scale)
        };
        let corner = |corner: Tree| corner.one_of(Corner::ALL, Corner::name).map(Place::Corner);
        // Nobody has a screen that is larger. What doesn't fit on this one is put right by [`Place::on`].
        let part = |number: &Tree| number.int().and_then(|n| i32::try_from(n).ok()).filter(|n| (0..=100_000).contains(n));
        let padding = |padding: &Tree| padding.int().and_then(|n| i32::try_from(n).ok()).filter(|n| PADDINGS.contains(n));
        if let Some([version, x, y, size, space, screen]) = tree()?.fields(["version", "x", "y", "scale", "padding", "screen"]) {
            let tenths = unit(&version)?;
            let placement = build(Place::At(part(&x)?, part(&y)?), scale(&size, tenths)?, screen)?;
            return Some(Self { padding: padding(&space)?, ..placement });
        }
        if let Some([version, place, size, space, screen]) = tree()?.fields(["version", "corner", "scale", "padding", "screen"]) {
            let tenths = unit(&version)?;
            let placement = build(corner(place)?, scale(&size, tenths)?, screen)?;
            return Some(Self { padding: padding(&space)?, ..placement });
        }
        // From a test build before 0.2.0, where the space around the buttons was always the same.
        if let Some([version, x, y, size, screen]) = tree()?.fields(["version", "x", "y", "scale", "screen"]) {
            return is(&version, 3).then(|| build(Place::At(part(&x)?, part(&y)?), scale(&size, 10)?, screen))?;
        }
        if let Some([version, place, size, screen]) = tree()?.fields(["version", "corner", "scale", "screen"]) {
            return is(&version, 3).then(|| build(corner(place)?, scale(&size, 10)?, screen))?;
        }
        // The three sizes that there were before.
        let old = |size: &Tree| match size.as_str()? {
            "compact" => Some(770),
            "standard" => Some(1000),
            "large" => Some(1260),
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
