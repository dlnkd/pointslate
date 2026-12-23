//! Media buttons: which player they are for, the window that asks, and what a tap on one does.

use pointslate_core::media::{self, State};
use pointslate_core::profile::Media;

use super::*;
use crate::players::{self, Change, Outcome};

const NO_PLAYER: &str = "No media player is open. Open one, then tap again. Nothing was sent.";
const NO_BUS: &str = "PointSlate can't reach media players on this desktop. Nothing was sent.";
const CHOOSE: &str = "Choose the media player for these buttons first. Nothing was sent.";

/// The window that asks which player the media buttons are for.
pub(super) struct Chooser {
    window: gtk::ApplicationWindow,
    text: gtk::Label,
    list: gtk::Box,
    choose: gtk::Button,
    /// Never shown, and never marked. It is in a group with every player, so that a list of one is a choice too.
    group: gtk::CheckButton,
    /// The bus name and the connection of the player that is marked in the list.
    marked: RefCell<Option<(String, String)>>,
}

impl Chooser {
    pub(super) fn window(&self) -> gtk::ApplicationWindow {
        self.window.clone()
    }
}

/// What a command asks of a player, to follow "ask Elisa".
const fn wish(command: Media) -> &'static str {
    match command {
        Media::PlayPause => "to play or pause",
        Media::Next => "for the next track",
        Media::Previous => "for the previous track",
    }
}

/// What a player can't do, to follow "Elisa can't".
const fn deed(command: Media) -> &'static str {
    match command {
        Media::PlayPause => "play or pause",
        Media::Next => "go to the next track",
        Media::Previous => "go to the previous track",
    }
}

/// How a command ended, for the panel. It always says whether anything was sent.
fn said(outcome: Outcome, player: &str, command: Media) -> String {
    match outcome {
        Outcome::Sent => format!("Asked {player} {}.", wish(command)),
        Outcome::Cannot => format!("{player} can't {} right now. Nothing was sent.", deed(command)),
        Outcome::Gone => format!("{player} has closed. Nothing was sent."),
        Outcome::Silent => format!("{player} doesn't answer. Nothing was sent."),
        Outcome::Stopped => "The panel stopped being ready before this could go out. Nothing was sent.".to_owned(),
        Outcome::Left => format!("{player} closed before it answered. It may not have done it."),
        Outcome::Unanswered => format!("{player} didn't answer. It may not have done it."),
        Outcome::Refused => format!("{player} answered with an error. It may not have done it."),
        Outcome::Failed => format!("Something went wrong on the way to {player}. It may not have done it."),
    }
}

/// What the buttons say while they have no player, and whether there is something to choose from.
fn without(state: State<'_>, reachable: bool) -> (String, bool) {
    match state {
        State::Ready(_) => (String::new(), false),
        State::Nothing if reachable => (NO_PLAYER.to_owned(), false),
        State::Nothing => (NO_BUS.to_owned(), false),
        State::Choose => (CHOOSE.to_owned(), true),
        State::Missing { title, others } => {
            (format!("{title} has closed. Open a player or choose a different one. Nothing was sent."), others)
        }
    }
}

impl Ui {
    /// Keeps the list of media players. This runs for as long as PointSlate does.
    pub(super) async fn watch_players(self: Rc<Self>) {
        let bus = match players::connect().await {
            Ok(bus) => bus,
            Err(error) => {
                println!("media: no session bus: {error}");
                return;
            }
        };
        self.bus.replace(Some(bus.clone()));
        let ui = Rc::downgrade(&self);
        drop(self);
        let ended = players::watch(&bus, |change| {
            if let Some(ui) = ui.upgrade() {
                ui.players_changed(change);
            }
        })
        .await;
        println!("media: the session bus is gone: {ended:?}");
        if let Some(ui) = ui.upgrade() {
            ui.bus.take();
            let names: Vec<_> = ui.players.borrow().running().iter().map(|player| player.name.clone()).collect();
            for name in names {
                ui.players_changed(Change::Vanished(name));
            }
        }
    }

