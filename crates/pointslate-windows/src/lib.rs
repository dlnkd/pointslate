//! What PointSlate asks of Windows. Everything unsafe is in here, and what this offers is safe to call.
//!
//! All of it belongs on GTK's thread, except for `media`, which says so itself.
#![cfg(windows)]

pub mod host;
pub mod keys;
pub mod media;
pub mod system;
pub mod window;

/// A text as Windows takes it, with its end marked.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// A text as Windows gives it, up to where its end is marked.
fn narrow(text: &[u16]) -> String {
    let end = text.iter().position(|&unit| unit == 0).unwrap_or(text.len());
    String::from_utf16_lossy(&text[..end])
}
