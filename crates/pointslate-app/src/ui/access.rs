//! Keyboard access: finding out whether the desktop can give it, asking for it in the setup window, and what
//! follows when it comes or goes.

use ashpd::WindowIdentifier;

use super::*;
use crate::keyboard::{Refusal, Remember};
use crate::store::Permission;

/// What the setup window says before the desktop asks.
const RATIONALE: &str = "To press shortcuts for you, PointSlate needs your desktop's permission to use the keyboard. Your desktop will ask you next, unless it remembers your answer.\n\n\
                         It only asks for the keyboard, even if your desktop's question sounds like more. It doesn't ask to see your screen or what you type. \
                         The permission ends when you quit, unless you choose below that you don't want to be asked again.\n\n\
                         A shortcut goes to the window that has the keyboard, usually the one you clicked last.";
const STILL: &str = "You can still edit and preview this slate.";

/// The setup window, while it is open.
pub(super) type State = RefCell<Option<Setup>>;

/// The window that explains keyboard access before the desktop asks for it.
pub(super) struct Setup {
    window: gtk::ApplicationWindow,
    text: gtk::Label,
    /// Whether the desktop's permission is for the next start too.
    remember: gtk::CheckButton,
    later: gtk::Button,
    enable: gtk::Button,
    /// Why the last request failed.
    problem: RefCell<Option<String>>,
    /// Whether the button that asks was pressed. It is switched off while the desktop is asked, and the keyboard,
    /// which was on it, is on nothing then.
    asked: Cell<bool>,
}

impl Ui {
    /// The setup window, if it is open.
    pub(super) fn setup_window(&self) -> Option<gtk::ApplicationWindow> {
        self.setup.borrow().as_ref().map(|setup| setup.window.clone())
    }

    /// After a start: uses the permission that the user let PointSlate remember, if there is one. The desktop doesn't ask
    /// then, and no window opens.
    pub(super) fn resume_access(self: &Rc<Self>) {
        if self.setup.borrow().is_none() && store::permission().is_some() {
            println!("access: remembered");
            self.send(Event::Enable);
        }
    }

    /// Asks for keyboard access, and uses it until it ends.
    pub(super) async fn request_access(self: Rc<Self>, session: Session) {
        println!("access requested");
        // The setup window's box says whether to remember it. Without that window this is for a permission that is
        // remembered already. The user can close the window while the desktop is asked, so this is read first.
        let wanted = self.setup.borrow().as_ref().map(|setup| setup.remember.is_active());
        let known = store::permission().filter(|_| wanted != Some(false));
        let window = self.setup_window();
        let parent = match window {
            Some(window) => WindowIdentifier::from_native(&window).await,
            None => None,
        };
        let silent = known.as_ref().is_some_and(|known| known.silent);
        if wanted == Some(false) {
            self.forget_permission();
        }
        let keep = |token: Option<&str>| match token {
            Some(token) => {
                println!("access: the desktop will remember it");
                if let Err(error) = store::keep_permission(&Permission { token: token.to_owned(), silent }) {
                    println!("access: that can't be saved: {error}");
                    self.forget_permission();
                }
            }
            None => {
                println!("access: the desktop won't remember it");
                self.forget_permission();
            }
        };
        let token = known.as_ref().map(|known| known.token.as_str());
        let remember = wanted.unwrap_or(known.is_some()).then_some(Remember { token, keep: &keep });
        let (keyboard, closed) = match Keyboard::open(parent, remember).await {
            Ok(opened) => opened,
            Err(refusal) => {
                println!("access refused: {refusal:?}");
                self.send(Event::Refused(session));
                // The desktop asked all the same, and the user said no.
                if refusal == Refusal::Denied && known.is_some() {
                    self.forget_permission();
                }
                // Nobody pressed anything, so nothing opens. The next press on the slate leads to the setup window.
                if wanted.is_none() {
                    return;
                }
                if refusal == Refusal::Unsupported {
                    // The desktop lost it between the check and the question. The window says so by itself then.
                    self.unsupported.replace(Some(refusal.to_string()));
                    self.send(Event::Support(false));
                    self.open_setup(None);
                } else {
                    self.open_setup(Some(format!("{refusal}\n\n{STILL}")));
                }
                return;
            }
        };
        if let Some((group, names, held)) = self.layout_in_use().await {
            keyboard.hint(group, &names, held);
            // The setup window has the keyboard now.
            keyboard.test_reports().await;
            if let Some(kept) = store::permission().filter(|kept| kept.silent != keyboard.is_silent())
                && let Err(error) = store::keep_permission(&Permission { silent: keyboard.is_silent(), ..kept })
            {
                println!("access: that can't be saved: {error}");
            }
        } else if silent {
            keyboard.known_silent();
        }
        self.send(Event::Granted(session));
        if !self.panel.borrow().has_access(session) {
            // Nobody is waiting for it any more.
            keyboard.close().await;
            return;
        }
        println!("access granted");
        let keyboard = Rc::new(keyboard);
        self.keyboard.replace(Some((session, keyboard.clone())));
        if let Some(setup) = self.setup.take() {
            setup.window.destroy();
        }
        self.draw();
        let ui = Rc::downgrade(&self);
        drop(self);
        let notify = |notice| {
            if let Some(ui) = ui.upgrade() {
                ui.hear(session, notice);
            }
        };
        keyboard.watch(closed, notify).await;
    }

