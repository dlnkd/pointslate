//! The colors that the user saved, to use them again. They stay on this computer: a panel's file has the colors of its
//! buttons, whether they are saved here or not.

use crate::profile::{Rgb, Tree};

/// How many there can be.
pub const MOST: usize = 12;
/// The largest file, in bytes. Nothing written here comes close.
pub const MAX_SIZE: usize = 4096;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Palette(Vec<Rgb>);

impl Palette {
    pub fn colors(&self) -> &[Rgb] {
        &self.0
    }

    /// Adds a color at the end. Returns false if it is there already, or if there is no room.
    pub fn save(&mut self, color: Rgb) -> bool {
        let new = self.0.len() < MOST && !self.0.contains(&color);
        if new {
            self.0.push(color);
        }
        new
    }

    pub fn forget(&mut self, color: Rgb) {
        self.0.retain(|&saved| saved != color);
    }

    pub fn to_json(&self) -> String {
        let colors: Vec<_> = self.0.iter().map(|color| format!("\"{color}\"")).collect();
        format!("{{\"version\":1,\"colors\":[{}]}}\n", colors.join(","))
    }

    /// Returns None for anything that [`Self::to_json`] doesn't write.
    pub fn from_json(bytes: &[u8]) -> Option<Self> {
        let tree = Some(bytes).filter(|bytes| bytes.len() <= MAX_SIZE).and_then(|bytes| Tree::parse(bytes).ok())?;
        let [version, colors] = tree.fields(["version", "colors"])?;
        version.int().filter(|&version| version == 1)?;
        let Tree::List(colors) = colors else { return None };
        let mut palette = Self::default();
        colors.iter().all(|color| color.as_str().and_then(Rgb::new).is_some_and(|color| palette.save(color))).then_some(palette)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_are_kept_in_order_and_once() {
        let mut palette = Palette::default();
        assert!(palette.save(Rgb([1, 2, 255])) && palette.save(Rgb([0, 0, 0])) && !palette.save(Rgb([1, 2, 255])));
        assert_eq!(palette.to_json(), "{\"version\":1,\"colors\":[\"#0102ff\",\"#000000\"]}\n");
        assert_eq!(Palette::from_json(palette.to_json().as_bytes()), Some(palette.clone()));
        palette.forget(Rgb([1, 2, 255]));
        assert_eq!(palette.colors(), [Rgb([0, 0, 0])]);
        for more in 1..MOST {
            assert!(palette.save(Rgb([more as u8; 3])));
        }
        assert!(!palette.save(Rgb([99; 3])), "it is full");
        assert_eq!(Palette::from_json(palette.to_json().as_bytes()), Some(palette));
    }

    #[test]
    fn anything_else_is_refused() {
        for colors in ["\"#0102FF\"", "\"0102ff\"", "\"#0102f\"", "\"#0102ff0\"", "\"mint\"", "1", "\"#010101\",\"#010101\"", "\"#é1010\""]
        {
            assert_eq!(Palette::from_json(format!("{{\"version\":1,\"colors\":[{colors}]}}").as_bytes()), None, "{colors}");
        }
        assert_eq!(Palette::from_json(b"{\"version\":2,\"colors\":[]}"), None);
        assert_eq!(Palette::from_json(b""), None);
    }
}
