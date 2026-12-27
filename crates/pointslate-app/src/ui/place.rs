//! Where the panel is: the user drags it, and it follows the screens.

use super::*;

/// The panel while it is being dragged.
///
/// A position on it is measured from its own top left, which moves with it. So each one has to be read against the place
/// where the panel was when the desktop sent it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Drag {
    contact: Contact,
    /// The point of the panel that is under the pointer or the finger, and stays there.
    grab: (f64, f64),
    /// Where the panel was before its last move.
    from: (i32, i32),
    /// The desktop doesn't have the last move yet.
    waiting: bool,
    /// When it had, in the milliseconds of the desktop's events. Earlier ones are from before the move.
    shown: u32,
    moved: bool,
}

impl Ui {
    /// A screen came, went, turned or changed its size. Arming and a tap in progress end at once: other tiles may be
    /// under the pointer now, and the desktop may have moved the windows. Where the panel goes is decided afterwards.
    pub(super) fn screens_changed(self: &Rc<Self>) {
        let was_ready = self.panel.borrow().mode() == Mode::Ready;
        self.stop_drag();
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
        // The desktop decides where an ordinary window is. And a panel that is being dragged gets its place at the end of
        // that: until then it can be on two screens at once.
        if !self.floating || self.drag.get().is_some() {
            return;
        }
        let placement = self.placement.borrow().clone();
        let screens = self.screens();
        let named = |name: &str| screens.iter().find(|screen| screen.connector().is_some_and(|c| c == name)).cloned();
        let chosen = placement.screen.as_deref().and_then(named);
        let was_ready = self.panel.borrow().mode() == Mode::Ready;
        // A panel that is already on that screen stays as it is: this takes it off the screen for a moment.
        let there = self.spot.borrow().screen.as_ref().map(|(name, _, _)| name.clone());
        let there =
            self.window.is_mapped() && there.is_some() && there == chosen.as_ref().and_then(gdk::Monitor::connector).map(String::from);
        if self.window.monitor() != chosen && !there {
            self.window.set_monitor(chosen.as_ref());
        }
        let screen = chosen.or_else(|| {
            let surface = self.window.surface().filter(|_| self.window.is_mapped())?;
            gtk::prelude::WidgetExt::display(&self.window).monitor_at_surface(&surface).filter(gdk::Monitor::is_valid)
        });
        // Nothing says so when a panel that was hidden comes back to the screen that it was on.
        let screen = screen.or_else(|| self.screen_now());
        // Until the panel is on a screen, it gets the place that it would have on the first one. That is right where
        // there is only one, and otherwise until the desktop has chosen.
        let area = screen.as_ref().or(screens.first()).map(|screen| (screen.geometry().width(), screen.geometry().height()));
        let screen = screen.zip(area).map(|(screen, (width, height))| (screen.connector().unwrap_or_default().into(), width, height));
        let size = area.map_or(placement.size, |area| placement.size.fit(area));
        let at = area.map_or((0, 0), |area| placement.place.on(area, size.panel()));
        self.window.set_margin(Edge::Left, at.0);
        self.window.set_margin(Edge::Top, at.1);
        let spot = Spot { size, screen, at };
        let before = self.spot.replace(spot.clone());
        if spot != before {
            println!("panel: at {},{} {} on {:?}", at.0, at.1, size.name(), spot.screen);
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

    /// Whether the panel can be dragged from here: everywhere but on its buttons.
    fn is_free(&self, x: f64, y: f64) -> bool {
        self.tile_at(x, y).is_none() && !self.widgets_at(x, y).any(|widget| widget == self.status)
    }

    /// Moves the panel with the pointer or the finger that took hold of it where it has no button.
    pub(super) fn follow_drag(self: &Rc<Self>, tap: tap::Event, event: &gdk::Event) {
        let drag = self.drag.get();
        match (tap, event.position()) {
            (tap::Event::Press(contact, None), Some((x, y))) if drag.is_none() && self.floating && self.is_free(x, y) => {
                let from = self.spot.borrow().at;
                self.drag.set(Some(Drag { contact, grab: (x, y), from, waiting: false, shown: 0, moved: false }));
                self.window.set_cursor_from_name(Some("grabbing"));
            }
            (tap::Event::Move(contact, _), Some(position)) => {
                if let Some(drag) = drag.filter(|drag| drag.contact == contact) {
                    self.drag_to(drag, position, event.time());
                }
            }
            (tap::Event::Release(contact, _) | tap::Event::Cancel(contact), _) if drag.is_some_and(|drag| drag.contact == contact) => {
                self.drop_panel();
            }
            _ => {}
        }
    }

    fn drag_to(&self, mut drag: Drag, position: (f64, f64), time: u32) {
        let at = self.spot.borrow().at;
        let old = drag.waiting || drag.moved && time.wrapping_sub(drag.shown).cast_signed() <= 0;
        let base = if old { drag.from } else { at };
        let mut to = (base.0 + (position.0 - drag.grab.0).round() as i32, base.1 + (position.1 - drag.grab.1).round() as i32);
        // On to the next screen, but not off all of them.
        if let Some(here) = self.screen_now() {
            let (all, here, panel) = (self.all_screens(), here.geometry(), self.spot.borrow().size.panel());
            let within = |to: i32, start: i32, long: i32, panel: i32| to.min(start + long - panel).max(start);
            to.0 = within(to.0, all.x() - here.x(), all.width(), panel.0);
            to.1 = within(to.1, all.y() - here.y(), all.height(), panel.1);
        }
        if to == at {
            return;
        }
        if !drag.waiting {
            drag.from = at;
        }
        (drag.waiting, drag.moved) = (true, true);
        self.drag.set(Some(drag));
        self.move_to(to);
    }

    fn move_to(&self, at: (i32, i32)) {
        self.spot.borrow_mut().at = at;
        self.window.set_margin(Edge::Left, at.0);
        self.window.set_margin(Edge::Top, at.1);
    }

    /// GTK has just handed over what it drew, and the panel's new place with it. What the desktop reports after its
    /// answer here is measured from that place. The answer takes well under a millisecond.
    pub(super) fn drag_shown(&self) {
        if let Some(mut drag) = self.drag.get().filter(|drag| drag.waiting) {
            let display = gtk::prelude::WidgetExt::display(&self.window);
            // KWin puts the panel there after it has answered the first one.
            display.sync();
            display.sync();
            drag.waiting = false;
            drag.shown = (glib::monotonic_time() / 1000) as u32;
            self.drag.set(Some(drag));
        }
    }

    /// Ends a drag, whatever ended it. Where the panel goes then is for the caller.
    pub(super) fn stop_drag(&self) -> Option<Drag> {
        let drag = self.drag.take();
        if drag.is_some() {
            self.window.set_cursor(None);
        }
        drag
    }

    /// The panel was let go: it stays there, whole, and on the screen that has its middle.
    fn drop_panel(self: &Rc<Self>) {
        let Some(drag) = self.stop_drag().filter(|drag| drag.moved) else { return };
        let (Some(here), (at, panel)) = (self.screen_now(), (self.spot.borrow().at, self.spot.borrow().size.panel())) else { return };
        let area = here.geometry();
        let screens = self.screens();
        let middle = (area.x() + at.0 + panel.0 / 2, area.y() + at.1 + panel.1 / 2);
        let target = screens.iter().find(|screen| screen.geometry().contains_point(middle.0, middle.1)).unwrap_or(&here);
        let there = target.geometry();
        let to = Place::At(area.x() + at.0 - there.x(), area.y() + at.1 - there.y()).on((there.width(), there.height()), panel);
        if *target == here && to != at {
            self.move_to(to);
            // It was let go beyond the edge, so it isn't where the pointer left it.
            self.update_pointer(Pointer::resized);
        }
        println!("panel: dropped at {},{} by {:?}", to.0, to.1, drag.contact);
        let several = screens.len() > 1;
        self.remember(|placement| {
            placement.place = Place::At(to.0, to.1);
            // With one screen, the panel isn't for that one in particular.
            if several {
                placement.screen = target.connector().map(String::from);
            }
        });
        // Going to another screen takes the panel off this one, which GTK can't have while it handles the release.
        self.place_soon();
    }

    /// The screen that the panel was put on.
    fn screen_now(&self) -> Option<gdk::Monitor> {
        let name = self.spot.borrow().screen.as_ref()?.0.clone();
        self.screens().into_iter().find(|screen| screen.connector().is_some_and(|connector| connector == name))
    }

    /// The smallest rectangle that has every screen in it.
    fn all_screens(&self) -> gdk::Rectangle {
        self.screens().iter().map(gdk::Monitor::geometry).reduce(|a, b| a.union(&b)).unwrap_or(gdk::Rectangle::new(0, 0, 0, 0))
    }

    pub(super) fn resize(&self, size: Size) {
        for &other in Size::ALL {
            if other == size { self.slate.add_css_class(other.name()) } else { self.slate.remove_css_class(other.name()) }
        }
        let gap = size.gap();
        for part in [&self.slate, &self.header] {
            part.set_spacing(gap);
        }
        self.grid.set_row_spacing(gap as u32);
        self.grid.set_column_spacing(gap as u32);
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
        if self.remember(change) {
            self.place();
        }
    }

    /// Remembers another placement, and says whether it is another one.
    fn remember(&self, change: impl FnOnce(&mut Placement)) -> bool {
        let mut placement = self.placement.borrow().clone();
        change(&mut placement);
        if *self.placement.borrow() == placement {
            return false;
        }
        let saved = store::save(&placement);
        if let Err(error) = &saved {
            println!("placement: can't save it: {error}");
        }
        self.unsaved.set(saved.is_err());
        self.placement.replace(placement);
        true
    }

    /// Updates the controls in the editing window.
    pub(super) fn show_placement(&self) {
        if let Some(editor) = &*self.editing.borrow() {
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
}
