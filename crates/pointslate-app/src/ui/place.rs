//! Where the panel is and how large: the user drags it and its corners, and it follows the screens.

use super::*;

/// The panel while it is being dragged, or while one of its corners is.
///
/// A position on it is measured from its own top left, which moves with it. So each one has to be read against the place
/// where the panel was when the desktop sent it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Drag {
    contact: Contact,
    /// The point of the panel that is under the pointer or the finger, and stays there.
    grab: (f64, f64),
    /// If it has hold of a corner: which one, and the place and size of the panel from before.
    pull: Option<Pull>,
    /// Where the panel was before its last move.
    from: (i32, i32),
    /// The desktop doesn't have the last move yet.
    waiting: bool,
    /// When it had, in the milliseconds of the desktop's events. Earlier ones are from before the move.
    shown: u32,
    moved: bool,
}

#[derive(Clone, Copy, Debug)]
struct Pull {
    grip: Grip,
    at: (i32, i32),
    size: (i32, i32),
}

/// A scale for the log.
fn percent(scale: i32) -> f64 {
    f64::from(scale) / 10.0
}

impl Ui {
    /// A screen came, went, turned or changed its size. A tap in progress ends at once: other tiles may be under the
    /// pointer now, and the desktop may have moved the windows. Where the panel goes is decided afterwards.
    pub(super) fn screens_changed(self: &Rc<Self>) {
        self.stop_drag();
        self.update_pointer(Pointer::resized);
        self.send(Event::Replaced);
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
    /// anything, a tap in progress ends, because other tiles may be under the pointer now.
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
        let grid = grid_of(&self.profile.borrow());
        let scale = area.map_or(placement.scale, |area| placement::fit(placement.scale, grid, placement.padding, area));
        let panel = placement::size_at(scale, grid, placement.padding);
        let at = area.map_or((0, 0), |area| placement.place.on(area, panel));
        self.window.set_margin(Edge::Left, at.0);
        self.window.set_margin(Edge::Top, at.1);
        let spot = Spot { scale, panel, screen, at };
        let before = self.spot.replace(spot.clone());
        if spot != before {
            println!("panel: at {},{} {}x{} {}% on {:?}", at.0, at.1, panel.0, panel.1, percent(scale), spot.screen);
            if (scale, panel) != (before.scale, before.panel) {
                self.resize();
            }
            // It would stay where the panel was.
            self.hush();
            // A new place is like a new size: the pointer may be over something else now.
            self.update_pointer(Pointer::resized);
            self.send(Event::Replaced);
        }
        self.show_placement();
        self.draw();
    }

    /// The corner of the panel that a press at this position takes hold of, if any.
    fn grip_at(&self, position: (f64, f64)) -> Option<Grip> {
        let spot = self.spot.borrow();
        Grip::at(position, spot.scale, spot.panel)
    }

    /// The panel has nothing on it that says so, so the pointer does: its corners can be pulled, and the rest of the space
    /// around the buttons drags it.
    fn point(&self, position: (f64, f64)) {
        let cursor = match self.any_tile_at(position.0, position.1) {
            Some(tile) => self.drags(tile).then_some("grab"),
            None => Some(self.grip_at(position).map_or("grab", Grip::cursor)),
        };
        self.window.set_cursor_from_name(cursor);
    }

    /// Moves the panel with the pointer or the finger that took hold of it where it has no button, or makes it larger and
    /// smaller from its corners.
    pub(super) fn follow_drag(self: &Rc<Self>, tap: tap::Event, event: &gdk::Event) {
        let drag = self.drag.get();
        match (tap, event.position()) {
            (tap::Event::Press(contact, None), Some(position)) if drag.is_none() && self.floating => {
                let (from, size) = (self.spot.borrow().at, self.spot.borrow().panel);
                // A button that drags the panel does that in a corner too.
                let grip = self.grip_at(position).filter(|_| self.any_tile_at(position.0, position.1).is_none());
                let pull = grip.map(|grip| Pull { grip, at: from, size });
                self.drag.set(Some(Drag { contact, grab: position, pull, from, waiting: false, shown: 0, moved: false }));
                // While something is pressed, GTK only looks at the shape that this has, and not at the window's.
                if let Some(pressed) = self.widgets_at(position.0, position.1).next() {
                    pressed.set_cursor_from_name(Some(grip.map_or("grabbing", Grip::cursor)));
                    self.held.replace(Some(pressed));
                }
                self.hush();
            }
            (tap::Event::Move(contact, _), Some(position)) => match drag {
                Some(drag) if drag.contact == contact => self.drag_to(drag, position, event.time()),
                None if self.floating => self.point(position),
                _ => {}
            },
            (tap::Event::Release(contact, _) | tap::Event::Cancel(contact), position)
                if drag.is_some_and(|drag| drag.contact == contact) =>
            {
                self.drop_panel();
                // The pointer is still where it can take hold of the panel again.
                if let Some(position) = position {
                    self.point(position);
                }
            }
            _ => {}
        }
    }

