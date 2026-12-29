//! Words for a screen reader, about something that changed where the keyboard isn't. Whoever looks at the window sees
//! it change. Whoever listens to it would otherwise not know.

use gtk::prelude::*;

/// Says `text`, if there is any, without cutting off what is being said. `from` is anything in the window that it is
/// about. The window itself says it: of what is in a window, a screen reader only knows the parts that it has asked
/// about so far, and GTK says nothing on behalf of the others.
pub fn say(from: &impl IsA<gtk::Widget>, text: &str) {
    // GTK as it is built for Windows here knows no screen reader, and breaks off when it is asked to say something.
    if text.is_empty() || cfg!(windows) {
        return;
    }
    if let Some(window) = from.root().and_downcast::<gtk::Window>() {
        window.announce(text, gtk::AccessibleAnnouncementPriority::Medium);
    }
}
