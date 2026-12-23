//! The part of the editor window that says where the panel goes: corner, size and screen.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk::prelude::*;
use pointslate_core::placement::{Corner, Placement, Size};

use crate::aloud;

const CORNERS: [(Corner, &str); 4] = [
    (Corner::TopLeft, "Top left"),
    (Corner::TopRight, "Top right"),
    (Corner::BottomLeft, "Bottom left"),
    (Corner::BottomRight, "Bottom right"),
];
const SIZES: [(Size, &str); 3] = [(Size::Compact, "Compact"), (Size::Standard, "Standard"), (Size::Large, "Large")];

/// What the user chose here. Each choice counts at once.
pub enum Choice {
    Corner(Corner),
    Size(Size),
    Screen(Option<String>),
}

pub struct Controls {
    pub root: gtk::Grid,
    corners: Vec<gtk::ToggleButton>,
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
    let buttons: Vec<_> = choices.iter().map(|&(_, name)| gtk::ToggleButton::builder().label(name).hexpand(true).build()).collect();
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
        let corners = group(&CORNERS, &choose, Choice::Corner);
        let sizes = group(&SIZES, &choose, Choice::Size);
        let (corner_name, size_name) = (row_name("Corner"), row_name("Size"));
        let screen = gtk::DropDown::from_strings(&[]);
        // Alt+S opens the list. The other two rows are buttons, which Tab reaches.
        let screen_name = gtk::Label::builder().label("_Screen").use_underline(true).mnemonic_widget(&screen).xalign(0.0).build();
        let connectors: Rc<RefCell<Vec<Option<String>>>> = Rc::default();
        let known = connectors.clone();
        screen.connect_selected_notify(move |screen| {
            let chosen = known.borrow().get(screen.selected() as usize).cloned();
            if let Some(connector) = chosen {
                choose(Choice::Screen(connector));
            }
        });
        // Below the choices, so that none of them moves under the pointer when it appears.
        let note = gtk::Label::builder().wrap(true).xalign(0.0).yalign(0.0).max_width_chars(48).lines(2).css_classes(["two-lines"]).build();

        // The corners are where they are on the screen.
        let map = gtk::Grid::builder().row_spacing(4).column_spacing(4).column_homogeneous(true).hexpand(true).build();
        for (button, (corner, _)) in corners.iter().zip(CORNERS) {
            map.attach(button, (!corner.is_left()).into(), (!corner.is_top()).into(), 1, 1);
        }
        let row = gtk::Box::builder().spacing(4).homogeneous(true).build();
        for button in &sizes {
            row.append(button);
        }
        let root = gtk::Grid::builder().row_spacing(10).column_spacing(16).build();
        root.attach(&corner_name, 0, 0, 1, 1);
        root.attach(&map, 1, 0, 1, 1);
        root.attach(&size_name, 0, 1, 1, 1);
        root.attach(&row, 1, 1, 1, 1);
        root.attach(&screen_name, 0, 2, 1, 1);
        root.attach(&screen, 1, 2, 1, 1);
        root.attach(&note, 0, 3, 2, 1);
        // A screen reader says these together with the buttons.
        map.update_relation(&[gtk::accessible::Relation::LabelledBy(&[corner_name.upcast_ref()])]);
        row.update_relation(&[gtk::accessible::Relation::LabelledBy(&[size_name.upcast_ref()])]);
        screen.update_relation(&[gtk::accessible::Relation::LabelledBy(&[screen_name.upcast_ref()])]);
        Self { root, corners, sizes, screen_name, screen, connectors, names: RefCell::default(), note, showing }
    }

    /// What it says below the choices now: why the panel isn't as chosen, if so.
    pub fn says(&self) -> String {
        self.note.text().into()
    }

    /// Shows the placement as it is now. `screens` has the connector and the description of each screen.
    pub fn show(&self, placement: &Placement, actual: Size, screens: &[(String, String)], problem: Option<&str>) {
        self.showing.set(true);
        for (button, (corner, _)) in self.corners.iter().zip(CORNERS) {
            button.set_active(corner == placement.corner);
        }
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
