//! Windows that float: above all others, and never the one with the keyboard. And the screens that they are on.
//!
//! Positions here are in the screen's own points. GTK's are larger by a whole number: see [`Screen::unit`].

use gtk::glib::translate::ToGlibPtr;
use gtk::prelude::*;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DWMWINDOWATTRIBUTE, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::{
    DISPLAY_DEVICEW, EnumDisplayDevicesW, EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO,
    MONITORINFOEXW, MonitorFromWindow,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GWL_EXSTYLE, GetCursorPos, GetShellWindow, GetWindowLongPtrW, GetWindowRect, HWND_NOTOPMOST, HWND_TOPMOST, IsIconic,
    IsWindowVisible, MA_NOACTIVATE, STYLESTRUCT, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE, SWP_NOZORDER,
    SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, WINDOW_EX_STYLE, WM_GETMINMAXINFO, WM_MOUSEACTIVATE, WM_POINTERACTIVATE,
    WM_STYLECHANGING, WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
};
use windows::core::BOOL;

unsafe extern "C" {
    fn gdk_win32_surface_get_handle(surface: *mut gtk::gdk::ffi::GdkSurface) -> HWND;
}

/// One of PointSlate's windows, as Windows knows it. If it is gone, what is asked of it does nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Handle(HWND);

impl Handle {
    /// None until GTK has made the window.
    pub fn of(window: &impl IsA<gtk::Native>) -> Option<Self> {
        let surface = window.surface()?;
        // SAFETY: a surface that GTK has made, and on Windows every one is of the kind that this wants.
        let handle = unsafe { gdk_win32_surface_get_handle(surface.to_glib_none().0) };
        (!handle.is_invalid()).then_some(Self(handle))
    }

    /// From now on a click or a touch on the window doesn't give it the keyboard, and neither does showing it.
    pub fn never_take_keyboard(self) {
        // SAFETY: the function is there for as long as the program runs, and needs nothing that could be gone.
        let _ = unsafe { SetWindowSubclass(self.0, Some(stay_behind), 1, 0) };
        // SAFETY: only numbers go in and come out.
        unsafe {
            let now = GetWindowLongPtrW(self.0, GWL_EXSTYLE);
            SetWindowLongPtrW(self.0, GWL_EXSTYLE, floating(WINDOW_EX_STYLE(now as u32)).0 as isize);
        }
    }

    /// Gives it the keyboard. Windows allows that to the program that the user clicked on last.
    pub fn take_keyboard(self) {
        // SAFETY: only numbers go in.
        if !unsafe { SetForegroundWindow(self.0) }.as_bool() {
            crate::system::print(format_args!("window: Windows didn't let it have the keyboard"));
        }
    }

    /// Puts it above all other windows, or among the ordinary ones.
    pub fn float(self, above: bool) {
        let after = if above { HWND_TOPMOST } else { HWND_NOTOPMOST };
        // SAFETY: only numbers go in.
        let _ = unsafe { SetWindowPos(self.0, Some(after), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER) };
    }

    /// Puts its top left there.
    pub fn move_to(self, (x, y): (i32, i32)) {
        // SAFETY: only numbers go in.
        let _ = unsafe { SetWindowPos(self.0, None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) };
    }

    /// Puts its top left there, and makes it as large as that.
    pub fn fit(self, (left, top): (i32, i32), (width, height): (i32, i32)) {
        // SAFETY: a window that is gone is an error, not a danger.
        let _ = unsafe { SetWindowPos(self.0, None, left, top, width, height, SWP_NOZORDER | SWP_NOACTIVATE) };
    }

    /// Where its top left is.
    pub fn place(self) -> Option<(i32, i32)> {
        let mut area = RECT::default();
        // SAFETY: it writes to the place that it is given.
        unsafe { GetWindowRect(self.0, &mut area) }.ok()?;
        Some((area.left, area.top))
    }

    /// The name of the screen that has most of it.
    pub fn screen(self) -> Option<String> {
        // SAFETY: only numbers go in and come out.
        let monitor = unsafe { MonitorFromWindow(self.0, MONITOR_DEFAULTTONEAREST) };
        Screen::read(monitor).map(|screen| screen.name)
    }
}

/// Where the pointer is now, among all screens. A finger moves it too.
pub fn pointer() -> Option<(i32, i32)> {
    let mut pointer = POINT::default();
    // SAFETY: it writes to the point that it is given.
    unsafe { GetCursorPos(&mut pointer) }.ok()?;
    Some((pointer.x, pointer.y))
}

/// Where the ordinary windows are that can be seen: left, top, width and height among all screens, the uppermost first.
/// PointSlate's floating ones aren't among them.
pub fn others() -> Vec<(i32, i32, i32, i32)> {
    unsafe extern "system" fn add(window: HWND, list: LPARAM) -> BOOL {
        // SAFETY: this is the list below, which is there until all windows were told.
        let list = unsafe { &mut *(list.0 as *mut Vec<HWND>) };
        list.push(window);
        true.into()
    }
    let mut found: Vec<HWND> = Vec::new();
    // SAFETY: Windows calls `add` before this returns, with the list that it is given here.
    let _ = unsafe { EnumWindows(Some(add), LPARAM(&raw mut found as isize)) };
    // SAFETY: only a number comes out.
    let desktop = unsafe { GetShellWindow() };
    found.into_iter().filter(|&window| window != desktop).filter_map(seen).collect()
}

