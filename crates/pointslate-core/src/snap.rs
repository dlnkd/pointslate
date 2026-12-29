//! Where a panel that is being dragged stops next to the edges of other programs' windows.

/// How near an edge has to be for the panel to go to it, in logical pixels at 100%. KWin's own windows do it at 10 too.
pub const REACH: i32 = 10;

/// Where a window is: the first point that it has, and the first one after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// More windows than this aren't looked at. Nobody finds an edge among so many.
const MOST: usize = 200;

impl Area {
    pub const fn new(left: i32, top: i32, width: i32, height: i32) -> Self {
        Self { left, top, right: left.saturating_add(width), bottom: top.saturating_add(height) }
    }

    /// Reads what the script in KWin sends: "left,top,width,height" for each window, with a space between two of them. A
    /// part that isn't that is left out.
    pub fn list(text: &str) -> Vec<Self> {
        let area = |text: &str| {
            let mut numbers = text.split(',').map(|number| number.parse::<i32>().ok());
            let mut next = || numbers.next()?;
            let (left, top, width, height) = (next()?, next()?, next()?, next()?);
            (width > 0 && height > 0 && numbers.next().is_none()).then(|| Self::new(left, top, width, height))
        };
        text.split_whitespace().filter_map(area).take(MOST).collect()
    }

    /// The same with x and y in each other's place, so that one rule is enough for both.
    const fn turned(self) -> Self {
        Self { left: self.top, top: self.left, right: self.bottom, bottom: self.right }
    }
}

/// Where the top left of a panel goes that was dragged to `at`. Its sides go to the nearest edges of windows that are
/// within `reach`: next to a window, or in line with it. The windows are in their order on the screen, with the uppermost
/// first, and an edge counts only where the user can see it.
pub fn snap(at: (i32, i32), size: (i32, i32), windows: &[Area], reach: i32) -> (i32, i32) {
    let panel = Area::new(at.0, at.1, size.0, size.1);
    let turned: Vec<_> = windows.iter().map(|window| window.turned()).collect();
    (at.0 + nearest(panel, windows, reach), at.1 + nearest(panel.turned(), &turned, reach))
}

/// How far the panel has to go to the right for the nearest left or right edge of a window.
fn nearest(panel: Area, windows: &[Area], reach: i32) -> i32 {
    let mut best: Option<i32> = None;
    for (index, window) in windows.iter().enumerate() {
        for edge in [window.left, window.right] {
            for by in [edge.saturating_sub(panel.left), edge.saturating_sub(panel.right)] {
                // Of two that are as near, the one of the upper window.
                let nearer = by.saturating_abs() <= reach && best.is_none_or(|best| by.abs() < best.abs());
                if nearer && is_seen(edge, (window.top, window.bottom), panel, &windows[..index], reach) {
                    best = Some(by);
                }
            }
        }
    }
    best.unwrap_or(0)
}

/// Whether any of an edge that goes from top to bottom can be seen beside the panel, with these windows above it.
fn is_seen(edge: i32, (top, bottom): (i32, i32), panel: Area, above: &[Area], reach: i32) -> bool {
    // A little further than the panel, so that one right below a window can be in line with it.
    let mut from = top.max(panel.top.saturating_sub(reach));
    let to = bottom.min(panel.bottom.saturating_add(reach));
    let mut covers: Vec<_> =
        above.iter().filter(|window| window.left < edge && edge < window.right).map(|window| (window.top, window.bottom)).collect();
    covers.sort_unstable();
    for (top, bottom) in covers {
        if top > from {
            break;
        }
        from = from.max(bottom);
    }
    from < to
}
