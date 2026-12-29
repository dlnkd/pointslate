//! The part of the editing window that is about the panel on the screen: which screen it is on, and how much
//! space is around its buttons. Where it is there and how
//! large it is, the user says by dragging it and its corners.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk::prelude::*;
use pointslate_core::placement::{PADDINGS, Placement};

use crate::aloud;

pub struct Controls {
    pub root: gtk::Box,
    screen_name: gtk::Label,
    screen: gtk::DropDown,
    padding: gtk::SpinButton,
    /// The connectors in the list of screens. The first entry is the desktop's choice.
    connectors: Rc<RefCell<Vec<Option<String>>>>,
    names: RefCell<Vec<String>>,
    /// Says why the panel isn't as chosen, if so.
    note: gtk::Label,
    /// Set while [`Self::show`] changes the controls, which isn't a choice.
    showing: Rc<Cell<bool>>,
}

fn row_name(text: &str) -> gtk::Label {
    gtk::Label::builder().label(text).xalign(0.0).build()
}

impl Controls {
    /// `choose` gets the connector of the screen that the user chose, or None for the desktop's choice, and `pad`
    /// the space around the buttons. Both count at once.
    pub fn new(choose: impl Fn(Option<String>) + 'static, pad: impl Fn(i32) + 'static) -> Self {
        let showing = Rc::new(Cell::new(false));
        let quiet = showing.clone();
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
            if let Some(connector) = chosen.filter(|_| !quiet.get()) {
                choose(connector);
            }
        });
        let padding = gtk::SpinButton::with_range((*PADDINGS.start()).into(), (*PADDINGS.end()).into(), 2.0);
        padding.set_numeric(true);
        padding.set_halign(gtk::Align::Start);
        padding.set_tooltip_text(Some("The space around the buttons, in pixels. With more of it, there is more to drag the slate by"));
        let quiet = showing.clone();
        padding.connect_value_changed(move |padding| {
            if !quiet.get() {
                pad(padding.value_as_int());
            }
        });
        // Below the choices, so that none of them moves under the pointer when it appears.
        let note = gtk::Label::builder().wrap(true).xalign(0.0).yalign(0.0).max_width_chars(36).lines(2).css_classes(["two-lines"]).build();

        let lines = gtk::Grid::builder().row_spacing(8).column_spacing(12).build();
        lines.attach(&screen_name, 0, 0, 1, 1);
        lines.attach(&screen, 1, 0, 1, 1);
        let padding_name = row_name("Edge padding");
        lines.attach(&padding_name, 0, 1, 1, 1);
        lines.attach(&padding, 1, 1, 1, 1);
        padding.update_relation(&[gtk::accessible::Relation::LabelledBy(&[padding_name.upcast_ref()])]);
        let root = gtk::Box::new(gtk::Orientation::Vertical, 8);
        root.append(&lines);
        root.append(&note);
        // A screen reader says these together with the buttons.
        screen.update_relation(&[gtk::accessible::Relation::LabelledBy(&[screen_name.upcast_ref()])]);
        Self { root, screen_name, screen, padding, connectors, names: RefCell::default(), note, showing }
    }

    /// What it says below the choices now: why the panel isn't as chosen, if so.
    pub fn says(&self) -> String {
        self.note.text().into()
    }

    /// Shows the placement as it is now. `screens` has the connector and the description of each screen.
    pub fn show(&self, placement: &Placement, actual: i32, screens: &[(String, String)], problem: Option<&str>) {
        self.showing.set(true);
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
        self.padding.set_value(placement.padding.into());
        // With one screen there is nothing to choose.
        let several = screens.len() > 1 || placement.screen.is_some();
        self.screen.set_visible(several);
        self.screen_name.set_visible(several);
        let note = match (problem, missing) {
            (Some(problem), _) => problem.to_owned(),
            (None, Some(missing)) => format!("{missing} isn't connected. The slate goes back to it when it is."),
            // Less than one percent isn't worth a word: it can be from an older file, which has whole ones.
            (None, None) if actual + 10 <= placement.scale => {
                "This screen has no room for the slate at the size you gave it, so it is smaller for now.".to_owned()
            }
            (None, None) => String::new(),
        };
        // A screen reader says it when it changes: it is about a choice that was just made, somewhere else in the window.
        if self.note.text() != note {
            aloud::say(&self.note, &note);
        }
        self.note.set_label(&note);
        self.note.set_visible(!note.is_empty());
        self.showing.set(false);
    }
}
