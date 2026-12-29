//! Presses keys for the window that has the keyboard.

use std::cell::RefCell;
use std::rc::Rc;

use windows::Win32::Foundation::{CloseHandle, HANDLE, LPARAM, LRESULT, WPARAM};
use windows::Win32::Security::{
    GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation, TOKEN_MANDATORY_LABEL, TOKEN_QUERY, TokenIntegrityLevel,
};
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentProcessId, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetForegroundWindow, GetWindowThreadProcessId, HC_ACTION, HHOOK, KBDLLHOOKSTRUCT, LLKHF_UP, SetWindowsHookExW,
    UnhookWindowsHookEx, WH_KEYBOARD_LL,
};

/// A key by its number in Windows, which most programs know a shortcut by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Code(u16);

macro_rules! codes { ($($name:ident = $key:ident),+ $(,)?) => { impl Code { $(pub const $name: Self = Self($key.0);)+ } } }
codes! {
    WIN = VK_LWIN, CTRL = VK_CONTROL, ALT = VK_MENU, SHIFT = VK_SHIFT, TAB = VK_TAB, ENTER = VK_RETURN, ESCAPE = VK_ESCAPE, SPACE = VK_SPACE,
    BACKSPACE = VK_BACK, DELETE = VK_DELETE, INSERT = VK_INSERT, HOME = VK_HOME, END = VK_END, PAGE_UP = VK_PRIOR, PAGE_DOWN = VK_NEXT,
    UP = VK_UP, DOWN = VK_DOWN, LEFT = VK_LEFT, RIGHT = VK_RIGHT, MENU = VK_APPS, PRINT = VK_SNAPSHOT, PAUSE = VK_PAUSE,
}

impl Code {
    /// F1 to F12.
    pub const fn function(number: u16) -> Self {
        Self(VK_F1.0 + number - 1)
    }

    /// The key of a letter from A to Z or a digit. Every layout has these, also one for Greek or Russian, where the
    /// letters are on the keys that have them on a US keyboard, and a French one, where the digits need Shift: shortcuts
    /// go by these numbers.
    pub const fn of(sign: char) -> Option<Self> {
        if sign.is_ascii_alphanumeric() { Some(Self(sign.to_ascii_uppercase() as u16)) } else { None }
    }

    /// The key that an event of GTK's is about.
    pub fn from_event(keycode: u32) -> Self {
        Self(keycode as u16)
    }

    /// Its number, as [`Self::from_event`] takes it.
    pub fn number(self) -> u32 {
        self.0.into()
    }

    /// What is on the key without any modifier: the letters and digits as [`Self::of`] has them.
    pub fn sign(self, layout: Layout) -> Option<char> {
        // The number pad has digits of its own.
        let number = if (VK_NUMPAD0.0..=VK_NUMPAD9.0).contains(&self.0) { self.0 - VK_NUMPAD0.0 + u16::from(b'0') } else { self.0 };
        if let Some(sign) = u8::try_from(number).ok().map(char::from).filter(|sign| sign.is_ascii_digit() || sign.is_ascii_uppercase()) {
            return Some(sign);
        }
        // SAFETY: only numbers go in and come out.
        let sign = unsafe { MapVirtualKeyExW(self.0.into(), MAPVK_VK_TO_CHAR, Some(layout.0)) };
        // The highest bit is there for an accent that waits for the next key.
        if sign >> 31 == 1 { None } else { char::from_u32(sign & 0xffff).filter(|sign| !sign.is_control()) }
    }

    fn is_modifier(self) -> bool {
        let keys = [
            VK_SHIFT,
            VK_LSHIFT,
            VK_RSHIFT,
            VK_CONTROL,
            VK_LCONTROL,
            VK_RCONTROL,
            VK_MENU,
            VK_LMENU,
            VK_RMENU,
            VK_LWIN,
            VK_RWIN,
            VK_CAPITAL,
            VK_NUMLOCK,
        ];
        keys.iter().any(|key| key.0 == self.0)
    }
}

/// The layout that is on in the window with the keyboard. Each window has its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout(HKL);

impl Layout {
    pub fn now() -> Self {
        // SAFETY: only numbers go in and come out.
        unsafe { Self(GetKeyboardLayout(GetWindowThreadProcessId(GetForegroundWindow(), None))) }
    }

    /// Whether the user can switch between several.
    pub fn several() -> bool {
        // SAFETY: without a list to write to, this only counts them.
        unsafe { GetKeyboardLayoutList(None) > 1 }
    }

