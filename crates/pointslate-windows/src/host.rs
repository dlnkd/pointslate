//! A window that is never shown. Windows tells it about the tray icon, the lock screen, sleep, and a second start.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gtk::glib;
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateBitmap, CreateDIBSection, DIB_RGB_COLORS, DeleteObject};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::RemoteDesktop::{NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification, WTSUnRegisterSessionNotification};
use windows::Win32::System::Threading::{CreateMutexW, GetCurrentProcessId};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_SETVERSION, NIN_SELECT, NOTIFYICON_VERSION_4, NOTIFYICONDATAW,
    Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

const CLASS: PCWSTR = w!("com.dlnkd.PointSlate.Host");
/// What the tray icon tells, and what a second start does. The numbers are PointSlate's own.
const ICON: u32 = WM_APP + 1;
const AGAIN: u32 = WM_APP + 2;
/// The icon was chosen with the keyboard. The bindings don't have it.
const NIN_KEYSELECT: u32 = WM_USER + 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Signal {
    /// The tray icon was clicked.
    Clicked,
    /// This entry of its menu was chosen.
    Chosen(u32),
    /// PointSlate was started again. The new copy has ended.
    Again,
    Locked(bool),
    /// The computer was asleep.
    Woke,
    /// The user changed something about how Windows looks.
    Look,
    /// A screen came, went or changed.
    Screens,
    /// Another window has the keyboard now, and perhaps another layout.
    Front,
}

/// A line of the menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Line,
    /// Its number, its words, and for one of several whether it is the one in use. "&" is before the letter to press.
    Item(u32, String, Option<bool>),
}

struct State {
    tell: Rc<dyn Fn(Signal)>,
    menu: RefCell<Vec<Entry>>,
    icon: Cell<HICON>,
    /// What Windows sends when the taskbar was started again, and every icon has to be put there once more.
    taskbar: u32,
    /// The window that the user last worked in: not one of PointSlate's, and not the taskbar.
    last: Cell<HWND>,
}

thread_local! {
    /// There is one for the whole program, on GTK's thread.
    static STATE: RefCell<Option<Rc<State>>> = const { RefCell::new(None) };
}

fn state() -> Option<Rc<State>> {
    STATE.with_borrow(Clone::clone)
}

/// Asks the copy that is running already, if there is one, to show itself. Returns false if this is the first.
pub fn is_second() -> bool {
    // SAFETY: names go in, and numbers come out. The mutex stays for as long as the program runs, which is its use.
    unsafe {
        let made = CreateMutexW(None, false, w!(r"Local\com.dlnkd.PointSlate"));
        if made.is_err() || GetLastError() != ERROR_ALREADY_EXISTS {
            return false;
        }
        // It may have been started a moment ago, and not have its window yet.
        for _ in 0..30 {
            if let Ok(window) = FindWindowW(CLASS, None) {
                let mut owner = 0;
                GetWindowThreadProcessId(window, Some(&mut owner));
                // The user started this copy, so it may let the other one come to the front.
                let _ = AllowSetForegroundWindow(owner);
                let _ = PostMessageW(Some(window), AGAIN, WPARAM(0), LPARAM(0));
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        true
    }
}

pub struct Host {
    window: HWND,
    hook: HWINEVENTHOOK,
}

impl Host {
    /// `tell` hears everything later, on GTK's main loop, when nothing else is under way.
    pub fn new(tell: impl Fn(Signal) + 'static) -> Result<Self, String> {
        let failed = |error: windows::core::Error| error.message();
        // SAFETY: what goes in is there for as long as the program runs. The two functions only use STATE.
        unsafe {
            let state = State {
                tell: Rc::new(tell),
                menu: RefCell::default(),
                icon: Cell::default(),
                taskbar: RegisterWindowMessageW(w!("TaskbarCreated")),
                last: Cell::default(),
            };
            STATE.set(Some(Rc::new(state)));
            let program = GetModuleHandleW(None).map_err(failed)?.into();
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(hear), hInstance: program, lpszClassName: CLASS, ..Default::default() });
            // An ordinary one, which is only never shown: others aren't told about the taskbar.
            let window = CreateWindowExW(WS_EX_TOOLWINDOW, CLASS, w!("PointSlate"), WS_POPUP, 0, 0, 0, 0, None, None, Some(program), None)
                .map_err(failed)?;
            let _ = WTSRegisterSessionNotification(window, NOTIFY_FOR_THIS_SESSION);
            let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
            let hook = SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(front_changed), 0, 0, flags);
            remember(GetForegroundWindow());
            Ok(Self { window, hook })
        }
    }

    /// Puts the icon into the tray. `points` has four bytes for each point: how solid it is, red, green and blue.
    pub fn show_icon(&self, size: i32, points: &[u8]) -> bool {
        let Some(state) = state() else { return false };
        if let Some(icon) = icon(size, points) {
            let old = state.icon.replace(icon);
            if !old.is_invalid() {
                // SAFETY: it was made below, and nothing has it any more.
                let _ = unsafe { DestroyIcon(old) };
            }
        }
        add_icon(self.window, &state)
    }

    pub fn set_menu(&self, entries: Vec<Entry>) {
        if let Some(state) = state() {
            state.menu.replace(entries);
        }
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        // SAFETY: all of it was made by `new`.
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &about_icon(self.window));
            let _ = UnhookWinEvent(self.hook);
            let _ = WTSUnRegisterSessionNotification(self.window);
            let _ = DestroyWindow(self.window);
        }
        STATE.take();
    }
}

