// Copyright 2026 Roberto Leinardi.
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

//! The words of closing the window and quitting during a run (ui.md, "Closing the window and
//! quitting" and "The preference that controls it"), and of what Cautes asks the desktop.

use crate::background::{AskBody, Subtitle};

/// "A Test Is Running".
pub(crate) fn running_heading() -> String {
    gettextrs::gettext("A Test Is Running")
}

/// The body of "A Test Is Running".
pub(crate) fn running_body(body: AskBody) -> String {
    match body {
        AskBody::Choose => gettextrs::gettext(
            "Closing the window ends the test unless Cautes keeps it running in the background.",
        ),
        AskBody::NoTray => gettextrs::gettext(
            "This desktop has no tray, so the test can’t go on without its window.",
        ),
        AskBody::NotAllowed => gettextrs::gettext(
            "This desktop doesn’t allow Cautes to run in the background, so the test can’t go on without its window.",
        ),
        AskBody::Pending => gettextrs::gettext(
            "Cautes is still asking the desktop whether it may run in the background, so the test can’t go on without its window.",
        ),
        AskBody::Failed => gettextrs::gettext(
            "Cautes could not find out whether it may run in the background, so the test can’t go on without its window.",
        ),
    }
}

/// "Keep Window Open".
pub(crate) fn keep_window_open() -> String {
    gettextrs::gettext("Keep Window Open")
}

/// "Keep Testing in the Background".
pub(crate) fn keep_testing() -> String {
    gettextrs::gettext("Keep Testing in the Background")
}

/// "Stop Test and Close".
pub(crate) fn stop_and_close() -> String {
    gettextrs::gettext("Stop Test and Close")
}

/// "Quit and Stop the Test?".
pub(crate) fn quit_heading() -> String {
    gettextrs::gettext("Quit and Stop the Test?")
}

/// The body of "Quit and Stop the Test?".
pub(crate) fn quit_body() -> String {
    gettextrs::gettext("The run ends as stopped, which is not a pass.")
}

/// "Cancel".
pub(crate) fn cancel() -> String {
    gettextrs::gettext("Cancel")
}

/// "Stop and Quit".
pub(crate) fn stop_and_quit() -> String {
    gettextrs::gettext("Stop and Quit")
}

/// The subtitle of "Run in the Background".
pub(crate) fn subtitle(subtitle: Subtitle) -> String {
    match subtitle {
        Subtitle::Reachable => gettextrs::gettext(
            "Closing the window hides Cautes in the top bar instead of quitting. When off, Cautes asks during a test.",
        ),
        Subtitle::NoTray => gettextrs::gettext(
            "Not available on this desktop: it has no tray. Closing the window quits Cautes, which asks first during a test.",
        ),
        Subtitle::NotAllowed => gettextrs::gettext(
            "This desktop did not allow it when Cautes last asked. Cautes asks again the next time its window is about to hide.",
        ),
    }
}

/// Why Cautes asks to run in the background, which the desktop may show in its prompt.
pub(crate) fn background_reason() -> String {
    gettextrs::gettext("To go on testing while its window is closed")
}

/// Why Cautes inhibits suspend and idle, which the desktop may list.
pub(crate) fn inhibit_reason() -> String {
    gettextrs::gettext("A stress test is running")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bodies_of_the_alert_and_the_subtitles_are_ui_mds() {
        assert_eq!(
            running_body(AskBody::Choose),
            "Closing the window ends the test unless Cautes keeps it running in the background."
        );
        assert_eq!(
            running_body(AskBody::NoTray),
            "This desktop has no tray, so the test can’t go on without its window."
        );
        assert_eq!(
            running_body(AskBody::NotAllowed),
            "This desktop doesn’t allow Cautes to run in the background, so the test can’t go on without its window."
        );
        assert_eq!(
            subtitle(Subtitle::Reachable),
            "Closing the window hides Cautes in the top bar instead of quitting. When off, Cautes asks during a test."
        );
        assert_eq!(
            subtitle(Subtitle::NoTray),
            "Not available on this desktop: it has no tray. Closing the window quits Cautes, which asks first during a test."
        );
        assert_eq!(
            subtitle(Subtitle::NotAllowed),
            "This desktop did not allow it when Cautes last asked. Cautes asks again the next time its window is about to hide."
        );
    }
}
