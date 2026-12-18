//! PointSlate: a floating panel of shortcuts for KDE Plasma. There is no panel yet; P02 draws the first tile.

/// Also the name of the desktop file and the Flatpak, so it can't change after the first release.
const APP_ID: &str = "com.dlnkd.PointSlate";

fn main() {
    println!("PointSlate {} ({APP_ID})", env!("CARGO_PKG_VERSION"));
    println!("Nothing to show yet: the panel isn't built.");
}
