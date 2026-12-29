//! Sends shortcuts through the desktop's RemoteDesktop portal, with the user's permission.
//!
//! The portal opens an EI connection, which offers a virtual keyboard. Only keyboard access is asked for, and it isn't
//! remembered: it ends with the session. Everything here runs on GTK's main loop and never blocks it.
//!
//! GTK's main loop also watches the EI connection itself. reis can do that with async-io, but 2.7.0 of that sometimes
//! ignored that data had arrived, and spun. The panel then didn't know that Alt was held, and sent a shortcut anyway.

use std::cell::RefCell;
use std::fmt;
use std::fs::File;
use std::future::Future;
use std::net::Shutdown;
use std::os::fd::{AsRawFd, RawFd};
use std::os::unix::fs::FileExt;
use std::os::unix::net::UnixStream;
use std::pin::Pin;
use std::rc::Rc;
use std::time::Duration;

use ashpd::WindowIdentifier;
use ashpd::desktop::remote_desktop::{DeviceType, RemoteDesktop, SelectDevicesOptions};
use ashpd::desktop::{PersistMode, ResponseError, Session};
use futures_util::future::{Either, select};
use futures_util::{StreamExt, pin_mut};
use gtk::glib;
use pointslate_core::panel::Job;
use pointslate_core::profile::Chord;
use reis::PendingRequestResult;
use reis::ei::{self, handshake::ContextType, keyboard::KeyState};
use reis::event::{Connection, Device, DeviceCapability, EiEvent, EiEventConverter};
use reis::handshake::EiHandshaker;
use xkbcommon::xkb;

use crate::chord::{self, Keys, Problem};
use crate::modifiers::Modifiers;
use crate::strike::{self, strike};

/// Why there is no keyboard access.
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The user said no, or closed the dialog.
    Denied,
    /// The desktop has nothing that gives apps keyboard access.
    Unsupported,
    /// Something went wrong.
    Failed(String),
}

/// What happened, and what the user can do about it.
impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Denied => f.write_str("Keyboard access is off. To use the shortcuts, try again and allow it when your desktop asks."),
            Self::Unsupported => f.write_str(
                "Your desktop doesn't offer keyboard access to apps. On KDE Plasma 6, that comes with the package \
                 xdg-desktop-portal-kde. Make sure that it is installed and up to date, log out and in again, and then try again.",
            ),
            Self::Failed(why) => {
                write!(f, "Keyboard access didn't work. Try again. If that doesn't help, log out and in first.\n\nThe problem was: {why}")
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Everything was handed over. [`Notice::Done`] follows when the desktop has taken it in.
    Sending,
    /// Nothing was sent.
    Unavailable(String),
    /// Sending failed part of the way.
    Uncertain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    /// The desktop stopped taking keys for now.
    Stalled,
    /// The layout in use changed, or the user's list of layouts.
    LayoutChanged,
    /// The desktop has everything that belongs to this action. What the app made of it isn't known.
    Done(Job),
    /// Access has ended.
    Lost,
}

/// Finishes when the portal session ends, or if that can't be followed.
type Closed = Pin<Box<dyn Future<Output = ()>>>;

/// What the desktop has told us about its virtual keyboard.
#[derive(Default)]
struct State {
    device: Option<Device>,
    keymap: Option<xkb::Keymap>,
    /// The device takes keys now.
    resumed: bool,
    keys: Keys,
    /// The desktop has reported modifiers or the layout on this connection, so it will do so again. Plasma 6.6 never
    /// does, and 6.8 does.
    reports: bool,
    /// It was tested whether the desktop reports them.
    tested: bool,
    /// Counts the times that the device was resumed, as the protocol asks for.
    sequence: u32,
}

/// The EI connection, and what is known from it.
struct Link {
    context: ei::Context,
    converter: EiEventConverter,
    state: State,
    /// Actions that the desktop has confirmed since the last read.
    done: Rc<RefCell<Vec<Job>>>,
}

/// A keyboard on the way to the desktop.
struct Wire<'a> {
    connection: &'a Connection,
    device: &'a Device,
    keyboard: ei::Keyboard,
}

impl strike::Keys for Wire<'_> {
    fn change(&mut self, key: u32, down: bool) -> Result<(), ()> {
        self.keyboard.key(key, if down { KeyState::Press } else { KeyState::Released });
        // Each change needs a frame of its own: a press and release in the same one cancel out.
        self.device.device().frame(self.connection.serial(), glib::monotonic_time() as u64);
        self.connection.flush().map_err(|_| ())
    }
}

