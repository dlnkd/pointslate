//! The user's images for buttons and slates. PointSlate keeps its own copy of each, no larger than it needs it and named
//! after what is in it, so the file that it came from can go.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::{fs, io};

use gtk::prelude::*;
use gtk::{gdk, gdk_pixbuf, glib};
use pointslate_core::profile::{Image, Profile};
use pointslate_core::store::Files;

use crate::panels::Folder;

/// The largest file that is read, in bytes.
pub const MAX_FILE: usize = 40 * 1024 * 1024;
/// No side of a copy is longer, in pixels. A slate can fill much of a large screen.
const LONGEST: i32 = 1600;
/// How many pixels an image may have. More than any camera's, and it still fits into the memory.
const MOST_PIXELS: i64 = 120_000_000;
const FOLDER: &str = "images";

thread_local! {
    /// Pictures own their textures. Share them while in use, without keeping discarded drafts alive.
    static SHOWN: RefCell<HashMap<Image, Option<glib::WeakRef<gdk::Texture>>>> = RefCell::default();
}

/// An image that was read, as the file that PointSlate keeps.
pub struct Copy {
    pub image: Image,
    png: Vec<u8>,
}

/// Why a file can't be used, for the end of a sentence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unusable {
    TooLarge,
    NoImage,
}

impl Unusable {
    pub const fn why(self) -> &'static str {
        match self {
            Self::TooLarge => "it is too large",
            Self::NoImage => "it isn't an image that PointSlate can read",
        }
    }
}

/// Reads an image and makes the copy. This takes a moment, so it isn't for the thread that draws.
pub fn read(content: &[u8]) -> Result<Copy, Unusable> {
    if content.len() > MAX_FILE {
        return Err(Unusable::TooLarge);
    }
    let loader = gdk_pixbuf::PixbufLoader::new();
    let too_large = Rc::new(Cell::new(false));
    let large = too_large.clone();
    // Known from the start of the file, before there is memory for all of it.
    loader.connect_size_prepared(move |_, width, height| large.set(i64::from(width) * i64::from(height) > MOST_PIXELS));
    let mut fine = true;
    for part in content.chunks(4096) {
        fine = loader.write(part).is_ok();
        if !fine || too_large.get() {
            break;
        }
    }
    // It has to be closed in any case, and says then whether the file was whole.
    let closed = loader.close().is_ok();
    if too_large.get() {
        return Err(Unusable::TooLarge);
    }
    let image = loader.pixbuf().filter(|_| fine && closed).ok_or(Unusable::NoImage)?;
    // Cameras say which way is up instead of turning the image.
    let image = image.apply_embedded_orientation().unwrap_or(image);
    let (width, height) = (image.width(), image.height());
    let factor = (f64::from(LONGEST) / f64::from(width.max(height))).min(1.0);
    let side = |long: i32| ((f64::from(long) * factor).round() as i32).max(1);
    let image = if factor < 1.0 { image.scale_simple(side(width), side(height), gdk_pixbuf::InterpType::Bilinear) } else { Some(image) };
    let png = image.and_then(|image| image.save_to_bufferv("png", &[]).ok()).ok_or(Unusable::NoImage)?;
    let digits = glib::compute_checksum_for_data(glib::ChecksumType::Sha256, &png).ok_or(Unusable::NoImage)?;
    let image = Image::new(digits[..32].to_owned()).expect("a checksum is made of these digits");
    Ok(Copy { image, png })
}

fn file_of(image: &Image) -> String {
    format!("{FOLDER}/{}.png", image.as_str())
}

/// Puts a copy into PointSlate's folder.
pub fn keep(folder: &Folder, copy: &Copy) -> io::Result<()> {
    let file = file_of(&copy.image);
    if folder.read(&file, MAX_FILE)?.as_ref() != Some(&copy.png) {
        fs::create_dir_all(folder.path(FOLDER))?;
        let new = format!("{file}.new");
        folder.write(&new, &copy.png)?;
        folder.rename(&new, &file)?;
    }
    SHOWN.with_borrow_mut(|shown| shown.remove(&copy.image));
    Ok(())
}

/// The image, to be drawn. None if its file is gone: then the color is there in its place.
pub fn texture(image: &Image) -> Option<gdk::Texture> {
    cached(image, || {
        let content = Folder::of_the_app().read(&file_of(image), MAX_FILE).ok().flatten();
        let texture = content.and_then(|content| gdk::Texture::from_bytes(&glib::Bytes::from_owned(content)).ok());
        if texture.is_none() {
            println!("images: one can't be read");
        }
        texture
    })
}

