//! Sends shortcuts through the desktop's RemoteDesktop portal, with the user's permission.
//!
//! The portal opens an EI connection, which offers a virtual keyboard. Only keyboard access is asked for, and it isn't
//! remembered: it ends with the session. Everything here runs on GTK's main loop and never blocks it.

use std::cell::RefCell;
use std::fs::File;
use std::future::Future;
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
use reis::async_io::EiConvertEventStream;
use reis::ei::{self, handshake::ContextType, keyboard::KeyState};
use reis::event::{Connection, Device, DeviceCapability, EiEvent};
use xkbcommon::xkb;

use crate::chord::{Chord, Keys, Problem};

/// Why there is no keyboard access.
#[derive(Debug)]
pub enum Refusal {
    /// The user said no, or closed the dialog.
    Denied,
    /// The desktop can't do it, or something failed.
    Failed(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Everything was handed to the desktop. What the app made of it isn't known.
    Sent,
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
    /// Counts the times that the device was resumed, as the protocol asks for.
    sequence: u32,
}

pub struct Keyboard {
    session: Rc<Session<RemoteDesktop>>,
    connection: Connection,
    state: RefCell<State>,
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

impl Keyboard {
    /// Asks the user for keyboard access, and waits until a keyboard is ready. Returns it with the streams that
    /// [`Self::watch`] needs.
    pub async fn open(parent: Option<WindowIdentifier>) -> Result<(Self, Events), Refusal> {
        let portal = RemoteDesktop::new().await.map_err(portal_error)?;
        if !portal.available_device_types().await.map_err(portal_error)?.contains(DeviceType::KEYBOARD) {
            return Err(failed("This desktop doesn't offer keyboard access."));
        }
        let session = Rc::new(portal.create_session(Default::default()).await.map_err(portal_error)?);
        match Self::connect(&portal, &session, parent).await {
            Ok((connection, state, events)) => Ok((Self { session, connection, state: RefCell::new(state) }, events)),
            Err(refusal) => {
                // It may be closed already, for example because the user said no.
                let _ = session.close().await;
                Err(refusal)
            }
        }
    }

    async fn connect(
        portal: &RemoteDesktop,
        session: &Rc<Session<RemoteDesktop>>,
        parent: Option<WindowIdentifier>,
    ) -> Result<(Connection, State, Events), Refusal> {
        let devices = SelectDevicesOptions::default().set_devices(DeviceType::KEYBOARD).set_persist_mode(PersistMode::DoNot);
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

        let socket = portal.connect_to_eis(session, Default::default()).await.map_err(portal_error)?;
        let context = ei::Context::new(UnixStream::from(socket)).map_err(failed)?;
        let (connection, input) = context.handshake_async_io("PointSlate", ContextType::Sender).await.map_err(failed)?;
        let mut events = Events { input, closed };
        let mut state = State::default();
        let ready = async {
            while !(state.resumed && state.keymap.is_some()) {
                match events.next().await {
                    Some(event) => state.handle(&connection, event),
                    None => return Err(failed("The desktop closed the connection.")),
                };
            }
            Ok(())
        };
        match glib::future_with_timeout(PATIENCE, ready).await {
            Ok(result) => result?,
            Err(_) => return Err(failed("The desktop didn't offer a keyboard.")),
        }
        Ok((connection, state, events))
    }

    /// Follows the connection until access ends.
    pub async fn watch(&self, mut events: Events, notify: impl Fn(Notice)) {
        while let Some(event) = events.next().await {
            let news = self.state.borrow_mut().handle(&self.connection, event);
            if let Some(notice) = news {
                notify(notice);
            }
        }
        self.close().await;
        notify(Notice::Lost);
    }

    /// Gives the access back. [`Self::watch`] ends soon after.
    pub async fn close(&self) {
        // It may have ended already.
        let _ = self.session.close().await;
    }

    /// Tells which layout is in use, if the desktop hasn't said so itself. It only reports changes, so this is needed
    /// when access begins. `names` are all the layouts that the hint counts through.
    pub fn hint_layout(&self, group: u32, names: &[String]) {
        let mut state = self.state.borrow_mut();
        let ours: Vec<_> = state.keymap.iter().flat_map(|keymap| keymap.layouts().map(str::to_owned).collect::<Vec<_>>()).collect();
        if state.keys.group.is_none() && ours == names && (group as usize) < names.len() {
            state.keys.group = Some(group);
        }
    }

    /// Why this shortcut can't be typed on the layout in use, if that is so. Held keys don't count here.
    pub fn layout_problem(&self, chord: Chord) -> Option<Problem> {
        let state = self.state.borrow();
        let keys = Keys { group: state.keys.group, ..Keys::default() };
        chord.keys(state.keymap.as_ref()?, keys).err()
    }

    /// Presses and releases the shortcut's keys, once.
    pub fn send(&self, chord: Chord) -> Outcome {
        let state = self.state.borrow();
        let (Some(device), Some(keymap), true) = (&state.device, &state.keymap, state.resumed) else {
            return Outcome::Unavailable("Your desktop isn't taking keys now".to_owned());
        };
        let keys = match chord.keys(keymap, state.keys) {
            Ok(keys) => keys,
            Err(problem) => return Outcome::Unavailable(problem.to_string()),
        };
        let Some(keyboard) = device.interface::<ei::Keyboard>() else {
            return Outcome::Unavailable("Your desktop isn't taking keys now".to_owned());
        };
        let presses = keys.iter().map(|&key| (key, KeyState::Press));
        let releases = keys.iter().rev().map(|&key| (key, KeyState::Released));
        for (key, change) in presses.chain(releases) {
            keyboard.key(key, change);
            // Each step needs a frame of its own: a press and release in the same one cancel out.
            device.device().frame(self.connection.serial(), glib::monotonic_time() as u64);
        }
        match self.connection.flush() {
            Ok(()) => Outcome::Sent,
            Err(_) => Outcome::Uncertain,
        }
    }
}

impl State {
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
                *self = Self { sequence: self.sequence, ..Self::default() };
                notice = Some(Notice::Stalled);
            }
            EiEvent::KeyboardModifiers(event) if self.device.as_ref() == Some(&event.device) => {
                if self.keys.group != Some(event.group) {
                    notice = Some(Notice::LayoutChanged);
                }
                self.keys = Keys { group: Some(event.group), held: event.depressed | event.latched, locked: event.locked };
            }
            _ => {}
        }
        // If this fails, the next read of the connection fails too, and ends it.
        let _ = connection.flush();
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

/// The keyboard's events, until the connection or the portal session ends.
pub struct Events {
    input: EiConvertEventStream,
    closed: Closed,
}

impl Events {
    async fn next(&mut self) -> Option<EiEvent> {
        match select(self.input.next(), &mut self.closed).await {
            Either::Left((Some(Ok(EiEvent::Disconnected(_))), _)) => None,
            Either::Left((Some(Ok(event)), _)) => Some(event),
            Either::Left(_) | Either::Right(_) => None,
        }
    }
}