pub struct Keyboard {
    session: Rc<Session<RemoteDesktop>>,
    /// The same connection as the link's, to cut it at once.
    socket: UnixStream,
    link: RefCell<Link>,
    /// The other way to learn about modifiers.
    modifiers: RefCell<Option<Modifiers>>,
    /// What the panel hasn't heard yet.
    notices: RefCell<Vec<Notice>>,
}

/// How long the desktop may take to offer a keyboard after the user has agreed.
const PATIENCE: Duration = Duration::from_secs(5);

fn failed(error: impl std::fmt::Display) -> Refusal {
    Refusal::Failed(error.to_string())
}

fn portal_error(error: ashpd::Error) -> Refusal {
    match error {
        ashpd::Error::Response(ResponseError::Cancelled) => Refusal::Denied,
        error => failed(error),
    }
}

/// For a user who doesn't want to be asked again at the next start.
#[derive(Clone, Copy)]
pub struct Remember<'a> {
    /// What the desktop gave the last time. If it still counts, the desktop doesn't ask.
    pub token: Option<&'a str>,
    /// Told what it gives this time. None if it won't remember.
    pub keep: &'a dyn Fn(Option<&str>),
}

impl Keyboard {
    /// Asks the user for keyboard access, and waits until a keyboard is ready. Returns it with what [`Self::watch`]
    /// needs. Without `remember`, the permission ends with PointSlate.
    pub async fn open(parent: Option<WindowIdentifier>, remember: Option<Remember<'_>>) -> Result<(Self, Closed), Refusal> {
        let portal = Self::portal().await?;
        let session = Rc::new(portal.create_session(Default::default()).await.map_err(portal_error)?);
        match Self::connect(&portal, &session, parent, remember).await {
            Ok((link, socket, closed)) => {
                let modifiers = RefCell::new(Modifiers::connect());
                Ok((Self { session, socket, link: RefCell::new(link), modifiers, notices: RefCell::default() }, closed))
            }
            Err(refusal) => {
                // It may be closed already, for example because the user said no.
                let _ = session.close().await;
                Err(refusal)
            }
        }
    }

    /// Whether this desktop can give keyboard access. It asks the user nothing, and no access comes of it.
    pub async fn support() -> Result<(), Refusal> {
        Self::portal().await.map(|_| ())
    }

    /// The portal, if it can give access to a keyboard in the way that is used here. Asking what it has is what shows
    /// whether the desktop has this portal at all.
    async fn portal() -> Result<RemoteDesktop, Refusal> {
        /// The first version of the portal that hands out a connection for sending keys.
        const NEEDED: u32 = 2;
        let found = async {
            let portal = RemoteDesktop::new().await?;
            let devices = portal.available_device_types().await?;
            let version = portal.get_property::<u32>("version").await.unwrap_or(0);
            Ok::<_, ashpd::Error>((portal, devices, version))
        };
        match found.await {
            Ok((portal, devices, version)) if devices.contains(DeviceType::KEYBOARD) && version >= NEEDED => Ok(portal),
            answer => {
                println!("no portal for the keyboard: {:?}", answer.map(|(_, devices, version)| (devices, version)));
                Err(Refusal::Unsupported)
            }
        }
    }

    async fn connect(
        portal: &RemoteDesktop,
        session: &Rc<Session<RemoteDesktop>>,
        parent: Option<WindowIdentifier>,
        remember: Option<Remember<'_>>,
    ) -> Result<(Link, UnixStream, Closed), Refusal> {
        let persist = if remember.is_some() { PersistMode::ExplicitlyRevoked } else { PersistMode::DoNot };
        let devices = SelectDevicesOptions::default()
            .set_devices(DeviceType::KEYBOARD)
            .set_persist_mode(persist)
            .set_restore_token(remember.and_then(|remember| remember.token));
        portal.select_devices(session, devices).await.and_then(|request| request.response()).map_err(portal_error)?;
        let ending = session.clone();
        let mut closed: Closed = Box::pin(async move {
            if let Ok(mut signals) = ending.receive_closed().await {
                signals.next().await;
            }
        });
        // This shows the desktop's dialog.
        let start = portal.start(session, parent.as_ref(), Default::default());
        pin_mut!(start);
        let granted = match select(start, &mut closed).await {
            Either::Left((answer, _)) => answer.and_then(|request| request.response()).map_err(portal_error)?,
            Either::Right(_) => return Err(Refusal::Denied),
        };
        println!("granted: {:?}", granted.devices());
        if !granted.devices().contains(DeviceType::KEYBOARD) {
            return Err(Refusal::Denied);
        }
        // Before anything else can go wrong: the old token is used up.
        if let Some(remember) = remember {
            (remember.keep)(granted.restore_token());
        }

        let socket = portal.connect_to_eis(session, Default::default()).await.map_err(portal_error)?;
        let socket = UnixStream::from(socket);
        let context = ei::Context::new(socket.try_clone().map_err(failed)?).map_err(failed)?;
        match glib::future_with_timeout(PATIENCE, Link::open(context)).await {
            Ok(link) => Ok((link?, socket, closed)),
            Err(_) => Err(failed("The desktop didn't offer a keyboard.")),
        }
    }

