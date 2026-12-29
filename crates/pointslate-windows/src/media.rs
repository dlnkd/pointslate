//! The programs that play something, as Windows lists them for its own media controls.
//!
//! Every function here waits for an answer, so none belongs on GTK's thread. What is played is never asked for.

use std::sync::Arc;

use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{IShellItem, SHCreateItemFromParsingName, SIGDN_NORMALDISPLAY};
use windows::core::PCWSTR;

/// The way to the players. Copies of it are the same one.
#[derive(Clone)]
pub struct Media(Manager);

/// One player. A copy that is kept while the player closes stays for that player: it never becomes another's.
#[derive(Clone)]
pub struct Player {
    /// What Windows knows the program by, such as "Spotify.exe".
    pub app: String,
    /// The program's name in the start menu, or something close to it.
    pub title: String,
    session: Session,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    PlayPause,
    Next,
    Previous,
}

/// What a player says it can do now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Can {
    pub play: bool,
    pub pause: bool,
    pub next: bool,
    pub previous: bool,
    pub playing: bool,
}

impl Media {
    /// `changed` is called on a thread of Windows' own whenever a player comes or goes.
    pub fn new(changed: impl Fn() + Send + Sync + 'static) -> Result<Self, String> {
        let connect = || {
            let manager = Manager::RequestAsync()?.join()?;
            let changed = Arc::new(changed);
            manager.SessionsChanged(&TypedEventHandler::new(move |_, _| {
                changed();
                Ok(())
            }))?;
            Ok::<_, windows::core::Error>(manager)
        };
        connect().map(Self).map_err(|error| error.message())
    }

    pub fn players(&self) -> Vec<Player> {
        let Ok(sessions) = self.0.GetSessions() else { return Vec::new() };
        let player = |session: Session| {
            let app = session.SourceAppUserModelId().ok()?.to_string_lossy();
            let title = name(&app).unwrap_or_else(|| plain(&app));
            Some(Player { app, title, session })
        };
        sessions.into_iter().filter_map(player).collect()
    }
}

impl Player {
    /// Whether both are the same run of the same program.
    pub fn is(&self, other: &Self) -> bool {
        self.app == other.app && self.session == other.session
    }

    /// None if it doesn't say, as when it has closed.
    pub fn can(&self) -> Option<Can> {
        let info = self.session.GetPlaybackInfo().ok()?;
        let controls = info.Controls().ok()?;
        let toggle = controls.IsPlayPauseToggleEnabled().unwrap_or(false);
        Some(Can {
            play: toggle || controls.IsPlayEnabled().unwrap_or(false),
            pause: toggle || controls.IsPauseEnabled().unwrap_or(false),
            next: controls.IsNextEnabled().unwrap_or(false),
            previous: controls.IsPreviousEnabled().unwrap_or(false),
            playing: info.PlaybackStatus().is_ok_and(|status| status == Status::Playing),
        })
    }

    /// Whether the player took the command. None if there was no answer.
    pub fn send(&self, command: Command) -> Option<bool> {
        let asked = match command {
            Command::PlayPause => self.session.TryTogglePlayPauseAsync(),
            Command::Next => self.session.TrySkipNextAsync(),
            Command::Previous => self.session.TrySkipPreviousAsync(),
        };
        asked.ok()?.join().ok()
    }
}

/// What the start menu calls the program.
fn name(app: &str) -> Option<String> {
    let path = crate::wide(&format!(r"shell:AppsFolder\{app}"));
    // SAFETY: the text is there until Windows has read it, and the one that it gives is given back.
    unsafe {
        let item: IShellItem = SHCreateItemFromParsingName(PCWSTR(path.as_ptr()), None).ok()?;
        let given = item.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?;
        let name = given.to_string().ok();
        CoTaskMemFree(Some(given.as_ptr().cast()));
        name.filter(|name| !name.trim().is_empty())
    }
}

/// The part of the program's own name that people know: "Spotify" of "Spotify.exe", and the same of
/// "SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify".
fn plain(app: &str) -> String {
    let last = app.rsplit(['\\', '/', '!']).next().unwrap_or(app);
    let end = last.len().saturating_sub(4);
    let bare = if last.get(end..).is_some_and(|end| end.eq_ignore_ascii_case(".exe")) { &last[..end] } else { last };
    bare.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_has_a_name_without_the_start_menu() {
        for (app, name) in [
            ("Spotify.exe", "Spotify"),
            ("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify", "Spotify"),
            (r"C:\Tools\player.EXE", "player"),
            ("MSEdge", "MSEdge"),
            ("é.exe", "é"),
            ("", ""),
        ] {
            assert_eq!(plain(app), name);
        }
    }
}