/// How many points the tray's icons are wide.
pub fn icon_size() -> i32 {
    // SAFETY: only numbers go in and come out.
    unsafe { GetSystemMetrics(SM_CXSMICON) }.max(16)
}

/// Gives the keyboard back to the window that the user last worked in. A click on the tray took it from there, and the
/// next shortcut is meant for that window.
pub fn give_back() {
    if let Some(window) = state().map(|state| state.last.get()).filter(|window| !window.is_invalid()) {
        // SAFETY: a window that is gone is only refused.
        let _ = unsafe { SetForegroundWindow(window) };
    }
}

fn about_icon(window: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: window, uID: 1, ..Default::default() }
}

fn add_icon(window: HWND, state: &State) -> bool {
    let mut about = about_icon(window);
    about.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP;
    about.uCallbackMessage = ICON;
    about.hIcon = state.icon.get();
    for (to, from) in about.szTip.iter_mut().zip(crate::wide("PointSlate: click to show or hide the slate")) {
        *to = from;
    }
    about.Anonymous.uVersion = NOTIFYICON_VERSION_4;
    // SAFETY: the structure has its size in it.
    unsafe { Shell_NotifyIconW(NIM_ADD, &about).as_bool() && Shell_NotifyIconW(NIM_SETVERSION, &about).as_bool() }
}

fn icon(size: i32, points: &[u8]) -> Option<HICON> {
    if points.len() != usize::try_from(size * size * 4).ok()? {
        return None;
    }
    let header = BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: size,
        // From the top down.
        biHeight: -size,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB.0,
        ..Default::default()
    };
    // SAFETY: Windows makes room for as many points as the header says, and as many are written.
    unsafe {
        let mut room = std::ptr::null_mut();
        let color =
            CreateDIBSection(None, &BITMAPINFO { bmiHeader: header, ..Default::default() }, DIB_RGB_COLORS, &mut room, None, 0).ok()?;
        for (at, point) in points.as_chunks::<4>().0.iter().enumerate() {
            let &[solid, red, green, blue] = point;
            room.cast::<[u8; 4]>().add(at).write([blue, green, red, solid]);
        }
        // Not used where every point says how solid it is, but it has to be there.
        let mask = CreateBitmap(size, size, 1, 1, None);
        let icon = CreateIconIndirect(&ICONINFO { fIcon: true.into(), xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color }).ok();
        let _ = DeleteObject(color.into());
        let _ = DeleteObject(mask.into());
        icon
    }
}

