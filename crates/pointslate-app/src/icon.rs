//! Simple line drawings in the color of the text next to them. They are part of the program, so they look the same with
//! every icon theme.

use gtk::prelude::*;
use gtk::{cairo, gsk};
use pointslate_core::profile::Icon;

mod lucide;
use lucide::LUCIDE;

/// The outline of a drawing in SVG's path language, on a square of [`SIZE`].
pub type Drawing = &'static str;

const SIZE: f64 = 24.0;

pub const WARNING: Drawing = "M12 3.5L22 20.5H2ZM12 10V14.5M12 17.4V17.5";

/// PointSlate's own pictures, each with what it is called and its drawing. More come from Lucide.
const OWN: [(Icon, &str, Drawing); 13] = [
    // Only for the list to choose from: a button with this one shows no picture.
    (Icon::Nothing, "No icon", "M4 8V4H8M11 4H13M16 4H20V8M20 11V13M20 16V20H16M13 20H11M8 20H4V16M4 13V11"),
    (Icon::Plus, "Plus", "M12 4V20M4 12H20"),
    (Icon::NextTab, "Arrow", "M3 8.5H13V4L21 12L13 20V15.5H3"),
    (Icon::Restore, "Turn back", "M4.6 4V9H9.6M4.6 9A8 8 0 1 1 4.6 15"),
    (Icon::Search, "Magnifier", "M3.5 10.5A7 7 0 1 1 17.5 10.5A7 7 0 1 1 3.5 10.5ZM15.5 15.5L21 21"),
    (Icon::Globe, "Globe", "M3 12A9 9 0 1 1 21 12A9 9 0 1 1 3 12ZM3 12H21M7.8 12A4.2 9 0 1 1 16.2 12A4.2 9 0 1 1 7.8 12Z"),
    (Icon::Star, "Star", "M12 2.5L14.9 9L22 9.7L16.7 14.5L18.2 21.5L12 17.8L5.8 21.5L7.3 14.5L2 9.7L9.1 9Z"),
    (Icon::Keyboard, "Keyboard", "M2 6H22V18H2ZM6 10V10.1M10 10V10.1M14 10V10.1M18 10V10.1M8 14H16"),
    (Icon::Undo, "Undo", "M9 4L4 9L9 14M4 9H14.5A5.5 5.5 0 0 1 14.5 20H8"),
    (Icon::Redo, "Redo", "M15 4L20 9L15 14M20 9H9.5A5.5 5.5 0 0 0 9.5 20H16"),
    (Icon::Play, "Play and pause", "M3 5V19L13 12ZM17 5V19M21 5V19"),
    (Icon::Next, "Next track", "M6 5V19L15 12ZM19 5V19"),
    (Icon::Previous, "Previous track", "M18 5V19L9 12ZM5 5V19"),
];

/// Every picture that a button can have, with what it is called, in the order to choose from.
pub fn all() -> impl Iterator<Item = (Icon, &'static str, Drawing)> {
    OWN.iter().chain(LUCIDE).copied()
}

pub fn of(icon: Icon) -> Drawing {
    all().find_map(|(other, _, drawing)| (other == icon).then_some(drawing)).expect("a test looks for each")
}

/// Shows a drawing. The text next to it has to say the same, so it doesn't speak for itself.
pub struct Picture {
    pub area: gtk::DrawingArea,
}

impl Picture {
    pub fn new(size: i32, drawing: Drawing) -> Self {
        let area = gtk::DrawingArea::builder()
            .accessible_role(gtk::AccessibleRole::Presentation)
            .content_width(size)
            .content_height(size)
            .halign(gtk::Align::Center)
            .valign(gtk::Align::Center)
            .build();
        area.set_draw_func(move |area, context, width, height| {
            let color = area.color();
            context.set_source_rgba(color.red().into(), color.green().into(), color.blue().into(), color.alpha().into());
            draw(drawing, context, width.min(height).into());
        });
        Self { area }
    }
}

fn draw(drawing: Drawing, context: &cairo::Context, size: f64) {
    context.scale(size / SIZE, size / SIZE);
    context.set_line_width(2.0);
    context.set_line_cap(cairo::LineCap::Round);
    context.set_line_join(cairo::LineJoin::Round);
    gsk::Path::parse(drawing).expect("a test reads them all").to_cairo(context);
    // This can only fail if the surface is gone, and then nobody sees the drawing anyway.
    let _ = context.stroke();
}

#[cfg(test)]
mod tests {
    use super::*;

    const OTHERS: [Drawing; 1] = [WARNING];

    /// The pixels of a drawing at twice its size, with a border around it.
    fn pixels(drawing: Drawing) -> Vec<Vec<bool>> {
        let mut surface = cairo::ImageSurface::create(cairo::Format::A8, 64, 64).expect("a small picture");
        let context = cairo::Context::new(&surface).expect("it can be drawn on");
        context.translate(8.0, 8.0);
        draw(drawing, &context, 48.0);
        drop(context);
        let stride = surface.stride() as usize;
        let data = surface.data().expect("nothing else uses it");
        data.chunks(stride).map(|row| row[..64].iter().map(|&ink| ink > 127).collect()).collect()
    }

    #[test]
    fn every_drawing_can_be_read_and_stays_inside_its_square() {
        for drawing in Icon::ALL.iter().map(|&icon| of(icon)).chain(OTHERS) {
            let pixels = pixels(drawing);
            let ink: Vec<_> = (0..64 * 64).map(|n| (n % 64, n / 64)).filter(|&(x, y): &(usize, usize)| pixels[y][x]).collect();
            assert!(ink.len() > 100, "{drawing} is almost empty");
            assert!(ink.iter().all(|(x, y)| (8..56).contains(x) && (8..56).contains(y)), "{drawing} leaves its square");
        }
    }

    #[test]
    fn every_picture_is_there_once_and_has_a_name_of_its_own() {
        assert_eq!(all().count(), Icon::ALL.len());
        assert!(Icon::ALL.iter().all(|&icon| !of(icon).is_empty()));
        let names: std::collections::BTreeSet<_> = all().map(|(_, name, _)| name.to_lowercase()).collect();
        assert_eq!(names.len(), Icon::ALL.len());
    }

    #[test]
    fn no_two_drawings_look_alike() {
        let all: Vec<_> = Icon::ALL.iter().map(|&icon| of(icon)).chain(OTHERS).map(|drawing| (drawing, pixels(drawing))).collect();
        for (n, (one, a)) in all.iter().enumerate() {
            for (other, b) in &all[..n] {
                let differ = a.iter().flatten().zip(b.iter().flatten()).filter(|(a, b)| a != b).count();
                assert!(differ > 40, "{one} and {other} differ in only {differ} pixels");
            }
        }
    }
}