    /// Whether the layout has this key at all.
    pub fn has(self, code: Code) -> bool {
        self.place(code) != 0
    }

    /// The key that gives this sign when it is pressed alone. On most layouts, some signs only have one on the number pad.
    pub fn sign(self, sign: char) -> Option<Code> {
        let unit = u16::try_from(u32::from(sign)).ok()?;
        // SAFETY: only numbers go in and come out.
        let found = unsafe { VkKeyScanExW(unit, self.0) };
        // The upper half says what has to be held for it.
        if found != -1 && found >> 8 == 0 {
            return Some(Code((found & 0xff) as u16));
        }
        match sign {
            '*' => Some(Code(VK_MULTIPLY.0)),
            '+' => Some(Code(VK_ADD.0)),
            '-' => Some(Code(VK_SUBTRACT.0)),
            '/' => Some(Code(VK_DIVIDE.0)),
            _ => None,
        }
    }

    /// Where the key is on the keyboard. The upper half is there for the keys that came later, such as the arrows.
    fn place(self, code: Code) -> u32 {
        // SAFETY: only numbers go in and come out.
        unsafe { MapVirtualKeyExW(code.0.into(), MAPVK_VK_TO_VSC_EX, Some(self.0)) }
    }
}

/// Why nothing was pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Obstacle {
    /// No window has the keyboard, or it is one of PointSlate's.
    NoWindow,
    /// The window belongs to a program that runs as administrator. Windows keeps keys from it, and doesn't say so.
    Administrator,
    /// A key like Alt is held, and would turn this into another shortcut.
    Held,
    /// Windows took none of it.
    Refused,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pressed {
    All,
    /// Windows only took a part. Every key was let go again.
    Part,
}

/// Presses these keys in order and lets them go in reverse, all in one, so that nothing the user does gets in between.
pub fn press(codes: &[Code], layout: Layout) -> Result<Pressed, Obstacle> {
    // SAFETY: numbers go in and come out, and a list whose length goes with it.
    unsafe {
        let mut owner = 0;
        let window = GetForegroundWindow();
        GetWindowThreadProcessId(window, Some(&mut owner));
        if window.is_invalid() || owner == GetCurrentProcessId() {
            return Err(Obstacle::NoWindow);
        }
        if is_above_us(owner) {
            return Err(Obstacle::Administrator);
        }
        let held = |key: &VIRTUAL_KEY| GetAsyncKeyState(key.0.into()) < 0;
        if [VK_SHIFT, VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN].iter().any(held) {
            return Err(Obstacle::Held);
        }
        let change = |code: &Code, up: bool| {
            let place = layout.place(*code);
            // Print and Pause are special: Windows makes their place up from the key's number.
            let later = if place > 0xff || *code == Code::PRINT { KEYEVENTF_EXTENDEDKEY } else { KEYBD_EVENT_FLAGS(0) };
            let way = if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) };
            let key = KEYBDINPUT { wVk: VIRTUAL_KEY(code.0), wScan: (place & 0xff) as u16, dwFlags: later | way, time: 0, dwExtraInfo: 0 };
            INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: key } }
        };
        let up: Vec<_> = codes.iter().rev().map(|code| change(code, true)).collect();
        let all: Vec<_> = codes.iter().map(|code| change(code, false)).chain(up.iter().copied()).collect();
        match SendInput(&all, size_of::<INPUT>() as i32) as usize {
            0 => Err(Obstacle::Refused),
            count if count == all.len() => Ok(Pressed::All),
            _ => {
                SendInput(&up, size_of::<INPUT>() as i32);
                Ok(Pressed::Part)
            }
        }
    }
}

/// The modifiers that are held.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub win: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

/// While this is there, the shortcuts that Windows acts on itself come here instead: all with the Windows key, and the
/// ones that switch windows. Win+L and Ctrl+Alt+Delete can't be had.
pub struct Catch(());

struct Catching {
    hook: HHOOK,
    tell: Rc<dyn Fn(Code, Held)>,
    win: bool,
    /// The keys that were kept from Windows, until they come up. It mustn't hear of that either.
    kept: Vec<u16>,
    /// Nobody wants them any more, but some are still down.
    ended: bool,
}

thread_local! {
    static CATCHING: RefCell<Option<Catching>> = const { RefCell::new(None) };
}