    /// Follows the connection until access ends.
    pub async fn watch(&self, mut closed: Closed, notify: impl Fn(Notice)) {
        let fd = self.link.borrow().context.as_raw_fd();
        loop {
            let data = readable(fd);
            pin_mut!(data);
            let open = matches!(select(data, &mut closed).await, Either::Left(_)) && self.read();
            for notice in self.take_notices() {
                notify(notice);
            }
            if !open {
                break;
            }
        }
        self.close().await;
        notify(Notice::Lost);
    }

    /// Takes in everything that the desktop has said so far. Returns false once the connection has ended.
    fn read(&self) -> bool {
        self.link.borrow_mut().read(&mut self.notices.borrow_mut())
    }

    /// What the panel should know about, since the last call.
    pub fn take_notices(&self) -> Vec<Notice> {
        self.notices.take()
    }

    /// Ends the connection at once. reis keeps what it couldn't send and would send it later, which must not happen.
    /// The desktop releases any key that is still down.
    pub fn hang_up(&self) {
        let _ = self.socket.shutdown(Shutdown::Both);
    }

    /// Gives the access back. [`Self::watch`] ends soon after.
    pub async fn close(&self) {
        self.hang_up();
        // It may have ended already.
        let _ = self.session.close().await;
    }

    /// Tells which layout is in use and whether a modifier is held, if the desktop hasn't said so itself. It only
    /// reports changes, so this is needed when access begins. `names` are all the layouts that `group` counts through.
    pub fn hint(&self, group: u32, names: &[String], held: bool) {
        let state = &mut self.link.borrow_mut().state;
        let ours: Vec<_> = state.keymap.iter().flat_map(|keymap| keymap.layouts().map(str::to_owned).collect::<Vec<_>>()).collect();
        if state.keys.group.is_none() && ours == names && (group as usize) < names.len() {
            // Any bits will do: the desktop tells the real ones when the key comes up.
            state.keys = Keys { group: Some(group), held: if held { u32::MAX } else { 0 }, ..state.keys };
        }
    }

    /// Finds out whether the desktop reports which layout is in use, by pressing and releasing Shift. Only call this
    /// while a window of PointSlate has the keyboard: that is where the key goes.
    pub async fn test_reports(&self) {
        let shift = {
            let Link { state, .. } = &*self.link.borrow();
            let Some(keymap) = &state.keymap else { return };
            // With one layout there is nothing to find out.
            if state.reports || state.keys.held != 0 || keymap.num_layouts() < 2 {
                return;
            }
            chord::shift(keymap)
        };
        let Some(shift) = shift else { return };
        // With sticky keys, Shift stays on after the first time, is locked by the second, and comes off with the third.
        for _ in 0..3 {
            if !self.press_alone(shift) || !self.read_for(Duration::from_millis(200)).await {
                return;
            }
            let on = self.modifiers.borrow_mut().as_mut().and_then(Modifiers::any_on);
            if on != Some(true) {
                break;
            }
        }
        self.link.borrow_mut().state.tested = true;
    }

    /// Whether that showed that the desktop doesn't report the layout.
    pub fn is_silent(&self) -> bool {
        let state = &self.link.borrow().state;
        state.tested && !state.reports
    }

    /// The same, known from an earlier start.
    pub fn known_silent(&self) {
        self.link.borrow_mut().state.tested = true;
    }