    fn players_changed(self: &Rc<Self>, change: Change) {
        let before = self.players.borrow().turn();
        match change {
            Change::Appeared(player) => self.players.borrow_mut().appeared(player),
            Change::Vanished(name) => self.players.borrow_mut().vanished(&name),
        }
        let (count, turn) = (self.players.borrow().running().len(), self.players.borrow().turn());
        println!("media: {count} running");
        if turn == before {
            self.draw();
        } else {
            // A tap that is under way was for what the button said before.
            self.send(Event::PlayerChanged);
        }
        self.show_players();
    }

    /// What a media tile shows under its name: the player, or why it has none.
    pub(super) fn media_hint(&self) -> Result<String, Trouble> {
        match self.players.borrow().state() {
            State::Ready(player) => Ok(player.title.clone()),
            State::Nothing | State::Missing { others: false, .. } => Err(Trouble::NoPlayer),
            State::Choose | State::Missing { others: true, .. } => Err(Trouble::ChoosePlayer),
        }
    }

    /// The answer to a tap on a media button in preview.
    pub(super) fn explain_media(&self, command: Media) -> String {
        let what = match self.players.borrow().state() {
            State::Ready(player) => format!("This would ask {} {}.", player.title, wish(command)),
            _ => format!("This would ask a media player {}.", wish(command)),
        };
        let how = if self.panel.borrow().is_supported() { " To use it, press Enable." } else { "" };
        format!("{what} Nothing was sent.{how}")
    }

    /// Sends a command to the player that the buttons name. Returns how that ended, or None if the player still has to
    /// answer. Without a player nothing is sent, and the user is asked if there is something to choose from.
    pub(super) fn play(self: &Rc<Self>, command: Media, job: Job) -> Option<String> {
        let target = match self.players.borrow().state() {
            State::Ready(player) => Some((player.title.clone(), player.owner.clone())),
            _ => None,
        };
        let bus = self.bus.borrow().clone();
        let (Some((title, owner)), Some(bus)) = (target, bus) else {
            self.send(Event::Done(job));
            let (why, choice) = without(self.players.borrow().state(), self.bus.borrow().is_some());
            if choice {
                self.open_players();
            }
            // Without the bus there are no players, so this isn't reached with one.
            return Some(if why.is_empty() { NO_BUS.to_owned() } else { why });
        };
        let (ui, left) = (Rc::downgrade(self), self.left_ready.get());
        glib::spawn_future_local(async move {
            // The player's answers take a moment, in which the user can pause the panel or the screen can lock. Arming
            // it again in that moment doesn't bring the tap back.
            let still = || ui.upgrade().is_some_and(|ui| ui.left_ready.get() == left && ui.panel.borrow().is_sending(job));
            let outcome = players::send(&bus, &owner, command, still).await;
            let Some(ui) = ui.upgrade() else { return };
            if outcome == Outcome::Sent {
                ui.players.borrow_mut().used(&owner);
            }
            ui.send(Event::Done(job));
            ui.finish(said(outcome, &title, command));
        });
        None
    }

    /// The line about media in the panel's own window.
    pub(super) fn media_line(&self) -> String {
        match self.players.borrow().state() {
            State::Ready(player) => format!("Media buttons are for {}.", player.title),
            State::Nothing if self.bus.borrow().is_some() => "Media buttons: no player is open.".to_owned(),
            State::Nothing => "Media buttons: players can't be reached on this desktop.".to_owned(),
            State::Choose => "Media buttons: no player is chosen.".to_owned(),
            State::Missing { title, .. } => format!("Media buttons were for {title}, which has closed."),
        }
    }

