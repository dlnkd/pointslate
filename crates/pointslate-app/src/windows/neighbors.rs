//! Where other programs' windows are, for a panel that is dragged next to one. Windows tells every program that.

use pointslate_core::snap::Area;

/// The uppermost first, in the screens' own points like [`crate::floating::Screen::area`].
pub fn all() -> Vec<Area> {
    let area = |(left, top, width, height)| Area::new(left, top, width, height);
    pointslate_windows::window::others().into_iter().map(area).collect()
}
