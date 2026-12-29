//! Where other programs' windows are, for a panel that is dragged next to one. Wayland tells no program that, and KWin
//! tells it to its own scripts: so this gives KWin a small one, which answers once and is taken out again.
//!
//! It is asked when a drag begins, and never otherwise. It answers with places and sizes, and with no window's name. A
//! Flatpak may only talk to KWin if the user allowed that. Without it, the panel can be dragged as ever, and stops nowhere.

use std::fs;

use ashpd::zbus;
use gtk::glib;
use pointslate_core::snap::Area;

use crate::players::Bus;

const KWIN: &str = "org.kde.KWin";
const SCRIPTING: &str = "org.kde.kwin.Scripting";
const PATH: &str = "/Neighbors";
/// What KWin knows the script by.
const NAME: &str = "pointslate-neighbors";

/// What runs in KWin. The uppermost window comes last there, and first in the answer. Windows that aren't in the taskbar
/// are left out, except for dialogs: the panel is one, and some of the others can't be seen.
const SCRIPT: &str = r#"const areas = [];
for (const window of workspace.stackingOrder) {
    if (!window.managed || window.minimized || window.hidden || window.deleted) continue;
    if (!window.dialog && (window.skipTaskbar || !(window.normalWindow || window.utility))) continue;
    const desktop = workspace.currentDesktopForScreen ? workspace.currentDesktopForScreen(window.output) : workspace.currentDesktop;
    if (window.desktops.length && !window.desktops.some(other => other.id === desktop.id)) continue;
    if (window.activities.length && !window.activities.includes(workspace.currentActivity)) continue;
    const { x, y, width, height } = window.frameGeometry;
    const left = Math.round(x), top = Math.round(y);
    areas.unshift([left, top, Math.round(x + width) - left, Math.round(y + height) - top].join());
}
callDBus("@BUS@", "@PATH@", "com.dlnkd.PointSlate.Neighbors", "Tell", areas.join(" "));
"#;

/// Takes KWin's answers. `tell` runs on GTK's main loop.
struct Listener {
    tell: fn(Vec<Area>),
}

#[zbus::interface(name = "com.dlnkd.PointSlate.Neighbors", crate = "ashpd::zbus", introspection_docs = false)]
impl Listener {
    async fn tell(&self, areas: &str, #[zbus(header)] header: zbus::message::Header<'_>, #[zbus(connection)] bus: &Bus) {
        // Any program of the user's can call this. Only KWin knows.
        let kwin = async { zbus::fdo::DBusProxy::new(bus).await?.get_name_owner(KWIN.try_into()?).await };
        let kwin = kwin.await.ok();
        if kwin.is_some() && kwin.as_ref().map(|name| name.as_str()) == header.sender().map(|name| name.as_str()) {
            let (tell, areas) = (self.tell, Area::list(areas));
            glib::MainContext::default().invoke(move || tell(areas));
        }
    }
}

/// Gets ready for the answers.
pub async fn listen(bus: &Bus, tell: fn(Vec<Area>)) -> zbus::Result<()> {
    bus.object_server().at(PATH, Listener { tell }).await.map(drop)
}

/// Asks KWin, which takes a few milliseconds. The answer goes to the one who listens.
pub async fn ask(bus: &Bus) -> zbus::Result<()> {
    let own = bus.unique_name().map(|name| name.to_string()).unwrap_or_default();
    // A Flatpak's own folder has the same path outside, where KWin reads the file.
    let folder = glib::user_cache_dir().join("pointslate");
    let file = folder.join("neighbors.js");
    fs::create_dir_all(&folder).and_then(|()| fs::write(&file, SCRIPT.replace("@BUS@", &own).replace("@PATH@", PATH)))?;
    let file = file.to_string_lossy();
    let mut number = load(bus, &file).await?;
    if number < 0 {
        // One is still there, from a PointSlate that ended in the middle of this.
        unload(bus).await?;
        number = load(bus, &file).await?;
    }
    let path = format!("/Scripting/Script{number}");
    // KWin answers this once the script has run.
    let ran = bus.call_method(Some(KWIN), path.as_str(), Some("org.kde.kwin.Script"), "run", &()).await;
    unload(bus).await?;
    ran.map(drop)
}

async fn load(bus: &Bus, file: &str) -> zbus::Result<i32> {
    bus.call_method(Some(KWIN), "/Scripting", Some(SCRIPTING), "loadScript", &(file, NAME)).await?.body().deserialize()
}

async fn unload(bus: &Bus) -> zbus::Result<()> {
    bus.call_method(Some(KWIN), "/Scripting", Some(SCRIPTING), "unloadScript", &(NAME,)).await.map(drop)
}
