//! The icon in the desktop's tray: a click shows or hides the panel, and its menu has the rest.
//!
//! This is what KDE calls a StatusNotifierItem, with its menu as com.canonical.dbusmenu describes one. Both are objects
//! on the session bus that the desktop asks. PointSlate only tells the tray that they are there, and takes no name on
//! the bus for that: the tray calls the connection that told it.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ashpd::zbus;
use futures_util::StreamExt;
use gtk::glib;
use zbus::{ObjectPath, OwnedVariant, Variant};

use crate::menu::{LINE, SECOND_LINE, Shown, Wish, picture};

const WATCHER: &str = "org.kde.StatusNotifierWatcher";
const ITEM_PATH: &str = "/StatusNotifierItem";
const MENU_PATH: &str = "/MenuBar";
const MENU: &str = "com.canonical.dbusmenu";

type Properties = HashMap<String, OwnedVariant>;
/// An entry's number, its properties, and the entries below it.
type Node = (i32, Properties, Vec<OwnedVariant>);
/// Pictures: width, height, and four bytes for each point, for how solid it is, red, green and blue.
type Pixmaps = Vec<(i32, i32, Vec<u8>)>;

/// The sizes that the icon is drawn in. Plasma's tray asks for 22 at 100%, and takes the next one that is large enough.
const SIZES: [i32; 7] = [16, 22, 24, 32, 44, 48, 64];

fn text(value: &str) -> OwnedVariant {
    OwnedVariant::try_from(Variant::from(value)).expect("a text holds no file descriptor")
}

/// What the desktop is told about an entry.
fn properties(shown: &Shown, entry: i32) -> Properties {
    let mut properties = Properties::new();
    if let Some(label) = shown.label(entry) {
        properties.insert("label".to_owned(), text(&label));
    }
    match entry {
        0 => drop(properties.insert("children-display".to_owned(), text("submenu"))),
        LINE | SECOND_LINE => drop(properties.insert("type".to_owned(), text("separator"))),
        _ => {}
    }
    if let Some((index, _)) = shown.panel(entry) {
        properties.insert("toggle-type".to_owned(), text("radio"));
        properties.insert("toggle-state".to_owned(), OwnedVariant::from(i32::from(index == shown.active)));
    }
    properties
}

/// What the tray and the panel both know.
#[derive(Default)]
struct Shared {
    shown: Mutex<Shown>,
    /// Counts the changes of the menu.
    revision: AtomicU32,
}

impl Shared {
    fn shown(&self) -> MutexGuard<'_, Shown> {
        // Nothing that holds this can leave it half changed.
        self.shown.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

type Tell = Arc<dyn Fn(Wish) + Send + Sync>;

struct Item {
    pictures: Pixmaps,
    tell: Tell,
    /// Gets what lets a window come to the front, which the desktop hands over with a click.
    token: Arc<dyn Fn(String) + Send + Sync>,
}

#[zbus::interface(name = "org.kde.StatusNotifierItem", crate = "ashpd::zbus", introspection_docs = false)]
impl Item {
    #[zbus(property)]
    fn category(&self) -> &str {
        "ApplicationStatus"
    }

    #[zbus(property)]
    fn id(&self) -> &str {
        crate::APP_ID
    }

    #[zbus(property)]
    fn title(&self) -> &str {
        "PointSlate"
    }

    #[zbus(property)]
    fn status(&self) -> &str {
        "Active"
    }

    #[zbus(property)]
    fn window_id(&self) -> i32 {
        0
    }

    #[zbus(property)]
    fn icon_name(&self) -> &str {
        ""
    }

    #[zbus(property)]
    fn icon_pixmap(&self) -> Pixmaps {
        self.pictures.clone()
    }

    #[zbus(property)]
    fn tool_tip(&self) -> (String, Pixmaps, String, String) {
        (String::new(), Vec::new(), "PointSlate".to_owned(), "Click to show or hide the slate".to_owned())
    }

    #[zbus(property)]
    fn item_is_menu(&self) -> bool {
        false
    }

    #[zbus(property)]
    fn menu(&self) -> ObjectPath<'_> {
        ObjectPath::from_static_str_unchecked(MENU_PATH)
    }

    fn activate(&self, _x: i32, _y: i32) {
        (self.tell)(Wish::Toggle);
    }

    fn secondary_activate(&self, _x: i32, _y: i32) {}

    /// Plasma shows the menu itself.
    fn context_menu(&self, _x: i32, _y: i32) {}

    fn scroll(&self, _delta: i32, _orientation: &str) {}

    fn provide_xdg_activation_token(&self, token: String) {
        (self.token)(token);
    }
}

struct Menu {
    tell: Tell,
    shared: Arc<Shared>,
}