fn cached(image: &Image, read: impl FnOnce() -> Option<gdk::Texture>) -> Option<gdk::Texture> {
    SHOWN.with_borrow_mut(|shown| {
        match shown.get(image) {
            Some(None) => return None,
            Some(Some(weak)) if let Some(texture) = weak.upgrade() => return Some(texture),
            _ => {}
        }
        shown.retain(|_, entry| entry.as_ref().is_none_or(|weak| weak.upgrade().is_some()));
        let texture = read();
        shown.insert(image.clone(), texture.as_ref().map(ObjectExt::downgrade));
        texture
    })
}

/// Removes the copies that none of these panels has: images that were tried and not saved, or that were replaced.
pub fn tidy<'a>(folder: &Folder, panels: impl Iterator<Item = &'a Profile>) {
    let used: HashSet<String> = panels.flat_map(Profile::images).map(|image| format!("{}.png", image.as_str())).collect();
    let Ok(files) = fs::read_dir(folder.path(FOLDER)) else { return };
    let names = files.filter_map(|file| file.ok()?.file_name().into_string().ok());
    // Only what PointSlate put there.
    let ours = |name: &str| {
        let image = name.strip_suffix(".new").unwrap_or(name).strip_suffix(".png");
        image.is_some_and(|image| Image::new(image.to_owned()).is_some())
    };
    let gone = names.filter(|name| ours(name) && !used.contains(name)).filter(|name| folder.remove(&format!("{FOLDER}/{name}")).is_ok());
    let gone = gone.count();
    if gone > 0 {
        println!("images: {gone} not used any more");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_only_while_a_picture_uses_the_texture() {
        let image = Image::new("a".repeat(32)).unwrap();
        let load = || {
            let pixels = glib::Bytes::from_static(&[0, 0, 0, 255]);
            Some(gdk::MemoryTexture::new(1, 1, gdk::MemoryFormat::R8g8b8a8, &pixels, 4).upcast())
        };
        let first = cached(&image, load).unwrap();
        let weak = first.downgrade();
        let second = cached(&image, || panic!("already loaded")).unwrap();
        assert_eq!(first, second);
        drop((first, second));
        assert!(weak.upgrade().is_none());
        assert!(cached(&image, load).is_some());
    }

    fn png(width: i32, height: i32) -> Vec<u8> {
        let image = gdk_pixbuf::Pixbuf::new(gdk_pixbuf::Colorspace::Rgb, true, 8, width, height).expect("there is memory for it");
        image.fill(0x33aa_66ff);
        image.save_to_bufferv("png", &[]).expect("a file")
    }

    fn size(png: &[u8]) -> (i32, i32) {
        let loader = gdk_pixbuf::PixbufLoader::new();
        loader.write(png).expect("a file");
        loader.close().expect("all of it");
        loader.pixbuf().map(|image| (image.width(), image.height())).expect("an image")
    }

    #[test]
    fn a_copy_is_no_larger_than_it_has_to_be() {
        assert_eq!(read(&png(40, 20)).map(|copy| size(&copy.png)).ok(), Some((40, 20)));
        assert_eq!(read(&png(3200, 100)).map(|copy| size(&copy.png)).ok(), Some((1600, 50)));
        assert_eq!(read(&png(1, 4000)).map(|copy| size(&copy.png)).ok(), Some((1, 1600)));
        let name = |content: &[u8]| read(content).ok().map(|copy| copy.image);
        assert_eq!(name(&png(40, 20)), name(&png(40, 20)));
        assert_ne!(name(&png(40, 20)), name(&png(20, 40)));
    }

    #[test]
    fn what_is_no_image_is_refused() {
        let whole = png(300, 300);
        for bad in [&b""[..], b"{}", b"\x89PNG\r\n\x1a\n", &whole[..40]] {
            assert_eq!(read(bad).err(), Some(Unusable::NoImage), "{} bytes", bad.len());
        }
        // One that says it is 60000 pixels wide and high. Nobody makes room for that.
        let mut huge = whole;
        huge[16..24].copy_from_slice(&[0, 0, 0xea, 0x60, 0, 0, 0xea, 0x60]);
        assert!(read(&huge).is_err());
    }

    #[test]
    fn only_images_that_no_panel_has_are_removed() {
        let folder = Folder::at(std::env::temp_dir().join(format!("pointslate-images-{}", std::process::id())));
        let (one, other) = (read(&png(4, 4)).expect("an image"), read(&png(5, 5)).expect("an image"));
        for copy in [&one, &other, &one] {
            keep(&folder, copy).expect("there is room");
        }
        fs::write(folder.path("images/holiday.png"), "mine").expect("the folder is there");
        let mut panel = Profile::browser();
        panel.background.image = Some(one.image.clone());
        tidy(&folder, [panel].iter());
        let there = |name: &str| folder.exists(name);
        assert_eq!((there(&file_of(&one.image)), there(&file_of(&other.image)), there("images/holiday.png")), (true, false, true));
        fs::remove_dir_all(folder.path("")).expect("nothing else uses it");
    }
}