    /// Opens the window that asks which player the media buttons are for, or raises it. The panel is paused while it
    /// is open.
    pub(super) fn open_players(self: &Rc<Self>) {
        self.send(Event::OpenEditor);
        if let Some(chooser) = &*self.chooser.borrow() {
            chooser.window.present();
            return;
        }
        let text = gtk::Label::builder().wrap(true).max_width_chars(48).xalign(0.0).build();
        let list =
            gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(4).accessible_role(gtk::AccessibleRole::RadioGroup).build();
        list.update_property(&[gtk::accessible::Property::Label("Media players")]);
        let about = gtk::Label::builder()
            .label("PointSlate only asks the player to play, pause or change the track. The panel is paused while this window is open.")
            .wrap(true)
            .max_width_chars(48)
            .xalign(0.0)
            .css_classes(["dim-label"])
            .build();
        let group = gtk::CheckButton::new();
        let cancel = gtk::Button::with_mnemonic("_Cancel");
        let choose = gtk::Button::with_mnemonic("_Use this player");
        choose.add_css_class("suggested-action");
        let parts = [text.upcast_ref::<gtk::Widget>(), list.upcast_ref(), about.upcast_ref()];
        let window = dialog(&self.app, "Media player", &parts, &[&cancel, &choose]);
        // With no player open the keyboard starts here, and a screen reader says the window's first line with it.
        cancel.update_relation(&[gtk::accessible::Relation::DescribedBy(&[text.upcast_ref()])]);
        let closing = window.clone();
        cancel.connect_clicked(move |_| closing.close());
        let (ui, closing) = (Rc::downgrade(self), window.clone());
        choose.connect_clicked(move |_| {
            let Some(ui) = ui.upgrade() else { return };
            let marked = ui.chooser.borrow().as_ref().and_then(|chooser| chooser.marked.borrow().clone());
            let Some((name, owner)) = marked else { return };
            let before = ui.players.borrow().turn();
            // One that closed just now is no longer in the list either, and the window stays for another choice.
            if !ui.players.borrow_mut().choose(&name, &owner) {
                ui.show_players();
                return;
            }
            if ui.players.borrow().turn() != before {
                ui.send(Event::PlayerChanged);
            }
            closing.close();
        });
        let ui = Rc::downgrade(self);
        window.connect_close_request(move |_| {
            if let Some(ui) = ui.upgrade() {
                ui.chooser.replace(None);
                ui.window_closed();
                ui.show_players();
            }
            glib::Propagation::Proceed
        });
        self.follow_size(&window);
        // The one in use is marked, so that the window also says which it is.
        let marked = match self.players.borrow().state() {
            State::Ready(player) => Some((player.name.clone(), player.owner.clone())),
            _ => None,
        };
        self.chooser.replace(Some(Chooser { window: window.clone(), text, list, choose, group, marked: RefCell::new(marked) }));
        self.show_players();
        window.present();
    }