impl Menu {
    fn node(&self, entry: i32, deeper: bool) -> Node {
        let shown = self.shared.shown();
        let children = if entry == 0 && deeper {
            let child = |entry| {
                let node: Node = (entry, properties(&shown, entry), Vec::new());
                OwnedVariant::try_from(Variant::from(node)).expect("an entry holds no file descriptor")
            };
            shown.entries().into_iter().map(child).collect()
        } else {
            Vec::new()
        };
        (entry, properties(&shown, entry), children)
    }

    fn chosen(&self, entry: i32, event: &str) {
        if event != "clicked" {
            return;
        }
        let wish = self.shared.shown().wish(entry);
        if let Some(wish) = wish {
            (self.tell)(wish);
        }
    }
}

#[zbus::interface(name = "com.canonical.dbusmenu", crate = "ashpd::zbus", introspection_docs = false)]
impl Menu {
    #[zbus(property)]
    fn version(&self) -> u32 {
        3
    }

    #[zbus(property)]
    fn text_direction(&self) -> &str {
        "ltr"
    }

    #[zbus(property)]
    fn status(&self) -> &str {
        "normal"
    }

    #[zbus(property)]
    fn icon_theme_path(&self) -> Vec<String> {
        Vec::new()
    }

    #[zbus(out_args("revision", "layout"))]
    fn get_layout(&self, parent_id: i32, recursion_depth: i32, _property_names: Vec<String>) -> (u32, Node) {
        (self.shared.revision.load(Ordering::Relaxed), self.node(parent_id, recursion_depth != 0))
    }

    fn get_group_properties(&self, ids: Vec<i32>, _property_names: Vec<String>) -> Vec<(i32, Properties)> {
        let shown = self.shared.shown();
        // No numbers means all of them.
        let ids = if ids.is_empty() { shown.entries() } else { ids };
        ids.into_iter().map(|id| (id, properties(&shown, id))).collect()
    }

    fn get_property(&self, id: i32, name: String) -> zbus::fdo::Result<OwnedVariant> {
        let mut all = properties(&self.shared.shown(), id);
        all.remove(&name).ok_or_else(|| zbus::fdo::Error::InvalidArgs("there is no such property".into()))
    }

    fn event(&self, id: i32, event_id: &str, _data: Variant<'_>, _timestamp: u32) {
        self.chosen(id, event_id);
    }

    fn event_group(&self, events: Vec<(i32, String, OwnedVariant, u32)>) -> Vec<i32> {
        for (id, event, _, _) in events {
            self.chosen(id, &event);
        }
        Vec::new()
    }

    fn about_to_show(&self, _id: i32) -> bool {
        false
    }

    #[zbus(out_args("updates_needed", "id_errors"))]
    fn about_to_show_group(&self, _ids: Vec<i32>) -> (Vec<i32>, Vec<i32>) {
        (Vec::new(), Vec::new())
    }
}

pub struct Tray {
    bus: zbus::Connection,
    shared: Arc<Shared>,
}

impl Tray {
    /// Keeps the icon in the tray for as long as PointSlate runs, and hands over what it is changed with. `tell` and
    /// `token` run on GTK's main loop.
    pub async fn join(shown: Shown, tell: fn(Wish), token: fn(String), have: impl FnOnce(Self)) {
        let tray = match Self::new(shown, tell, token).await {
            Ok(tray) => tray,
            Err(error) => {
                println!("tray: no session bus: {error}");
                return;
            }
        };
        let bus = tray.bus.clone();
        have(tray);
        let ended = Self::stay(bus, |there| println!("tray: {}", if there { "the icon is there" } else { "there is none" })).await;
        println!("tray: the session bus is gone: {ended:?}");
    }

    /// Puts the two objects on the session bus.
    async fn new(shown: Shown, tell: fn(Wish), token: fn(String)) -> zbus::Result<Self> {
        let shared = Arc::new(Shared { shown: Mutex::new(shown), revision: AtomicU32::new(1) });
        // The desktop's calls arrive on a thread of zbus's own.
        let tell: Tell = Arc::new(move |wish| glib::MainContext::default().invoke(move || tell(wish)));
        let pictures = SIZES.into_iter().filter_map(|size| Some((size, size, picture(size).ok()?))).collect();
        let item =
            Item { pictures, tell: tell.clone(), token: Arc::new(move |text| glib::MainContext::default().invoke(move || token(text))) };
        let menu = Menu { tell, shared: shared.clone() };
        let bus = zbus::connection::Builder::session()
            .method_timeout(std::time::Duration::from_secs(5))
            .serve_at(ITEM_PATH, item)
            .serve_at(MENU_PATH, menu)
            .build()
            .await?;
        Ok(Self { bus, shared })
    }