    fn press_alone(&self, key: u32) -> bool {
        let Link { state, converter, .. } = &*self.link.borrow();
        let Some(device) = state.device.as_ref().filter(|_| state.resumed) else { return false };
        let Some(keyboard) = device.interface::<ei::Keyboard>() else { return false };
        let done = strike(&[key], &mut Wire { connection: converter.connection(), device, keyboard }).is_ok();
        if !done {
            self.hang_up();
        }
        done
    }

    /// Takes in what the desktop says until it has reported a modifier, or for this long. Returns false if the
    /// connection ended.
    async fn read_for(&self, time: Duration) -> bool {
        let fd = self.link.borrow().context.as_raw_fd();
        let reported = async {
            while !self.link.borrow().state.reports {
                readable(fd).await;
                if !self.read() {
                    return false;
                }
            }
            true
        };
        glib::future_with_timeout(time, reported).await.unwrap_or(true)
    }

    /// Why this shortcut can't be typed on the layout in use, if that is so. Held keys don't count here.
    pub fn layout_problem(&self, chord: Chord) -> Option<Problem> {
        let state = &self.link.borrow().state;
        state.find(chord, Keys { held: 0, locked: 0, ..state.keys })?.err()
    }

    /// Presses and releases the shortcut's keys, once. There may be notices afterwards.
    pub fn send(&self, chord: Chord, job: Job) -> Outcome {
        // A click can overtake the news that a key went down just before it, so hear that first.
        if !self.read() {
            return Outcome::Unavailable("Keyboard access has ended".to_owned());
        }
        let Link { state, converter, done, .. } = &mut *self.link.borrow_mut();
        let connection = converter.connection().clone();
        let (Some(device), Some(found), true) = (&state.device, state.find(chord, state.keys), state.resumed) else {
            return Outcome::Unavailable("Your desktop isn't taking keys now".to_owned());
        };
        let keys = match found {
            Ok(keys) => keys,
            Err(problem) => return Outcome::Unavailable(problem.to_string()),
        };
        match self.modifiers.borrow_mut().as_mut().and_then(Modifiers::any_on) {
            Some(true) => return Outcome::Unavailable(Problem::Modifiers.to_string()),
            Some(false) => {}
            None if state.reports => {}
            None => return Outcome::Unavailable("Your desktop doesn't say whether a key like Alt is held".to_owned()),
        }
        let Some(keyboard) = device.interface::<ei::Keyboard>() else {
            return Outcome::Unavailable("Your desktop isn't taking keys now".to_owned());
        };
        if strike(&keys, &mut Wire { connection: &connection, device, keyboard }).is_err() {
            self.hang_up();
            return Outcome::Uncertain;
        }
        // The desktop answers this after it has handled everything before it.
        let answer = connection.connection().sync(1);
        let done = done.clone();
        converter.add_callback_handler(answer, move |_| done.borrow_mut().push(job));
        if connection.flush().is_err() {
            self.hang_up();
            return Outcome::Uncertain;
        }
        Outcome::Sending
    }
}

impl Link {
    /// Introduces PointSlate to the desktop, and waits until there is a keyboard that takes keys.
    async fn open(context: ei::Context) -> Result<Self, Refusal> {
        let mut handshaker = EiHandshaker::new("PointSlate", ContextType::Sender);
        let response = 'handshake: loop {
            while let Some(event) = context.pending_event() {
                let PendingRequestResult::Request(event) = event else { return Err(failed("The desktop sent something unexpected.")) };
                if let Some(response) = handshaker.handle_event(event).map_err(|error| failed(format!("{error:?}")))? {
                    break 'handshake response;
                }
            }
            readable(context.as_raw_fd()).await;
            context.read().map_err(failed)?;
        };
        let converter = EiEventConverter::new(&context, response);
        let mut link = Self { context, converter, state: State::default(), done: Rc::default() };
        loop {
            // There may be events already that arrived with the end of the handshake, so read before waiting.
            if !link.read(&mut Vec::new()) {
                return Err(failed("The desktop closed the connection."));
            }
            if link.state.resumed && link.state.keymap.is_some() {
                return Ok(link);
            }
            readable(link.context.as_raw_fd()).await;
        }
    }

    /// Takes in everything that has arrived, without waiting. Returns false once the connection has ended.
    fn read(&mut self, notices: &mut Vec<Notice>) -> bool {
        if self.context.read().is_err() {
            return false;
        }
        while let Some(event) = self.context.pending_event() {
            let fine = match event {
                PendingRequestResult::Request(event) => self.converter.handle_event(event).is_ok(),
                // Something about an object that is gone already.
                PendingRequestResult::InvalidObject(_) => true,
                PendingRequestResult::ParseError(_) => false,
            };
            if !fine {
                return false;
            }
            while let Some(event) = self.converter.next_event() {
                if matches!(event, EiEvent::Disconnected(_)) {
                    return false;
                }
                notices.extend(self.state.handle(self.converter.connection(), event));
            }
        }
        notices.extend(self.done.borrow_mut().drain(..).map(Notice::Done));
        // Answers to the desktop, if any. If this fails, the next read fails too.
        let _ = self.converter.connection().flush();
        true
    }
}