    /// The part of the editing window that lets the user take back that PointSlate remembers the permission. `next` gets
    /// the keyboard after that.
    pub(super) fn permission_row(self: &Rc<Self>, next: &gtk::Button) -> gtk::Box {
        // Only there while there is something to forget.
        let permission = gtk::Label::builder()
            .label("PointSlate doesn't ask for the keyboard when it starts.")
            .wrap(true)
            .max_width_chars(24)
            .xalign(0.0)
            .hexpand(true)
            .build();
        let forget = gtk::Button::with_mnemonic("For_get permission");
        forget.set_tooltip_text(Some("The next start of PointSlate asks for the permission again"));
        forget.set_valign(gtk::Align::Center);
        let permission_row = gtk::Box::builder().spacing(12).visible(store::permission().is_some()).build();
        permission_row.append(&permission);
        permission_row.append(&forget);
        let (ui, next) = (Rc::downgrade(self), next.downgrade());
        forget.connect_clicked(move |forget| {
            let Some(ui) = ui.upgrade() else { return };
            ui.forget_permission();
            if store::permission().is_some() {
                permission.set_label("The permission couldn't be forgotten.");
                aloud::say(&permission, "The permission couldn't be forgotten.");
                return;
            }
            permission.set_label("PointSlate asks for the keyboard at its next start.");
            aloud::say(&permission, "PointSlate asks for the keyboard at its next start.");
            // The keyboard was on the button that goes.
            if let Some(next) = next.upgrade() {
                next.grab_focus();
            }
            forget.set_visible(false);
        });
        permission_row
    }

    /// The next start asks again.
    pub(super) fn forget_permission(&self) {
        if let Err(error) = store::forget_permission() {
            println!("access: the permission can't be forgotten: {error}");
        }
    }

    /// Passes on what the desktop said about the keyboard.
    pub(super) fn hear(self: &Rc<Self>, session: Session, notice: Notice) {
        if !matches!(notice, Notice::Done(_)) {
            println!("keyboard: {notice:?}");
        }
        match notice {
            Notice::Stalled => self.send(Event::Stalled(session)),
            Notice::LayoutChanged => {
                self.hush();
                self.send(Event::LayoutChanged(session));
            }
            Notice::Done(job) => {
                self.send(Event::Done(job));
                if let Some((_, chord)) = self.sending.take().filter(|&(sent, _)| sent == job) {
                    self.done(&format!("Sent {chord}."));
                }
            }
            // Unless it was ended from here, and that already said why.
            Notice::Lost if self.keyboard_of(session).is_some() => {
                self.end_access(session);
                match self.sending.take() {
                    Some((_, chord)) => self.finish(maybe_sent(chord)),
                    None => self.answer("Keyboard access has ended. The next press on the slate asks for it again."),
                }
            }
            Notice::Lost => {}
        }
    }