    /// Asks the desktop's tray to show the icon, now and whenever there is a new tray, as after Plasma's own panel
    /// was started again. `tell` hears whether there is a tray. This only ends with the connection.
    async fn stay(bus: zbus::Connection, tell: impl Fn(bool)) -> zbus::Result<()> {
        let rule = zbus::MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .sender("org.freedesktop.DBus")
            .interface("org.freedesktop.DBus")
            .member("NameOwnerChanged")
            .add_arg(WATCHER)
            .build()?;
        let mut changes = zbus::MessageStream::for_match_rule(rule, &bus, None).await?;
        let own = bus.unique_name().map(|name| name.to_string()).unwrap_or_default();
        let register = async || {
            let (path, method, item) = ("/StatusNotifierWatcher", "RegisterStatusNotifierItem", (own.as_str(),));
            match bus.call_method(Some(WATCHER), path, Some(WATCHER), method, &item).await {
                Ok(_) => tell(true),
                Err(error) => {
                    println!("tray: no answer: {error}");
                    tell(false);
                }
            }
        };
        register().await;
        while let Some(change) = changes.next().await {
            let Ok(change) = change else { continue };
            let body = change.body();
            let Ok((_, _, owner)) = body.deserialize::<(&str, &str, &str)>() else { continue };
            if owner.is_empty() { tell(false) } else { register().await }
        }
        Ok(())
    }

    /// Keeps the menu up to date.
    pub fn show(&self, shown: Shown) {
        if *self.shared.shown() == shown {
            return;
        }
        *self.shared.shown() = shown;
        let revision = self.shared.revision.fetch_add(1, Ordering::Relaxed) + 1;
        let bus = self.bus.clone();
        glib::spawn_future_local(async move {
            // A tray that misses this shows the old menu until the next change. A click does the same either way.
            let _ = bus.emit_signal(None::<&str>, MENU_PATH, MENU, "LayoutUpdated", &(revision, 0i32)).await;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::{EDIT, PANELS, TOGGLE};

    fn shown(hidden: bool) -> Shown {
        Shown { hidden, panels: vec!["Browser".to_owned(), "my_own".to_owned()], active: 1 }
    }

    #[test]
    fn the_menu_says_what_a_click_would_do() {
        let label =
            |entry, hidden| String::try_from(properties(&shown(hidden), entry).remove("label").expect("it has a label")).expect("a text");
        assert_eq!(label(TOGGLE, false), "_Hide slate");
        assert_eq!(label(TOGGLE, true), "_Show slate");
        assert_eq!(label(PANELS + 1, false), "my__own", "not a letter to press");
        let wishes: Vec<_> = shown(false).entries().into_iter().map(|entry| shown(false).wish(entry)).collect();
        let panel = |name: &str| Some(Wish::Use(name.to_owned()));
        let last = [Some(Wish::Edit), Some(Wish::About), Some(Wish::Quit)];
        assert_eq!(wishes[..5], [Some(Wish::Toggle), None, panel("Browser"), panel("my_own"), None]);
        assert_eq!(wishes[5..], last);
        assert_eq!(
            [0, PANELS + 2, -1, i32::MIN].map(|entry| shown(false).wish(entry)),
            [None, None, None, None],
            "the menu itself, and nothing"
        );
    }

    #[test]
    fn the_panel_in_use_is_marked() {
        let mark = |entry| properties(&shown(false), entry).remove("toggle-state").and_then(|state| i32::try_from(state).ok());
        assert_eq!([PANELS, PANELS + 1, EDIT].map(mark), [Some(0), Some(1), None]);
    }

    #[test]
    fn the_icon_has_its_colors_in_every_size() {
        for size in SIZES {
            let bytes = picture(size).expect("it can be drawn");
            assert_eq!(bytes.len(), (size * size * 4) as usize);
            let point = |x: i32, y: i32| {
                let at = ((y * size / 128 * size + x * size / 128) * 4) as usize;
                [bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]
            };
            assert_eq!(point(0, 0), [0, 0, 0, 0], "nothing in the corner");
            assert_eq!(point(64, 42), [0xff, 0x9c, 0xea, 0xcd], "mint, at {size}");
            assert_eq!(point(42, 90), [0xff, 0xb3, 0xd9, 0xfe], "sky, at {size}");
            assert_eq!(point(90, 90), [0xff, 0xcd, 0xc3, 0xff], "lilac, at {size}");
        }
    }

    #[test]
    fn the_whole_menu_has_every_entry() {
        let menu = Menu { tell: Arc::new(|_| {}), shared: Arc::new(Shared { shown: Mutex::new(shown(false)), ..Shared::default() }) };
        assert_eq!(menu.get_layout(0, -1, Vec::new()).1.2.len(), 8);
        assert_eq!(menu.get_layout(0, 0, Vec::new()).1.2.len(), 0, "only the menu itself was asked for");
        assert_eq!(menu.get_group_properties(Vec::new(), Vec::new()).len(), 8);
    }
}
