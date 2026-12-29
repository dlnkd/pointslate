//! What only Windows needs of the panel: it asks for no permission to press keys, and it tells some things that Linux
//! desktops tell in other ways.

use pointslate_windows::host::{self, Signal};
use pointslate_windows::system;

use super::*;

/// Windows told something that isn't about the icon in the tray.
pub fn hear(signal: Signal) {
    let Some(ui) = UI.with_borrow(Clone::clone) else { return };
    match signal {
        Signal::Again => show(&ui.app),
        Signal::Locked(locked) => ui.follow_lock(locked),
        Signal::Woke => ui.notice_sleep(),
        Signal::Look => {
            follow_look();
            ui.look_at_screens();
        }
        Signal::Screens => ui.look_at_screens(),
        Signal::Front => {
            // The taskbar comes before the panel when it is clicked, and stays there.
            if ui.above.get() {
                floating::raise(&ui.window, true);
            }
            // The other window may have another keyboard layout.
            ui.draw();
        }
        Signal::Clicked | Signal::Chosen(_) => {}
    }
}

/// Makes PointSlate's ordinary windows dark if the user wants apps to be.
pub fn follow_look() {
    if let Some(settings) = gtk::Settings::default() {
        settings.set_gtk_application_prefer_dark_theme(system::dark());
    }
}

/// Takes the icon out of the tray. Windows would only do that once the pointer is on it.
pub fn leave() {
    if let Some(ui) = UI.with_borrow(Clone::clone) {
        ui.tray.take();
    }
}

impl Ui {
    fn look_at_screens(self: &Rc<Self>) {
        if floating::refresh() {
            println!("screens: {:?}", floating::screens());
            self.screens_changed();
        }
    }

    pub(super) fn setup_window(&self) -> Option<gtk::ApplicationWindow> {
        None
    }

    /// The panel can press keys from the start.
    pub(super) fn resume_access(self: &Rc<Self>) {
        self.send(Event::Enable);
    }

    #[expect(clippy::unused_async, reason = "Linux has to ask the desktop")]
    pub(super) async fn check_support(self: Rc<Self>) -> bool {
        if !self.panel.borrow().is_supported() {
            self.send(Event::Support(true));
        }
        true
    }

    pub(super) async fn request_access(self: Rc<Self>, session: Session) {
        self.send(Event::Granted(session));
        let keyboard = Rc::new(Keyboard::default());
        self.keyboard.replace(Some((session, keyboard.clone())));
        self.draw();
        let ui = Rc::downgrade(&self);
        drop(self);
        let notify = |notice| {
            if let Some(ui) = ui.upgrade() {
                ui.hear(session, notice);
            }
        };
        keyboard.watch(notify).await;
    }

    /// A shortcut that only went half through ended the access. This press gets it back, and the next one is sent.
    pub(super) fn open_setup(self: &Rc<Self>, _: Option<String>) {
        self.send(Event::Enable);
    }

    pub(super) fn hear(self: &Rc<Self>, _: Session, notice: Notice) {
        let Notice::Done(job) = notice;
        self.send(Event::Done(job));
        if let Some((_, chord)) = self.sending.take().filter(|&(sent, _)| sent == job) {
            self.done(&format!("Sent {chord}."));
        }
    }

    pub(super) fn keyboard_of(&self, session: Session) -> Option<Rc<Keyboard>> {
        self.keyboard.borrow().as_ref().filter(|(owner, _)| *owner == session).map(|(_, keyboard)| keyboard.clone())
    }

    pub(super) fn end_access(self: &Rc<Self>, session: Session) {
        if let Some(keyboard) = self.keyboard_of(session) {
            self.keyboard.take();
            keyboard.hang_up();
        }
        self.send(Event::Lost(session));
    }

    /// The tray took the keyboard with the click on it. The next shortcut is for the window that had it before.
    pub(super) fn give_keyboard_back(&self) {
        host::give_back();
    }
}