impl Catch {
    /// `tell` hears each shortcut once, later, on GTK's main loop. None if Windows doesn't allow it.
    pub fn new(tell: impl Fn(Code, Held) + 'static) -> Option<Self> {
        let tell: Rc<dyn Fn(Code, Held)> = Rc::new(tell);
        CATCHING.with_borrow_mut(|catching| {
            if let Some(catching) = catching {
                (catching.tell, catching.ended) = (tell, false);
                return Some(Self(()));
            }
            // SAFETY: the function is there for as long as the program runs, and only uses CATCHING.
            let hook = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(catch), None, 0) }.ok()?;
            *catching = Some(Catching { hook, tell, win: false, kept: Vec::new(), ended: false });
            Some(Self(()))
        })
    }
}

impl Drop for Catch {
    fn drop(&mut self) {
        CATCHING.with_borrow_mut(|catching| {
            if let Some(catching) = catching {
                catching.ended = true;
            }
        });
        end_catching();
    }
}

/// Once nothing is wanted and nothing is down any more.
fn end_catching() {
    let over = CATCHING.with_borrow_mut(|catching| catching.take_if(|catching| catching.ended && catching.kept.is_empty()));
    if let Some(over) = over {
        // SAFETY: it was set by `new`.
        let _ = unsafe { UnhookWindowsHookEx(over.hook) };
    }
}

unsafe extern "system" fn catch(code: i32, message: WPARAM, about: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // SAFETY: for this code, Windows gives the place of such a structure.
        let (key, up) = unsafe {
            let about = &*(about.0 as *const KBDLLHOOKSTRUCT);
            (about.vkCode as u16, about.flags.contains(LLKHF_UP))
        };
        let keep = CATCHING.with_borrow_mut(|catching| catching.as_mut().is_some_and(|catching| catching.hear(key, up)));
        if keep {
            return LRESULT(1);
        }
    }
    // SAFETY: this is what Windows called this function with.
    unsafe { CallNextHookEx(None, code, message, about) }
}

impl Catching {
    /// Whether to keep it from Windows.
    fn hear(&mut self, key: u16, up: bool) -> bool {
        let is_win = key == VK_LWIN.0 || key == VK_RWIN.0;
        if up {
            let Some(at) = self.kept.iter().position(|&kept| kept == key) else { return false };
            self.kept.remove(at);
            self.win &= !is_win;
            if self.ended && self.kept.is_empty() {
                gtk::glib::idle_add_local_once(end_catching);
            }
            return true;
        }
        if self.kept.contains(&key) {
            return true;
        }
        if self.ended {
            return false;
        }
        if is_win {
            self.win = true;
            self.kept.push(key);
            return true;
        }
        // SAFETY: only numbers go in and come out.
        let down = |key: VIRTUAL_KEY| unsafe { GetAsyncKeyState(key.0.into()) } < 0;
        let held = Held { win: self.win, ctrl: down(VK_CONTROL), alt: down(VK_MENU), shift: down(VK_SHIFT) };
        let code = Code(key);
        let switches = held.alt && matches!(code, Code::TAB | Code::ESCAPE | Code::SPACE) || held.ctrl && code == Code::ESCAPE;
        if code.is_modifier() || !(held.win || switches) {
            return false;
        }
        self.kept.push(key);
        let tell = self.tell.clone();
        gtk::glib::idle_add_local_once(move || tell(code, held));
        true
    }
}

/// Whether Windows would keep our keys from this program.
fn is_above_us(process: u32) -> bool {
    // SAFETY: what is opened here is closed again.
    unsafe {
        let ours = level(GetCurrentProcess());
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process) else { return false };
        let theirs = level(process);
        let _ = CloseHandle(process);
        // One that doesn't even let itself be asked is above.
        match (ours, theirs) {
            (Some(ours), Some(theirs)) => theirs > ours,
            (Some(_), None) => true,
            (None, _) => false,
        }
    }
}

/// How much a program may do: 0x2000 is normal, and 0x3000 is an administrator's.
unsafe fn level(process: HANDLE) -> Option<u32> {
    // SAFETY: Windows is told how much room there is, and the room is laid out for what it writes.
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(process, TOKEN_QUERY, &mut token).ok()?;
        let mut room = [0u64; 16];
        let mut used = 0;
        let read = GetTokenInformation(token, TokenIntegrityLevel, Some(room.as_mut_ptr().cast()), size_of_val(&room) as u32, &mut used);
        let _ = CloseHandle(token);
        read.ok()?;
        let sid = (*room.as_ptr().cast::<TOKEN_MANDATORY_LABEL>()).Label.Sid;
        let count = *GetSidSubAuthorityCount(sid);
        Some(*GetSidSubAuthority(sid, u32::from(count.checked_sub(1)?)))
    }
}