    fn drag_to(&self, mut drag: Drag, position: (f64, f64), time: u32) {
        let at = self.spot.borrow().at;
        let old = drag.waiting || drag.moved && time.wrapping_sub(drag.shown).cast_signed() <= 0;
        let base = if old { drag.from } else { at };
        if let Some(Pull { grip, at: start, size }) = drag.pull {
            let by = |base: i32, start: i32, position: f64, grab: f64| f64::from(base - start) + position - grab;
            let by = (by(base.0, start.0, position.0, drag.grab.0), by(base.1, start.1, position.1, drag.grab.1));
            self.pull_to(
                drag,
                grip.pull(by, (grid_of(&self.profile.borrow()), self.placement.borrow().padding), start, size, self.screen_size()),
            );
            return;
        }
        let mut to = (base.0 + (position.0 - drag.grab.0).round() as i32, base.1 + (position.1 - drag.grab.1).round() as i32);
        // On to the next screen, but not off all of them.
        if let Some(here) = self.screen_now() {
            let (all, here, panel) = (self.all_screens(), here.geometry(), self.spot.borrow().panel);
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

    fn pull_to(&self, mut drag: Drag, (scale, to): (i32, (i32, i32))) {
        let at = self.spot.borrow().at;
        if (scale, to) == (self.spot.borrow().scale, at) {
            return;
        }
        if !drag.waiting {
            drag.from = at;
        }
        // What the desktop reports next is only measured from somewhere else if the top left moves.
        drag.waiting |= to != at;
        drag.moved = true;
        self.drag.set(Some(drag));
        {
            let mut spot = self.spot.borrow_mut();
            (spot.scale, spot.panel) = (scale, placement::size_at(scale, grid_of(&self.profile.borrow()), self.placement.borrow().padding));
        }
        self.resize();
        self.move_to(to);
    }

    /// The width and height of the screen that the panel is on.
    fn screen_size(&self) -> (i32, i32) {
        self.spot.borrow().screen.as_ref().map_or((i32::MAX / 1000, i32::MAX / 1000), |&(_, width, height)| (width, height))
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
        if let Some(pressed) = self.held.take() {
            pressed.set_cursor(None);
        }
        drag
    }

    /// The panel was let go: it stays there, whole, and on the screen that has its middle.
    fn drop_panel(self: &Rc<Self>) {
        let Some(drag) = self.stop_drag().filter(|drag| drag.moved) else { return };
        let (Some(here), (at, panel)) = (self.screen_now(), (self.spot.borrow().at, self.spot.borrow().panel)) else { return };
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
        let scale = self.spot.borrow().scale;
        println!("panel: dropped at {},{} {}% by {:?}", to.0, to.1, percent(scale), drag.contact);
        let several = screens.len() > 1;
        self.remember(|placement| {
            placement.place = Place::At(to.0, to.1);
            // Not after it was only moved: it can be smaller than the user wants it, for want of room here.
            if drag.pull.is_some() {
                placement.scale = scale;
            }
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

    /// Gives the panel the size that it has in [`Ui::spot`].
    pub(super) fn resize(&self) {
        self.scaled.resize(self.spot.borrow().scale, grid_of(&self.profile.borrow()), self.placement.borrow().padding);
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
            editor.controls.show(&self.placement.borrow(), self.spot.borrow().scale, &screens, problem);
        }
    }
}
