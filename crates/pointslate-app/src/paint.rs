//! The colors of buttons in GTK's style sheet, and the user's saved ones in the folder for settings.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::io;

use gtk::gdk;
use pointslate_core::palette::{MAX_SIZE, Palette};
use pointslate_core::profile::{Color, Paint, Rgb};
use pointslate_core::store::Files;

const STYLE: &str = include_str!("style.css");
/// The user's own colors go before this, with the other ones.
const AFTER: &str = "/* After the colors";

struct Sheet {
    provider: gtk::CssProvider,
    own: BTreeSet<[u8; 3]>,
}

thread_local! {
    static SHEET: RefCell<Option<Sheet>> = const { RefCell::new(None) };
}

/// Puts PointSlate's style sheet to use.
pub fn style(display: &gdk::Display) {
    let provider = gtk::CssProvider::new();
    provider.load_from_string(STYLE);
    gtk::style_context_add_provider_for_display(display, &provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
    SHEET.set(Some(Sheet { provider, own: BTreeSet::new() }));
}

/// The style class of a color, for a tile or a swatch.
pub fn class(paint: Paint) -> String {
    let Paint::Own(color) = paint else { return format!("color-{}", paint.name()) };
    SHEET.with_borrow_mut(|sheet| {
        if let Some(sheet) = sheet
            && sheet.own.insert(color.0)
        {
            let (before, after) = STYLE.split_once(AFTER).expect("the style sheet has it");
            let own: String = sheet.own.iter().map(|&color| rules(Rgb(color))).collect();
            sheet.provider.load_from_string(&format!("{before}{own}{AFTER}{after}"));
        }
    });
    own_class(color)
}

/// What a color of PointSlate's own is in the style sheet, for a start with a custom one.
pub const fn code(color: Color) -> &'static str {
    match color {
        Color::Mint => "#9ceacd",
        Color::Sky => "#b3d9fe",
        Color::Lilac => "#cdc3ff",
        Color::Amber => "#ffd28d",
        Color::Rose => "#ffbebc",
        Color::Slate => "#32445c",
    }
}

fn own_class(color: Rgb) -> String {
    format!("own-{}", &color.to_string()[1..])
}

fn rules(color: Rgb) -> String {
    let class = own_class(color);
    // As much darker as the other colors are while the panel can't act.
    let off = Rgb(color.0.map(|part| (f64::from(part) * 0.7).round() as u8));
    format!(
        ".tile.{class} .fill {{ background: {color}; }}\n.tile.{class} {{ color: {}; }}\n\
         .tile.{class}.off .fill {{ background: {off}; }}\n.tile.{class}.off {{ color: {}; }}\n\
         button.swatch.{class} {{ background-color: {color}; }}\n",
        text(color),
        text(off)
    )
}

const DARK: Rgb = Rgb([0x14, 0x23, 0x34]);
const LIGHT: Rgb = Rgb([0xff; 3]);

/// The color of the words on a color: whichever of the two stands out more.
fn text(on: Rgb) -> Rgb {
    if contrast(DARK, on) >= contrast(LIGHT, on) { DARK } else { LIGHT }
}

/// How much two colors stand out from each other, from 1 to 21, by the rule of the WCAG.
fn contrast(one: Rgb, other: Rgb) -> f64 {
    let light = |Rgb(parts): Rgb| {
        let [red, green, blue] = parts.map(|part| {
            let part = f64::from(part) / 255.0;
            if part <= 0.04045 { part / 12.92 } else { ((part + 0.055) / 1.055).powf(2.4) }
        });
        0.2126 * red + 0.7152 * green + 0.0722 * blue + 0.05
    };
    let (one, other) = (light(one), light(other));
    one.max(other) / one.min(other)
}

const SAVED: &str = "colors.json";
const NEW: &str = "colors.new.json";
/// Where a file goes that can't be read, when another one takes its place.
const UNREADABLE: &str = "colors.unreadable.json";

/// The colors that the user saved.
pub fn load(files: &impl Files) -> Palette {
    read(files).unwrap_or_else(|| {
        println!("colors: the saved ones can't be read");
        Palette::default()
    })
}

/// None if there is a file, but not one that can be read.
fn read(files: &impl Files) -> Option<Palette> {
    match files.read(SAVED, MAX_SIZE) {
        Ok(None) => Some(Palette::default()),
        Ok(Some(content)) => Palette::from_json(&content),
        Err(_) => None,
    }
}

/// The old file stays until the new one is complete.
pub fn save(files: &impl Files, palette: &Palette) -> io::Result<()> {
    if read(files).is_none() {
        files.rename(SAVED, UNREADABLE)?;
    }
    files.write(NEW, palette.to_json().as_bytes())?;
    files.rename(NEW, SAVED)?;
    files.sync()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_can_be_read_on_every_color() {
        for red in (0..=255).step_by(15) {
            for green in (0..=255).step_by(15) {
                for blue in (0..=255).step_by(15) {
                    let color = Rgb([red, green, blue]);
                    assert!(contrast(text(color), color) > 3.9, "{color}: {}", contrast(text(color), color));
                }
            }
        }
        assert_eq!((text(Rgb([0xff, 0xd2, 0x8d])), text(Rgb([0x32, 0x44, 0x5c]))), (DARK, LIGHT), "as on the colors that are there");
    }

    #[test]
    fn a_custom_color_starts_from_the_one_that_is_there() {
        for &color in Color::ALL {
            assert!(STYLE.contains(&format!(".tile.color-{} .fill {{ background: {};", color.name(), code(color))));
        }
    }

    #[test]
    fn a_new_color_goes_before_what_has_to_win_over_it() {
        assert_eq!(STYLE.matches(AFTER).count(), 1);
        assert!(STYLE.split_once(AFTER).is_some_and(|(_, after)| after.contains(".tile.blocked .fill {")));
        assert!(rules(Rgb([0x12, 0xab, 0])).starts_with(".tile.own-12ab00 .fill { background: #12ab00; }\n.tile.own-12ab00 { color: #"));
    }
}