    /// Brings the two windows that name players up to date.
    pub(super) fn show_players(self: &Rc<Self>) {
        if let Some(editor) = &*self.editor.borrow() {
            let line = self.media_line();
            // Players come and go while the window is open. A screen reader says what that changed here.
            if !editor.media.text().is_empty() && editor.media.text() != line {
                aloud::say(&editor.media, &line);
            }
            editor.media.set_label(&line);
        }
        let chooser = self.chooser.borrow();
        let Some(chooser) = chooser.as_ref() else { return };
        let players = self.players.borrow();
        let running = players.running();
        let text = match (players.state(), running.is_empty()) {
            (State::Missing { title, .. }, true) => {
                format!("{title} has closed, and no other media player is open. Open one, and it will be listed here.")
            }
            // The same program can be in the list again, so this doesn't say which one closed.
            (State::Missing { .. }, false) => {
                "The player that the media buttons were for has closed. Which one are they for now?".to_owned()
            }
            (_, true) if self.bus.borrow().is_none() => "PointSlate can't reach media players on this desktop.".to_owned(),
            (_, true) => "No media player is open. Open one, and it will be listed here.".to_owned(),
            (_, false) => "Which player are the media buttons for?".to_owned(),
        };
        // Players come and go while the window is open. A screen reader says what that changed in its first line.
        if !chooser.text.text().is_empty() && chooser.text.text() != text {
            aloud::say(&chooser.text, &text);
        }
        chooser.text.set_label(&text);
        // A player that closed isn't marked any more, and nothing else is in its place: not one that has its name now.
        let is = |player: &media::Player, (name, owner): &(String, String)| &player.name == name && &player.owner == owner;
        let marked = chooser.marked.borrow().clone().filter(|marked| running.iter().any(|player| is(player, marked)));
        chooser.marked.replace(marked.clone());
        while let Some(row) = chooser.list.first_child() {
            chooser.list.remove(&row);
        }
        for (player, label) in running.iter().zip(media::choices(running)) {
            let row = gtk::CheckButton::builder().label(label).group(&chooser.group).css_classes(["choice"]).build();
            row.set_active(marked.as_ref().is_some_and(|marked| is(player, marked)));
            let (ui, this) = (Rc::downgrade(self), (player.name.clone(), player.owner.clone()));
            row.connect_toggled(move |row| {
                if row.is_active()
                    && let Some(ui) = ui.upgrade()
                    && let Some(chooser) = &*ui.chooser.borrow()
                {
                    chooser.marked.replace(Some(this.clone()));
                    chooser.choose.set_sensitive(true);
                }
            });
            chooser.list.append(&row);
        }
        // Whether the keyboard can go to the list has changed with its rows.
        chooser.list.set_visible(!running.is_empty());
        stops_changed(&chooser.list);
        // The keyboard starts at the marked player, or at the first one: from there, the arrow keys and Space choose.
        // A list that changed under the keyboard gets it back the same way.
        let focus = gtk::prelude::GtkWindowExt::focus(&chooser.window);
        if focus.is_none_or(|focus| focus.root().is_none()) {
            let rows = std::iter::successors(chooser.list.first_child(), gtk::Widget::next_sibling);
            let rows: Vec<_> = rows.filter_map(|row| row.downcast::<gtk::CheckButton>().ok()).collect();
            if let Some(row) = rows.iter().find(|row| row.is_active()).or(rows.first()) {
                row.grab_focus();
            }
        }
        chooser.choose.set_sensitive(marked.is_some());
    }
}

#[cfg(test)]
mod tests {
    use pointslate_core::media::Player;

    use super::*;

    #[test]
    fn every_ending_says_whether_anything_was_sent() {
        let all = [
            Outcome::Sent,
            Outcome::Cannot,
            Outcome::Gone,
            Outcome::Silent,
            Outcome::Stopped,
            Outcome::Left,
            Outcome::Unanswered,
            Outcome::Refused,
            Outcome::Failed,
        ];
        for &command in Media::ALL {
            for outcome in all {
                let text = said(outcome, "Elisa", command);
                let nothing = matches!(outcome, Outcome::Cannot | Outcome::Gone | Outcome::Silent | Outcome::Stopped);
                assert_eq!(text.ends_with("Nothing was sent."), nothing, "{text}");
                assert_eq!(text.starts_with("Asked Elisa"), outcome == Outcome::Sent, "{text}");
                assert_eq!(text.contains("Elisa"), outcome != Outcome::Stopped, "{text}");
            }
        }
        assert_eq!(said(Outcome::Sent, "Elisa", Media::Next), "Asked Elisa for the next track.");
        assert_eq!(said(Outcome::Cannot, "Elisa", Media::Next), "Elisa can't go to the next track right now. Nothing was sent.");
        assert_eq!(said(Outcome::Left, "Elisa", Media::PlayPause), "Elisa closed before it answered. It may not have done it.");
    }

    #[test]
    fn without_a_player_nothing_is_sent_and_the_reason_is_given() {
        let elisa = Player::new("org.mpris.MediaPlayer2.elisa", ":1.7", "Elisa").expect("a player");
        assert_eq!(without(State::Ready(&elisa), true), (String::new(), false));
        assert_eq!(without(State::Nothing, true), (NO_PLAYER.to_owned(), false));
        assert_eq!(without(State::Nothing, false), (NO_BUS.to_owned(), false));
        assert_eq!(without(State::Choose, true), (CHOOSE.to_owned(), true));
        for others in [false, true] {
            let (why, choice) = without(State::Missing { title: "Elisa", others }, true);
            assert_eq!(why, "Elisa has closed. Open a player or choose a different one. Nothing was sent.");
            assert_eq!(choice, others);
        }
    }
}