/// Shows the menu, and waits until the user has chosen or closed it.
fn open_menu(window: HWND, state: &State, at: POINT) {
    let entries = state.menu.borrow().clone();
    // SAFETY: the menu is made and taken away here, and the texts are there until it has them.
    let chosen = unsafe {
        let Ok(menu) = CreatePopupMenu() else { return };
        for entry in &entries {
            match entry {
                Entry::Line => drop(AppendMenuW(menu, MF_SEPARATOR, 0, None)),
                Entry::Item(number, label, _) => {
                    let label = crate::wide(label);
                    let _ = AppendMenuW(menu, MF_STRING, *number as usize, PCWSTR(label.as_ptr()));
                }
            }
        }
        let group =
            || entries.iter().filter_map(|entry| if let Entry::Item(number, _, Some(on)) = entry { Some((*number, *on)) } else { None });
        if let (Some(first), Some(last), Some(active)) = (group().next(), group().next_back(), group().find(|(_, on)| *on)) {
            let _ = CheckMenuRadioItem(menu, first.0, last.0, active.0, MF_BYCOMMAND.0);
        }
        // Without the keyboard, the menu wouldn't close when the user clicks somewhere else.
        let _ = SetForegroundWindow(window);
        let chosen = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, at.x, at.y, None, window, None);
        let _ = PostMessageW(Some(window), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
        chosen.0
    };
    match u32::try_from(chosen) {
        Ok(number) if number != 0 => tell(state, Signal::Chosen(number)),
        _ => give_back(),
    }
}

fn tell(state: &State, signal: Signal) {
    let tell = state.tell.clone();
    glib::idle_add_local_once(move || tell(signal));
}

unsafe extern "system" fn hear(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if let Some(state) = state() {
        match message {
            ICON => match (l.0 & 0xffff) as u32 {
                NIN_SELECT | NIN_KEYSELECT => tell(&state, Signal::Clicked),
                WM_CONTEXTMENU => {
                    let at = POINT { x: i32::from(w.0 as u16 as i16), y: i32::from((w.0 >> 16) as u16 as i16) };
                    open_menu(window, &state, at);
                }
                _ => {}
            },
            AGAIN => tell(&state, Signal::Again),
            WM_WTSSESSION_CHANGE if w.0 as u32 == WTS_SESSION_LOCK => tell(&state, Signal::Locked(true)),
            WM_WTSSESSION_CHANGE if w.0 as u32 == WTS_SESSION_UNLOCK => tell(&state, Signal::Locked(false)),
            WM_POWERBROADCAST if w.0 as u32 == PBT_APMRESUMEAUTOMATIC => tell(&state, Signal::Woke),
            WM_SETTINGCHANGE => tell(&state, Signal::Look),
            WM_DISPLAYCHANGE | WM_DPICHANGED => tell(&state, Signal::Screens),
            _ if message == state.taskbar => drop(add_icon(window, &state)),
            _ => {}
        }
    }
    // SAFETY: this is what Windows called this function with.
    unsafe { DefWindowProcW(window, message, w, l) }
}

unsafe extern "system" fn front_changed(_: HWINEVENTHOOK, _: u32, window: HWND, _: i32, _: i32, _: u32, _: u32) {
    remember(window);
    if let Some(state) = state() {
        tell(&state, Signal::Front);
    }
}

/// Takes note of the window that the user works in now, unless it belongs to the desktop itself or to PointSlate.
fn remember(window: HWND) {
    let Some(state) = state() else { return };
    let mut name = [0; 64];
    let mut owner = 0;
    // SAFETY: Windows is told how much room there is.
    let ours = unsafe {
        GetClassNameW(window, &mut name);
        GetWindowThreadProcessId(window, Some(&mut owner));
        owner == GetCurrentProcessId()
    };
    let desktop = [
        "Shell_TrayWnd",
        "Shell_SecondaryTrayWnd",
        "NotifyIconOverflowWindow",
        "TopLevelWindowForOverflowXamlIsland",
        "XamlExplorerHostIslandWindow",
    ];
    if !window.is_invalid() && !ours && !desktop.contains(&crate::narrow(&name).as_str()) {
        state.last.set(window);
    }
}

const WTS_SESSION_LOCK: u32 = 7;
const WTS_SESSION_UNLOCK: u32 = 8;