/// Waits until there is something to read, or the other side has closed the connection.
async fn readable(fd: RawFd) {
    let condition = glib::IOCondition::IN | glib::IOCondition::HUP | glib::IOCondition::ERR;
    glib::SourceFuture::new(move |done| {
        let mut done = Some(done);
        glib_unix::fd_source_new(fd, condition, None, glib::Priority::DEFAULT, move |_, _| {
            if let Some(done) = done.take() {
                let _ = done.send(());
            }
            glib::ControlFlow::Break
        })
    })
    .await;
}

impl State {
    /// The keys of a shortcut, or why there are none. None means that there is no keyboard.
    fn find(&self, chord: Chord, keys: Keys) -> Option<Result<Vec<u32>, Problem>> {
        // A layout that was once right is no good if the desktop wouldn't tell about a change.
        let group = keys.group.filter(|_| self.reports);
        // Nor is a key that was held when access was given: it may have been let go since. KWin is asked before anything is
        // sent, see `send`.
        let held = if self.reports { keys.held } else { 0 };
        Some(chord::keys(chord, self.keymap.as_ref()?, Keys { group, held, ..keys }).map_err(|problem| match problem {
            Problem::UnknownLayout if self.tested && !self.reports => Problem::UnreportedLayout,
            problem => problem,
        }))
    }

    /// Takes note of an event, and returns what the panel should know about it.
    fn handle(&mut self, connection: &Connection, event: EiEvent) -> Option<Notice> {
        let mut notice = None;
        match event {
            EiEvent::SeatAdded(event) => event.seat.bind_capabilities(DeviceCapability::Keyboard.into()),
            EiEvent::DeviceAdded(event) if self.device.is_none() && event.device.has_capability(DeviceCapability::Keyboard) => {
                self.keymap = event.device.keymap().and_then(read_keymap);
                self.device = Some(event.device);
                notice = Some(Notice::LayoutChanged);
            }
            EiEvent::DeviceResumed(event) if self.device.as_ref() == Some(&event.device) => {
                self.sequence += 1;
                event.device.device().start_emulating(connection.serial(), self.sequence);
                self.resumed = true;
            }
            EiEvent::DevicePaused(event) if self.device.as_ref() == Some(&event.device) => {
                self.resumed = false;
                notice = Some(Notice::Stalled);
            }
            // KWin does this when the user's list of layouts changes, and adds a new one right after.
            EiEvent::DeviceRemoved(event) if self.device.as_ref() == Some(&event.device) => {
                let Self { sequence, reports, tested, .. } = *self;
                *self = Self { sequence, reports, tested, ..Self::default() };
                notice = Some(Notice::Stalled);
            }
            EiEvent::KeyboardModifiers(event) if self.device.as_ref() == Some(&event.device) => {
                // The first report also ends the doubt about the layout.
                if self.keys.group != Some(event.group) || !self.reports {
                    notice = Some(Notice::LayoutChanged);
                }
                self.reports = true;
                self.keys = Keys { group: Some(event.group), held: event.depressed | event.latched, locked: event.locked };
            }
            _ => {}
        }
        notice
    }
}

fn read_keymap(source: &reis::event::Keymap) -> Option<xkb::Keymap> {
    if source.type_ != ei::keyboard::KeymapType::Xkb {
        return None;
    }
    let mut text = vec![0; source.size as usize];
    File::from(source.fd.try_clone().ok()?).read_exact_at(&mut text, 0).ok()?;
    let text = String::from_utf8(text).ok()?;
    let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
    let text = text.trim_end_matches('\0').to_owned();
    xkb::Keymap::new_from_string(&context, text, xkb::KEYMAP_FORMAT_TEXT_V1, xkb::KEYMAP_COMPILE_NO_FLAGS)
}
