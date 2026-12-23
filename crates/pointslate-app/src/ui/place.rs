//! Where the panel is: it follows the screens, and the window that says where it goes.

use super::*;

impl Ui {
    /// A screen came, went, turned or changed its size. Arming and a tap in progress end at once: other tiles may be
    /// under the pointer now, and the desktop may have moved the windows. Where the panel goes is decided afterwards.
    pub(super) fn screens_changed(self: &Rc<Self>) {
        let was_ready = self.panel.borrow().mode() == Mode::Ready;
        self.update_pointer(Pointer::resized);
        self.send(Event::Replaced);
        self.say_screen_changed(was_ready);
        self.place_soon();
    }

    pub(super) fn follow_screens(self: &Rc<Self>, monitors: &gio::ListModel, position: u32, added: u32) {
        for monitor in (position..position + added).filter_map(|n| monitors.item(n).and_downcast::<gdk::Monitor>()) {
            let changed = |weak: std::rc::Weak<Self>| {
                move |_: &gdk::Monitor| {
                    if let Some(ui) = weak.upgrade() {
                        ui.screens_changed();
                    }
                }
            };
            monitor.connect_geometry_notify(changed(Rc::downgrade(self)));
            monitor.connect_connector_notify(changed(Rc::downgrade(self)));
        }
    }

    /// The screens that there are now.
    pub(super) fn screens(&self) -> Vec<gdk::Monitor> {
        let monitors = gtk::prelude::WidgetExt::display(&self.window).monitors();
        monitors.iter::<gdk::Monitor>().flatten().filter(|monitor| monitor.is_valid() && monitor.connector().is_some()).collect()
    }

    /// Several things change at once when a screen does. This waits for all of them.
    pub(super) fn place_soon(self: &Rc<Self>) {
        if !self.placing.replace(true) {
            let ui = Rc::downgrade(self);
            glib::idle_add_local_once(move || {
                if let Some(ui) = ui.upgrade() {
                    ui.placing.set(false);
                    ui.place();
                }
            });
        }
    }

    /// Puts the panel where it belongs on the screens that there are now, as large as it can be there. If that changes
    /// anything, a tap in progress and arming end, because other tiles may be under the pointer now.
    pub(super) fn place(self: &Rc<Self>) {
        if !self.floating {
            // The desktop decides where an ordinary window is.
            return;
        }
        let placement = self.placement.borrow().clone();
        let screens = self.screens();
        let chosen = placement.screen.and_then(|name| screens.into_iter().find(|screen| screen.connector().is_some_and(|c| c == name)));
        let was_ready = self.panel.borrow().mode() == Mode::Ready;
        if self.window.monitor() != chosen {
            // This takes the panel off the screen for a moment.
            self.window.set_monitor(chosen.as_ref());
        }
        let mut moved = false;
        let (top, left) = (placement.corner.is_top(), placement.corner.is_left());
        for (edge, wanted) in [(Edge::Top, top), (Edge::Bottom, !top), (Edge::Left, left), (Edge::Right, !left)] {
            if self.window.is_anchor(edge) != wanted {
                self.window.set_anchor(edge, wanted);
                moved = true;
            }
        }
        let screen = chosen.or_else(|| {
            let surface = self.window.surface()?;
            gtk::prelude::WidgetExt::display(&self.window).monitor_at_surface(&surface).filter(gdk::Monitor::is_valid)
        });
        let screen = screen.map(|screen| {
            let area = screen.geometry();
            (screen.connector().unwrap_or_default().into(), area.width(), area.height())
        });
        let size = screen.as_ref().map_or(placement.size, |&(_, width, height)| placement.size.fit((width, height)));
        let spot = Spot { size, screen };
        let before = self.spot.replace(spot.clone());
        if spot != before || moved {
            println!("panel: {} {} on {:?}", placement.corner.name(), size.name(), spot.screen);
            if size != before.size {
                self.resize(size);
            }
            // A new place is like a new size: the pointer may be over something else now.
            self.update_pointer(Pointer::resized);
            self.send(Event::Replaced);
            self.say_screen_changed(was_ready);
        }
        self.show_placement();
        self.draw();
    }

    pub(super) fn resize(&self, size: Size) {
        for &other in Size::ALL {
            if other == size { self.slate.add_css_class(other.name()) } else { self.slate.remove_css_class(other.name()) }
        }
        let gap = size.gap();
        for part in [&self.slate, &self.header, &self.body] {
            part.set_spacing(gap);
        }
        self.grid.set_row_spacing(gap as u32);
        self.grid.set_column_spacing(gap as u32);
        self.edit_text.set_visible(size != Size::Compact);
        for tile in &*self.tiles.borrow() {
            tile.resize(size);
        }
    }

    pub(super) fn say_screen_changed(&self, was_ready: bool) {
        if was_ready && self.panel.borrow().mode() == Mode::Paused {
            self.answer("Paused, because the screen changed.".to_owned());
        }
    }

    /// Changes the placement and remembers it.
    pub(super) fn arrange(self: &Rc<Self>, change: impl FnOnce(&mut Placement)) {
        let mut placement = self.placement.borrow().clone();
        change(&mut placement);
        if *self.placement.borrow() == placement {
            return;
        }
        let saved = store::save(&placement);
        if let Err(error) = &saved {
            println!("placement: can't save it: {error}");
        }
        self.unsaved.set(saved.is_err());
        self.placement.replace(placement);
        self.place();
    }

