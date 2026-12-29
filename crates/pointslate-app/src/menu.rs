//! The menu of PointSlate's icon in the tray, and the icon itself. How they get there is in `tray`.

use gtk::cairo;

/// What the user wants, by clicking the icon or from its menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wish {
    /// To show the panel if it is hidden, and to hide it otherwise.
    Toggle,
    /// To have the panel of this name on the screen. By its name, because the list can change while the menu is open.
    Use(String),
    Edit,
    /// To know what PointSlate is, and which version.
    About,
    Quit,
}

/// The menu's entries, by the numbers that the desktop knows them by. Its root is 0, and the lines have none to do.
pub const TOGGLE: i32 = 1;
pub const EDIT: i32 = 2;
pub const LINE: i32 = 3;
pub const QUIT: i32 = 4;
pub const SECOND_LINE: i32 = 5;
pub const ABOUT: i32 = 6;
/// The first panel. The others follow, and there are up to twelve.
pub const PANELS: i32 = 10;

/// Draws PointSlate's icon, as packaging/com.dlnkd.PointSlate.svg has it. The tray gets this instead of the icon's name:
/// after PointSlate was installed, Plasma finds an icon by that name only once the user has logged in again.
pub fn picture(size: i32) -> Result<Vec<u8>, cairo::Error> {
    let mut surface = cairo::ImageSurface::create(cairo::Format::ARgb32, size, size)?;
    {
        let context = cairo::Context::new(&surface)?;
        context.scale(f64::from(size) / 128.0, f64::from(size) / 128.0);
        let color = |(red, green, blue): (u8, u8, u8)| {
            context.set_source_rgb(f64::from(red) / 255.0, f64::from(green) / 255.0, f64::from(blue) / 255.0)
        };
        let block = |x: f64, y: f64, width: f64, height: f64, radius: f64| {
            use std::f64::consts::FRAC_PI_2;
            let corners = [
                (x + width - radius, y + radius),
                (x + width - radius, y + height - radius),
                (x + radius, y + height - radius),
                (x + radius, y + radius),
            ];
            context.new_sub_path();
            for (turn, (x, y)) in (-1..).zip(corners) {
                context.arc(x, y, radius, f64::from(turn) * FRAC_PI_2, f64::from(turn + 1) * FRAC_PI_2);
            }
            context.close_path();
            context.fill()
        };
        color((0x18, 0x26, 0x3b));
        block(8.0, 8.0, 112.0, 112.0, 26.0)?;
        color((0x9c, 0xea, 0xcd));
        block(20.0, 20.0, 88.0, 41.0, 12.0)?;
        color((0xb3, 0xd9, 0xfe));
        block(20.0, 67.0, 41.0, 41.0, 12.0)?;
        color((0xcd, 0xc3, 0xff));
        block(67.0, 67.0, 41.0, 41.0, 12.0)?;
    }
    surface.flush();
    let points = surface.data().map_err(|_| cairo::Error::SurfaceFinished)?;
    // Cairo has each point as one number, with its colors already made fainter by how solid it is. A row of these has
    // no gap after it.
    let points = points.as_chunks::<4>().0.iter().flat_map(|&point| {
        let [solid, red, green, blue] = u32::from_ne_bytes(point).to_be_bytes();
        let full = |part: u8| (u32::from(part) * 255).checked_div(u32::from(solid)).unwrap_or(0).min(255) as u8;
        [solid, full(red), full(green), full(blue)]
    });
    Ok(points.collect())
}

/// What the menu shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    pub hidden: bool,
    /// The names of the panels, and which one is in use.
    pub panels: Vec<String>,
    pub active: usize,
}

impl Shown {
    /// The menu from the top down.
    pub fn entries(&self) -> Vec<i32> {
        let panels = (PANELS..).zip(&self.panels).map(|(entry, _)| entry);
        [TOGGLE, LINE].into_iter().chain(panels).chain([SECOND_LINE, EDIT, ABOUT, QUIT]).collect()
    }

    pub fn panel(&self, entry: i32) -> Option<(usize, &String)> {
        let index = usize::try_from(entry.checked_sub(PANELS)?).ok()?;
        Some((index, self.panels.get(index)?))
    }

    /// What a click on this entry is for.
    pub fn wish(&self, entry: i32) -> Option<Wish> {
        match entry {
            TOGGLE => Some(Wish::Toggle),
            EDIT => Some(Wish::Edit),
            ABOUT => Some(Wish::About),
            QUIT => Some(Wish::Quit),
            _ => self.panel(entry).map(|(_, name)| Wish::Use(name.clone())),
        }
    }

    /// What an entry says, with an underscore before the letter to press. Lines say nothing.
    pub fn label(&self, entry: i32) -> Option<String> {
        let label = match entry {
            TOGGLE if self.hidden => "_Show slate",
            TOGGLE => "_Hide slate",
            EDIT => "_Edit slates…",
            ABOUT => "_About PointSlate",
            QUIT => "_Quit PointSlate",
            // One underscore would only mark the letter after it.
            _ => return self.panel(entry).map(|(_, name)| name.replace('_', "__")),
        };
        Some(label.to_owned())
    }
}