/// Where a window is, without the invisible border that Windows puts around it. None for one that can't be seen, that has
/// no place in the taskbar, or that lets the mouse through.
fn seen(window: HWND) -> Option<(i32, i32, i32, i32)> {
    // SAFETY: a window that is gone is an error or a no, not a danger.
    let (visible, small, style) =
        unsafe { (IsWindowVisible(window), IsIconic(window), WINDOW_EX_STYLE(GetWindowLongPtrW(window, GWL_EXSTYLE) as u32)) };
    if !visible.as_bool() || small.as_bool() || style.0 & (WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT).0 != 0 {
        return None;
    }
    // Windows keeps some that aren't on the screen, such as those on another desktop.
    if attribute::<u32>(window, DWMWA_CLOAKED).is_some_and(|cloaked| cloaked != 0) {
        return None;
    }
    let area = attribute::<RECT>(window, DWMWA_EXTENDED_FRAME_BOUNDS)?;
    let (width, height) = (area.right - area.left, area.bottom - area.top);
    (width > 1 && height > 1).then_some((area.left, area.top, width, height))
}

/// What the part of Windows that draws the desktop knows about a window. `T` has to be what it gives for that.
fn attribute<T: Copy + Default>(window: HWND, which: DWMWINDOWATTRIBUTE) -> Option<T> {
    let mut value = T::default();
    // SAFETY: it writes to the place that it is given, whose size it is told.
    unsafe { DwmGetWindowAttribute(window, which, (&raw mut value).cast(), size_of::<T>() as u32) }.ok()?;
    Some(value)
}

const fn floating(style: WINDOW_EX_STYLE) -> WINDOW_EX_STYLE {
    WINDOW_EX_STYLE((style.0 | WS_EX_NOACTIVATE.0 | WS_EX_TOOLWINDOW.0) & !WS_EX_APPWINDOW.0)
}

/// Answers for a floating window whether a click activates it: it doesn't, and still counts.
unsafe extern "system" fn stay_behind(window: HWND, message: u32, w: WPARAM, l: LPARAM, _: usize, _: usize) -> LRESULT {
    match message {
        // The answer to both has the same number.
        WM_MOUSEACTIVATE | WM_POINTERACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        // GTK works out a window's style by itself, again and again. This has the last word on it. A window that the user
        // can't switch to has no place in the taskbar either.
        WM_STYLECHANGING if w.0 as i32 == GWL_EXSTYLE.0 => {
            // SAFETY: with this message, Windows gives the place of such a structure, to be changed.
            unsafe {
                let styles = &mut *(l.0 as *mut STYLESTRUCT);
                styles.styleNew = floating(WINDOW_EX_STYLE(styles.styleNew)).0;
            }
            LRESULT(0)
        }
        // GTK would only allow the size that the window has. It then couldn't be made to fit something else before it shows.
        WM_GETMINMAXINFO => LRESULT(0),
        // SAFETY: this is what Windows called this function with.
        _ => unsafe { DefSubclassProc(window, message, w, l) },
    }
}

/// A screen that is connected and in use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screen {
    /// Such as "DISPLAY1". It stays with the connector in most cases.
    pub name: String,
    /// What the screen calls itself, if Windows knows.
    pub description: String,
    /// The left, top, width and height among all screens.
    pub area: (i32, i32, i32, i32),
    /// How large the user wants things here, in percent.
    pub percent: u32,
}

impl Screen {
    /// All of them, with the main one first.
    pub fn all() -> Vec<Self> {
        unsafe extern "system" fn add(monitor: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
            // SAFETY: this is the list below, which is there until all screens were told.
            let list = unsafe { &mut *(list.0 as *mut Vec<HMONITOR>) };
            list.push(monitor);
            true.into()
        }
        let mut found: Vec<HMONITOR> = Vec::new();
        // SAFETY: Windows calls `add` before this returns, with the list that it is given here.
        let _ = unsafe { EnumDisplayMonitors(None, None, Some(add), LPARAM(&raw mut found as isize)) };
        let mut screens: Vec<_> = found.into_iter().filter_map(Self::read).collect();
        screens.sort_by_key(|screen| (screen.area.0, screen.area.1) != (0, 0));
        screens
    }

    fn read(monitor: HMONITOR) -> Option<Self> {
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        let (mut x, mut y) = (96, 96);
        let mut device = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
        // SAFETY: each writes to what it is given, whose size it was told.
        unsafe {
            GetMonitorInfoW(monitor, (&raw mut info).cast::<MONITORINFO>()).ok().ok()?;
            let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y);
            let _ = EnumDisplayDevicesW(windows::core::PCWSTR(info.szDevice.as_ptr()), 0, &mut device, 0);
        }
        let area = info.monitorInfo.rcMonitor;
        Some(Self {
            name: crate::narrow(&info.szDevice).trim_start_matches(r"\\.\").to_owned(),
            description: crate::narrow(&device.DeviceString),
            area: (area.left, area.top, area.right - area.left, area.bottom - area.top),
            percent: x * 100 / 96,
        })
    }

    /// How many of the screen's points one of GTK's is wide and high here. GTK only has whole numbers for that.
    pub fn unit(&self) -> i32 {
        (self.percent / 100).max(1) as i32
    }
}
