//! The part of the editing window that is about the panel on the screen: its size, and which screen it is on. Where it is
//! there, the user says by dragging it.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk::prelude::*;
use pointslate_core::placement::{Placement, Size};

use crate::aloud;

const SIZES: [(Size, &str); 3] = [(Size::Compact, "Compact"), (Size::Standard, "Standard"), (Size::Large, "Large")];

/// What the user chose here. Each choice counts at once.
pub enum Choice {
    Size(Size),
    Screen(Option<String>),
}

pub struct Controls {
    pub root: gtk::Box,
    sizes: Vec<gtk::ToggleButton>,
    screen_name: gtk::Label,
    screen: gtk::DropDown,
    /// The connectors in the list of screens. The first entry is the desktop's choice.
    connectors: Rc<RefCell<Vec<Option<String>>>>,
    names: RefCell<Vec<String>>,
    /// Says why the panel isn't as chosen, if so.
    note: gtk::Label,
    /// Set while [`Self::show`] changes the controls, which isn't a choice.
    showing: Rc<Cell<bool>>,
}

/// Buttons of which one is always pressed.
fn group<T: Copy + 'static>(choices: &[(T, &str)], choose: &Rc<dyn Fn(Choice)>, choice: fn(T) -> Choice) -> Vec<gtk::ToggleButton> {
    let buttons: Vec<_> = choices.iter().map(|&(_, name)| gtk::ToggleButton::with_label(name)).collect();
    for button in &buttons[1..] {
        button.set_group(Some(&buttons[0]));
    }
    for (button, &(value, _)) in buttons.iter().zip(choices) {
        let choose = choose.clone();
        button.connect_toggled(move |button| {
            if button.is_active() {
                choose(choice(value));
            }
        });
    }
    buttons
}

fn row_name(text: &str) -> gtk::Label {
    gtk::Label::builder().label(text).xalign(0.0).build()
}

impl Controls {
    pub fn new(choose: impl Fn(Choice) + 'static) -> Self {
        let showing = Rc::new(Cell::new(false));
        let quiet = showing.clone();
        let choose: Rc<dyn Fn(Choice)> = Rc::new(move |choice| {
            if !quiet.get() {
                choose(choice);
            }
        });
        let sizes = group(&SIZES, &choose, Choice::Size);
        let size_name = row_name("Size");
        let screen = gtk::DropDown::builder().hexpand(true).build();
        // The name of a screen can be long, and must not make the window wider.
        let entries = gtk::SignalListItemFactory::new();
        entries.connect_setup(|_, entry| {
            if let Some(entry) = entry.downcast_ref::<gtk::ListItem>() {
                let name =
                    gtk::Label::builder().xalign(0.0).ellipsize(gtk::pango::EllipsizeMode::End).width_chars(20).max_width_chars(24).build();
                entry.set_child(Some(&name));
            }
        });
        entries.connect_bind(|_, entry| {
            let Some(entry) = entry.downcast_ref::<gtk::ListItem>() else { return };
            let name = entry.item().and_downcast::<gtk::StringObject>().map(|item| item.string()).unwrap_or_default();
            if let Some(label) = entry.child().and_downcast::<gtk::Label>() {
                label.set_label(&name);
            }
        });
        screen.set_factory(Some(&entries));
        let screen_name = row_name("Screen");
        let connectors: Rc<RefCell<Vec<Option<String>>>> = Rc::default();
        let known = connectors.clone();
        screen.connect_selected_notify(move |screen| {
            let chosen = known.borrow().get(screen.selected() as usize).cloned();
            if let Some(connector) = chosen {
                choose(Choice::Screen(connector));
            }
        });
        // Below the choices, so that none of them moves under the pointer when it appears.
        let note = gtk::Label::builder().wrap(true).xalign(0.0).yalign(0.0).max_width_chars(36).lines(2).css_classes(["two-lines"]).build();

        let row = gtk::Box::builder().spacing(4).homogeneous(true).build();
        for button in &sizes {
            row.append(button);
        }
        let lines = gtk::Grid::builder().row_spacing(8).column_spacing(12).build();
        lines.attach(&size_name, 0, 0, 1, 1);
        lines.attach(&row, 1, 0, 1, 1);
        lines.attach(&screen_name, 0, 1, 1, 1);
        lines.attach(&screen, 1, 1, 1, 1);
        let root = gtk::Box::new(gtk::Orientation::Vertical, 8);
        root.append(&lines);
        root.append(&note);
        // A screen reader says these together with the buttons.
        row.update_relation(&[gtk::accessible::Relation::LabelledBy(&[size_name.upcast_ref()])]);
        screen.update_relation(&[gtk::accessible::Relation::LabelledBy(&[screen_name.upcast_ref()])]);
        Self { root, sizes, screen_name, screen, connectors, names: RefCell::default(), note, showing }
    }

    /// What it says below the choices now: why the panel isn't as chosen, if so.
    pub fn says(&self) -> String {
        self.note.text().into()
    }

    /// Shows the placement as it is now. `screens` has the connector and the description of each screen.
    pub fn show(&self, placement: &Placement, actual: Size, screens: &[(String, String)], problem: Option<&str>) {
        self.showing.set(true);
        for (button, (size, _)) in self.sizes.iter().zip(SIZES) {
            button.set_active(size == placement.size);
        }
        let mut connectors = vec![None];
        let mut names = vec!["Automatic".to_owned()];
        for (connector, description) in screens {
            connectors.push(Some(connector.clone()));
            names.push(if description.is_empty() || description == connector {
                connector.clone()
            } else {
                format!("{connector} · {description}")
            });
        }
        let missing = placement.screen.as_ref().filter(|_| !connectors.contains(&placement.screen));
        if let Some(missing) = missing {
            connectors.push(Some(missing.clone()));
            names.push(format!("{missing} · not connected"));
        }
        let selected = connectors.iter().position(|connector| *connector == placement.screen).unwrap_or(0);
        // A new list closes an open menu, so only when something changed.
        if *self.names.borrow() != names {
            self.connectors.replace(connectors);
            let list: Vec<_> = names.iter().map(String::as_str).collect();
            self.screen.set_model(Some(&gtk::StringList::new(&list)));
            self.names.replace(names);
        }
        self.screen.set_selected(selected as u32);
        // With one screen there is nothing to choose.
        let several = screens.len() > 1 || placement.screen.is_some();
        self.screen.set_visible(several);
        self.screen_name.set_visible(several);
        let name = |size| SIZES.iter().find(|(other, _)| *other == size).map_or("", |(_, name)| name);
        let note = match (problem, missing) {
            (Some(problem), _) => problem.to_owned(),
            (None, Some(missing)) => format!("{missing} isn't connected. The panel goes back to it when it is."),
            (None, None) if actual != placement.size => {
                format!("{} doesn't fit on this screen, so the panel is {} for now.", name(placement.size), name(actual).to_lowercase())
            }
            (None, None) => String::new(),
        };
        // A screen reader says it when it changes: it is about a choice that was just made, somewhere else in the window.
        if self.note.text() != note {
            aloud::say(&self.note, &note);
        }
        self.note.set_label(&note);
        self.showing.set(false);
    }
}
