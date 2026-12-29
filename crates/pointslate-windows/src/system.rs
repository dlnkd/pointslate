//! Small questions to Windows, and what a start needs.

use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;

use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::System::WindowsProgramming::QueryUnbiasedInterruptTime;
use windows::core::w;

/// The first thing to do in the program. GTK draws the windows without the graphics card then: with it, their corners
/// aren't see-through everywhere, and each window needs far more memory. And Windows leaves it to PointSlate how large
/// things are on each screen. It would stretch them otherwise, where a screen isn't like the main one or has changed.
pub fn prepare() {
    for (name, value) in [("GSK_RENDERER", "cairo"), ("GDK_WIN32_PER_MONITOR_HIDPI", "1")] {
        if std::env::var_os(name).is_none() {
            // SAFETY: no other thread is running yet.
            unsafe { std::env::set_var(name, value) }
        }
    }
}

/// How long the computer has been asleep since it started: one clock counts that, and the other doesn't.
pub fn asleep() -> Duration {
    let mut awake = 0;
    // SAFETY: it writes to the number that it is given.
    unsafe {
        let all = Duration::from_millis(GetTickCount64());
        let _ = QueryUnbiasedInterruptTime(&mut awake);
        all.saturating_sub(Duration::from_nanos(awake * 100))
    }
}

/// Whether the user wants apps to be dark.
pub fn dark() -> bool {
    let (mut light, mut size) = (1u32, 4u32);
    // SAFETY: it writes to the number that it is given, whose size it was told.
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut light).cast()),
            Some(&mut size),
        )
    };
    read.is_ok() && light == 0
}

static LOG: OnceLock<File> = OnceLock::new();

/// From now on, what PointSlate prints goes to this file, from its beginning, and so does the reason if it breaks off.
/// It can't be the program's usual output: Windows takes that away from one that was started from its menu.
pub fn print_to(path: &Path) {
    let made = path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| File::create(path));
    if let Ok(file) = made {
        let _ = LOG.set(file);
        std::panic::set_hook(Box::new(|broken| print(format_args!("{broken}"))));
    }
}

pub fn print(line: std::fmt::Arguments) {
    if let Some(mut file) = LOG.get() {
        // In one piece, whatever else is printed at the same time.
        let _ = file.write_all(format!("{line}\r\n").as_bytes());
    }
}