    /// Updates the controls in the editor window.
    pub(super) fn show_placement(&self) {
        if let Some(editor) = &*self.editor.borrow() {
            let text = |text: Option<glib::GString>| text.map(String::from).unwrap_or_default();
            let screens: Vec<_> = self.screens().iter().map(|screen| (text(screen.connector()), text(screen.description()))).collect();
            let problem = self.unsaved.get().then_some("This couldn't be saved, so it only counts until you quit.");
            editor.controls.show(&self.placement.borrow(), self.spot.borrow().size, &screens, problem);
        }
    }

    /// Whether the panel would cover a window depends on that window's size, which follows what is in it.
    pub(super) fn follow_size(self: &Rc<Self>, window: &gtk::ApplicationWindow) {
        let ui = Rc::downgrade(self);
        window.connect_realize(move |window| {
            let Some(surface) = window.surface() else { return };
            for size in ["width", "height"] {
                let ui = ui.clone();
                surface.connect_notify_local(Some(size), move |_, _| {
                    // Once whatever changed the size is over.
                    let ui = ui.clone();
                    glib::idle_add_local_once(move || {
                        if let Some(ui) = ui.upgrade() {
                            ui.draw();
                        }
                    });
                });
            }
        });
    }

    /// Opens the window for the panel itself, or raises it: where it goes, collapsing it, and quitting. The panel is
    /// paused while it is open.
    pub(super) fn open_placement(self: &Rc<Self>) {
        self.send(Event::OpenEditor);
        if let Some(editor) = &*self.editor.borrow() {
            editor.window.present();
            return;
        }
        let note = gtk::Label::builder()
            .label(if self.floating {
                "The panel is paused while this window is open. Changes count at once."
            } else {
                "The panel is paused while this window is open."
            })
            .wrap(true)
            .max_width_chars(48)
            .xalign(0.0)
            .build();
        let ui = Rc::downgrade(self);
        let controls = Controls::new(move |choice| {
            if let Some(ui) = ui.upgrade() {
                ui.arrange(|placement| match choice {
                    Choice::Corner(corner) => placement.corner = corner,
                    Choice::Size(size) => placement.size = size,
                    Choice::Screen(screen) => placement.screen = screen,
                });
            }
        });
        let reset = gtk::Button::builder().label("_Reset placement").use_underline(true).halign(gtk::Align::Start).build();
        // An ordinary window is where the desktop puts it.
        controls.root.set_visible(self.floating);
        reset.set_visible(self.floating);
        // The panel never has the keyboard, so its own buttons for these two can't be reached with it. This window
        // can: starting PointSlate again opens it.
        let edit = gtk::Button::with_mnemonic("_Edit panel…");
        edit.set_tooltip_text(Some("Change the buttons of this panel"));
        let panels = gtk::Button::with_mnemonic("_Panels…");
        panels.set_tooltip_text(Some("The list of your panels: choose another one, add, rename, delete, import and export"));
        let more = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        more.append(&edit);
        more.append(&panels);
        let media = gtk::Label::builder().wrap(true).max_width_chars(36).xalign(0.0).hexpand(true).css_classes(["two-lines"]).build();
        let players = gtk::Button::with_mnemonic("_Media player…");
        let media_row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        media_row.append(&media);
        media_row.append(&players);
        let ui = Rc::downgrade(self);
        players.connect_clicked(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.open_players();
            }
        });
        let collapse = gtk::Button::with_mnemonic("C_ollapse");
        collapse.set_tooltip_text(Some("Leave only the grip of the panel. Pressing the grip brings the panel back."));
        let quit = gtk::Button::with_mnemonic("_Quit PointSlate");
        let close = gtk::Button::with_mnemonic("_Close");
        let parts =
            [note.upcast_ref::<gtk::Widget>(), controls.root.upcast_ref(), reset.upcast_ref(), more.upcast_ref(), media_row.upcast_ref()];
        let window = dialog(&self.app, "Panel", &parts, &[&collapse, &quit, &close]);
        // The other window first, so that the panel doesn't count as free in between. This one has done its part then.
        for (button, open) in [(&edit, Self::open_editor as fn(&Rc<Self>)), (&panels, Self::open_profiles)] {
            let (ui, closing) = (Rc::downgrade(self), window.clone());
            button.connect_clicked(move |_| {
                if let Some(ui) = ui.upgrade() {
                    open(&ui);
                    closing.close();
                }
            });
        }
        let (ui, closing) = (Rc::downgrade(self), window.clone());
        collapse.connect_clicked(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.send(Event::Collapse);
                closing.close();
            }
        });
        let ui = Rc::downgrade(self);
        reset.connect_clicked(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.arrange(|placement| *placement = Placement { shown: placement.shown, ..Placement::default() });
                ui.send(Event::Expand);
            }
        });
        let closing = window.clone();
        close.connect_clicked(move |_| closing.close());
        let ui = Rc::downgrade(self);
        quit.connect_clicked(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.quit();
            }
        });
        let ui = Rc::downgrade(self);
        window.connect_close_request(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.editor.replace(None);
                ui.window_closed();
            }
            glib::Propagation::Proceed
        });
        self.follow_size(&window);
        // Why the panel isn't where or as large as chosen, if it isn't: that is there when the window opens.
        let ui = Rc::downgrade(self);
        say_when_active(&window, move || {
            let ui = ui.upgrade();
            ui.and_then(|ui| ui.editor.borrow().as_ref().map(|open| open.controls.says())).unwrap_or_default()
        });
        self.editor.replace(Some(Editor { window: window.clone(), controls, media }));
        self.show_players();
        self.show_placement();
        window.present();
    }
}