    /// The keyboard layout in use, the names of all of them, and whether a modifier is held. Wayland only tells the window that has the keyboard, so
    /// this works while the setup window has it: it gets it back when the desktop's dialog closes.
    pub(super) async fn layout_in_use(&self) -> Option<(u32, Vec<String>, bool)> {
        let window = self.setup.borrow().as_ref()?.window.clone();
        for _ in 0..25 {
            if window.is_active() {
                let keyboard = gtk::prelude::WidgetExt::display(&window).default_seat()?.keyboard()?;
                let names = keyboard.layout_names().iter().map(ToString::to_string).collect();
                let held = !(keyboard.modifier_state() - gdk::ModifierType::LOCK_MASK).is_empty();
                return Some((keyboard.active_layout_index().try_into().ok()?, names, held));
            }
            glib::timeout_future(std::time::Duration::from_millis(20)).await;
        }
        None
    }

    /// The keyboard, if it still belongs to this session.
    pub(super) fn keyboard_of(&self, session: Session) -> Option<Rc<Keyboard>> {
        self.keyboard.borrow().as_ref().filter(|(owner, _)| *owner == session).map(|(_, keyboard)| keyboard.clone())
    }

    pub(super) fn end_access(self: &Rc<Self>, session: Session) {
        if let Some(keyboard) = self.keyboard_of(session) {
            self.keyboard.take();
            keyboard.hang_up();
            glib::spawn_future_local(async move { keyboard.close().await });
        }
        self.send(Event::Lost(session));
    }

    /// Finds out whether this desktop can give keyboard access, without asking the user anything, and returns that.
    pub(super) async fn check_support(self: Rc<Self>) -> bool {
        if !self.floating {
            return false;
        }
        let problem = Keyboard::support().await.err().map(|refusal| refusal.to_string());
        let supported = problem.is_none();
        println!("support: {}", if supported { "yes" } else { "no" });
        self.unsupported.replace(problem);
        if self.panel.borrow().is_supported() != supported {
            self.send(Event::Support(supported));
        }
        self.refresh_setup();
        supported
    }

    /// The user pressed the setup window's button. Asks for keyboard access, if this desktop can give it now and the
    /// window said so. If it can't, the window says why. If it can only now, the window explains first, and asks on
    /// the next press.
    pub(super) fn enable(self: &Rc<Self>) {
        let ui = self.clone();
        let window = self.setup_window();
        let explained = self.panel.borrow().is_supported();
        glib::spawn_future_local(async move {
            let supported = ui.clone().check_support().await;
            // The check can take a while. If the user closed the window meanwhile, they no longer want to be asked.
            let waiting = ui.setup_window() == window;
            if supported && explained && waiting {
                if let Some(setup) = &*ui.setup.borrow() {
                    setup.problem.take();
                }
                ui.send(Event::Enable);
                ui.refresh_setup();
            } else {
                // Nothing is asked now, and the button can be pressed again.
                ui.back_to_enable();
            }
        });
    }

    /// Puts the keyboard back on the button that asks, if it was there when that button was switched off and has been
    /// on nothing since. A screen reader then says what the window says now: why the desktop didn't give access, for
    /// one.
    fn back_to_enable(&self) {
        let setup = self.setup.borrow();
        let Some(setup) = setup.as_ref() else { return };
        if setup.asked.get() && setup.enable.is_sensitive() && gtk::prelude::GtkWindowExt::focus(&setup.window).is_none() {
            setup.enable.grab_focus();
        }
    }

