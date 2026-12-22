//! Where the panel is, how large it is, and the file that remembers it.
//!
//! This stays on this computer: panel files never have any of it.

use crate::profile::{COLUMNS, ROWS, Tree, named};

/// Space between the panel and the edges of the screen, in logical pixels like all sizes here.
pub const MARGIN: i32 = 16;

/// Room for the desktop's own panel, which also takes space from the screen. Plasma's normal one takes 46.
pub const TASKBAR: i32 = 56;

/// The largest file, in bytes. Nothing written here comes close.
pub const MAX_SIZE: usize = 4096;

named!(Corner { TopLeft = "top-left", TopRight = "top-right", BottomLeft = "bottom-left", BottomRight = "bottom-right" });
named!(Size { Compact = "compact", Standard = "standard", Large = "large" });
named!(Shown { Panel = "panel", Handle = "handle" });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placement {
    pub corner: Corner,
    /// What the user chose. On a small screen the panel can be smaller: see [`Size::fit`].
    pub size: Size,
    /// The handle is what is left of a collapsed panel.
    pub shown: Shown,
    /// The connector of the screen that the user chose, such as "DP-1". Without one, the desktop decides. The name stays
    /// while that screen is unplugged, so that the panel goes back to it later.
    pub screen: Option<String>,
}

impl Default for Placement {
    fn default() -> Self {
        Self { corner: Corner::BottomRight, size: Size::Standard, shown: Shown::Panel, screen: None }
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
        let (corner, size, shown) = (self.corner.name(), self.size.name(), self.shown.name());
        format!("{{\"version\":1,\"corner\":\"{corner}\",\"size\":\"{size}\",\"shown\":\"{shown}\",\"screen\":{screen}}}\n")
    }

    /// Returns None for anything that [`Self::to_json`] doesn't write. The panel then goes to its normal place.
    pub fn from_json(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > MAX_SIZE {
            return None;
        }
        let tree = Tree::parse(bytes).ok().filter(Tree::is_clean)?;
        let [version, corner, size, shown, screen] = tree.fields(["version", "corner", "size", "shown", "screen"])?;
        version.int().filter(|&version| version == 1)?;
        Some(Self {
            corner: corner.one_of(Corner::ALL, Corner::name)?,
            size: size.one_of(Size::ALL, Size::name)?,
            shown: shown.one_of(Shown::ALL, Shown::name)?,
            screen: Some(screen.text()?).filter(|name| !name.is_empty()),
        })
    }
}
