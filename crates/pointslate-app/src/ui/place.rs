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
    /// Where the pointer was among all screens, where that can be known. Then none of what is below for the desktop's
    /// delays is needed.
    pointer: Option<(i32, i32)>,
    /// Where the panel was when it was taken hold of.
    start: (i32, i32),
    /// If it has hold of a corner: which one, and the size of the panel from before.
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
    size: (i32, i32),
}

/// A scale for the log.
fn percent(scale: i32) -> f64 {
    f64::from(scale) / 10.0
}

/// The smallest rectangle that has every screen in it.
fn all_screens() -> gdk::Rectangle {
    floating::screens().iter().map(|screen| screen.area).reduce(|a, b| a.union(&b)).unwrap_or(gdk::Rectangle::new(0, 0, 0, 0))
}

impl Screen {
    /// Its width and height in GTK's points.
    fn size(&self) -> (i32, i32) {
        (self.area.width() / self.unit, self.area.height() / self.unit)
    }

    /// Where a place on it is among all screens.
    fn global(&self, (x, y): (i32, i32)) -> (i32, i32) {
        (self.area.x() + x * self.unit, self.area.y() + y * self.unit)
    }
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
        let screens = floating::screens();
        let named = |name: &str| screens.iter().find(|screen| screen.name == name).cloned();
        let chosen = placement.screen.as_deref().and_then(named);
        // A panel that is already on that screen stays as it is: this takes it off the screen for a moment.
        let there = self.spot.borrow().screen.as_ref().map(|(name, _, _)| name.clone());
        let there = self.window.is_mapped() && there.is_some() && there.as_ref() == chosen.as_ref().map(|screen| &screen.name);
        if !there {
            floating::assign(&self.window, chosen.as_ref());
        }
        let screen = chosen.or_else(|| floating::screen_of(&self.window).as_deref().and_then(named));
        // Nothing says so when a panel that was hidden comes back to the screen that it was on.
        let screen = screen.or_else(|| self.screen_now());
        // Until the panel is on a screen, it gets the place that it would have on the first one. That is right where
        // there is only one, and otherwise until the desktop has chosen.
        let first = screen.as_ref().or(screens.first());
        let area = first.map(Screen::size);
        self.percent.set(first.map_or(100, |screen| screen.percent));
        floating::enlarge_text(self.percent.get());
        let grid = grid_of(&self.profile.borrow());
        let wanted = placement::enlarged(placement.scale, self.percent.get());
        let scale = area.map_or(wanted, |area| placement::fit(wanted, grid, placement.padding, area));
        let panel = placement::size_at(scale, grid, placement.padding);
        let at = area.map_or((0, 0), |area| placement.place.on(area, panel));
        floating::put(&self.window, first, at);
        let screen = screen.map(|screen| (screen.name.clone(), screen.size().0, screen.size().1));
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
    /// Returns the button there.
    fn point(&self, position: (f64, f64)) -> Option<Tile> {
        let tile = self.any_tile_at(position.0, position.1);
        let cursor = match tile {
            Some(tile) => self.drags(tile).then_some(floating::GRAB),
            None => Some(self.grip_at(position).map_or(floating::GRAB, Grip::cursor)),
        };
        self.window.set_cursor_from_name(cursor);
        tile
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
                let pull = grip.map(|grip| Pull { grip, size });
                let pointer = floating::pointer();
                self.drag.set(Some(Drag {
                    contact,
                    grab: position,
                    pointer,
                    start: from,
                    pull,
                    from,
                    waiting: false,
                    shown: 0,
                    moved: false,
                }));
                // While something is pressed, GTK only looks at the shape that this has, and not at the window's.
                if let Some(pressed) = self.widgets_at(position.0, position.1).next() {
                    pressed.set_cursor_from_name(Some(grip.map_or(floating::GRABBING, Grip::cursor)));
                    self.held.replace(Some(pressed));
                }
                self.hush();
                self.light(None);
                if pull.is_none() {
                    self.look_around();
                }
            }
            (tap::Event::Move(contact, _), Some(position)) => match drag {
                Some(drag) if drag.contact == contact => self.drag_to(drag, position, event.time()),
                None if self.floating => {
                    let tile = self.point(position);
                    // A finger isn't over anything once it is gone. And with the mouse held down, a button that wasn't
                    // pressed, or that the mouse has left since, does nothing when it is let go there.
                    let held = event.modifier_state().contains(gdk::ModifierType::BUTTON1_MASK);
                    self.light(tile.filter(|_| contact == Contact::Mouse && (!held || tile == self.panel.borrow().pressed())));
                }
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

    /// How far the pointer or the finger has gone since it took hold of the panel.
    fn dragged(&self, drag: Drag, position: (f64, f64), time: u32) -> (f64, f64) {
        if let Some((before, now)) = drag.pointer.zip(floating::pointer()) {
            let unit = f64::from(self.screen_now().map_or(1, |screen| screen.unit));
            return (f64::from(now.0 - before.0) / unit, f64::from(now.1 - before.1) / unit);
        }
        let old = drag.waiting || drag.moved && time.wrapping_sub(drag.shown).cast_signed() <= 0;
        let base = if old { drag.from } else { self.spot.borrow().at };
        let by = |base: i32, start: i32, position: f64, grab: f64| f64::from(base - start) + position - grab;
        (by(base.0, drag.start.0, position.0, drag.grab.0), by(base.1, drag.start.1, position.1, drag.grab.1))
    }

    fn drag_to(&self, mut drag: Drag, position: (f64, f64), time: u32) {
        let at = self.spot.borrow().at;
        let by = self.dragged(drag, position, time);
        if let Some(Pull { grip, size }) = drag.pull {
            let looks = (grid_of(&self.profile.borrow()), self.placement.borrow().padding);
            let (scale, _) = grip.pull(by, looks, drag.start, size, self.screen_size());
            // One that is kept as it is now, whatever the user wants the size of things to be on this screen.
            let scale = placement::enlarged(placement::reduced(scale, self.percent.get()), self.percent.get());
            let to = grip.held(drag.start, size, placement::size_at(scale, looks.0, looks.1));
            self.pull_to(drag, (scale, to));
            return;
        }
        let mut to = (drag.start.0 + by.0.round() as i32, drag.start.1 + by.1.round() as i32);
        if to == at && !drag.moved {
            return;
        }
        if let Some(here) = self.screen_now() {
            to = self.beside(&here, to);
            // On to the next screen, but not off all of them.
            let (all, panel) = (all_screens(), self.spot.borrow().panel);
            let within = |to: i32, start: i32, long: i32, panel: i32| to.min(start + long - panel).max(start);
            to.0 = within(to.0, (all.x() - here.area.x()) / here.unit, all.width() / here.unit, panel.0);
            to.1 = within(to.1, (all.y() - here.area.y()) / here.unit, all.height() / here.unit, panel.1);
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

    /// Finds out where the other windows are, for the drag that has just begun. They hardly move while it lasts.
    #[cfg(target_os = "linux")]
    fn look_around(self: &Rc<Self>) {
        // Not where they were the last time: until KWin answers, the panel stops nowhere.
        self.neighbors.take();
        let Some(bus) = self.bus.borrow().clone() else { return };
        if self.looking.replace(true) {
            return;
        }
        let ui = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            if let Err(error) = neighbors::ask(&bus).await {
                println!("neighbors: KWin can't be asked: {error}");
            }
            if let Some(ui) = ui.upgrade() {
                ui.looking.set(false);
            }
        });
    }

    #[cfg(windows)]
    fn look_around(&self) {
        self.neighbors.replace(neighbors::all());
    }

    /// Gets ready for KWin's answers.
    #[cfg(target_os = "linux")]
    pub(super) async fn hear_neighbors(bus: &crate::players::Bus) {
        let tell = |areas: Vec<Area>| {
            if let Some(ui) = UI.with_borrow(Clone::clone) {
                println!("neighbors: {}", areas.len());
                ui.neighbors.replace(areas);
            }
        };
        if let Err(error) = neighbors::listen(bus, tell).await {
            println!("neighbors: can't hear about them: {error}");
        }
    }

    /// The place next to a window for a panel that was dragged near it, or else where it was dragged to.
    fn beside(&self, here: &Screen, to: (i32, i32)) -> (i32, i32) {
        let local = |area: &Area| {
            let (x, y) = (|x: i32| (x - here.area.x()) / here.unit, |y: i32| (y - here.area.y()) / here.unit);
            Area { left: x(area.left), top: y(area.top), right: x(area.right), bottom: y(area.bottom) }
        };
        let windows: Vec<_> = self.neighbors.borrow().iter().map(local).collect();
        snap::snap(to, self.spot.borrow().panel, &windows, placement::enlarged(snap::REACH, self.percent.get()))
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
        self.put(at);
    }

    pub(super) fn put(&self, at: (i32, i32)) {
        floating::put(&self.window, self.screen_now().or_else(|| floating::screens().into_iter().next()).as_ref(), at);
    }

    /// GTK has just handed over what it drew, and the panel's new place with it. What the desktop reports after its
    /// answer here is measured from that place. The answer takes well under a millisecond.
    pub(super) fn drag_shown(&self) {
        if let Some(mut drag) = self.drag.get().filter(|drag| drag.waiting) {
            floating::settle(&self.window);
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
        let screens = floating::screens();
        let middle = here.global((at.0 + panel.0 / 2, at.1 + panel.1 / 2));
        let target = screens.iter().find(|screen| screen.area.contains_point(middle.0, middle.1)).unwrap_or(&here);
        let corner = here.global(at);
        let local = |corner: i32, start: i32| (corner - start) / target.unit;
        let to = Place::At(local(corner.0, target.area.x()), local(corner.1, target.area.y())).on(target.size(), panel);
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
                placement.scale = placement::reduced(scale, self.percent.get());
            }
            // With one screen, the panel isn't for that one in particular.
            if several {
                placement.screen = Some(target.name.clone());
            }
        });
        // Going to another screen takes the panel off this one, which GTK can't have while it handles the release.
        self.place_soon();
    }

    /// The screen that the panel was put on.
    pub(super) fn screen_now(&self) -> Option<Screen> {
        let name = self.spot.borrow().screen.as_ref()?.0.clone();
        floating::screens().into_iter().find(|screen| screen.name == name)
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
            let screens: Vec<_> = floating::screens().into_iter().map(|screen| (screen.name, screen.description)).collect();
            let problem = self.unsaved.get().then_some("This couldn't be saved, so it only counts until you quit.");
            let actual = placement::reduced(self.spot.borrow().scale, self.percent.get());
            editor.controls.show(&self.placement.borrow(), actual, &screens, problem);
        }
    }
}