    /// Opens the setup window, or raises it. `problem` says why the last request failed.
    pub(super) fn open_setup(self: &Rc<Self>, problem: Option<String>) {
        if self.setup.borrow().is_none() {
            let text = gtk::Label::builder().wrap(true).xalign(0.0).max_width_chars(48).build();
            let later = gtk::Button::new();
            let enable = gtk::Button::new();
            // Off unless the user wants it: from then on PointSlate can press keys without a question. The desktop has a box
            // of its own for it too, but some versions of Plasma remember whatever that one says.
            let remember = gtk::CheckButton::with_mnemonic("_Don't ask again at the next start");
            // GTK would give a screen reader the underscore too.
            remember.update_property(&[gtk::accessible::Property::Label("Don't ask again at the next start")]);
            remember.set_active(store::permission().is_some());
            remember.set_visible(self.floating);
            let window = dialog(&self.app, "Set up shortcuts", &[text.upcast_ref(), remember.upcast_ref()], &[&later, &enable]);
            gtk::prelude::GtkWindowExt::set_focus(&window, Some(&later));
            // What this window says is what the user agrees to, and a screen reader doesn't read a window's text out by
            // itself. So it goes with both buttons: the one that the keyboard starts on, and the one that agrees.
            for button in [&later, &enable] {
                button.update_relation(&[gtk::accessible::Relation::DescribedBy(&[text.upcast_ref()])]);
            }
            closes(&later, &window);
            let ui = Rc::downgrade(self);
            enable.connect_clicked(move |button| {
                if let Some(ui) = ui.upgrade() {
                    // Off while the desktop is asked, and the keyboard is on nothing then: it had been here.
                    button.set_sensitive(false);
                    if let Some(setup) = &*ui.setup.borrow() {
                        setup.asked.set(true);
                    }
                    ui.enable();
                }
            });
            let ui = Rc::downgrade(self);
            window.connect_close_request(move |_| {
                if let Some(ui) = ui.upgrade() {
                    ui.setup.take();
                    ui.draw();
                }
                glib::Propagation::Proceed
            });
            self.setup.replace(Some(Setup { window, text, remember, later, enable, problem: RefCell::default(), asked: Cell::default() }));
            self.draw();
        }
        // The user opened it. What the desktop can do may have changed since the last look.
        if problem.is_none() {
            let ui = self.clone();
            glib::spawn_future_local(async move {
                ui.check_support().await;
            });
        }
        let window = {
            let setup = self.setup.borrow();
            let setup = setup.as_ref().expect("it was just opened");
            setup.problem.replace(problem);
            setup.window.clone()
        };
        self.refresh_setup();
        self.back_to_enable();
        to_front(&window);
    }

    /// Says in the setup window, if it is open, what stands between the user and the shortcuts.
    pub(super) fn refresh_setup(&self) {
        let setup = self.setup.borrow();
        let Some(setup) = setup.as_ref() else { return };
        let asking = self.panel.borrow().is_asking();
        let (text, again) = match (&*self.unsupported.borrow(), &*setup.problem.borrow()) {
            (Some(reason), _) => (format!("{reason}\n\n{STILL}"), true),
            (None, Some(problem)) => (problem.clone(), true),
            (None, None) => (RATIONALE.to_owned(), false),
        };
        // A screen reader says the text with the button that the keyboard comes to. While the keyboard is on one,
        // what changes has to be said. Not while the desktop is asked: its own question is what is read then.
        let on_button = gtk::prelude::GtkWindowExt::focus(&setup.window).is_some();
        if setup.window.is_active() && on_button && !asking && setup.text.text() != text {
            aloud::say(&setup.text, &text);
        }
        setup.text.set_label(&text);
        setup.enable.set_label(if again { "Try again" } else { "Enable shortcuts" });
        setup.enable.set_sensitive(!asking);
        setup.remember.set_sensitive(!asking);
        // Where the panel can't float, no desktop setting changes that while PointSlate runs.
        setup.enable.set_visible(self.floating);
        setup.later.set_label(if self.floating { "Not now" } else { "Close" });
    }
}
