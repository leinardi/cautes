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

//! What a shot of a translation needs beyond its readiness: the page whole, so the window, or the
//! dialog over it, grows until nothing is left to scroll; the labels a translation cuts off and the
//! texts shown, for the lists beside the pictures; and the proof that the translation is on screen.

use std::{cell::Cell, collections::BTreeSet, env, fmt::Write as _};

use adw::prelude::*;

use super::{Readiness, check};
use crate::{widgets::drawn, window::Window};

/// The variables with the translation of two labels of the first shot, as `scripts/demo-capture.sh`
/// read them from the catalog: "Hardware", which Blueprint translates, and "All Cores", which Rust
/// does. A run without them, such as an English one, proves nothing.
pub(super) const PROOF: [&str; 2] = ["CAUTES_EXPECT_HARDWARE", "CAUTES_EXPECT_ALL_CORES"];

/// The tallest a window grows: the compositor's output is a little taller.
const MAX_HEIGHT: i32 = 7800;

/// How far the content may pass its viewport and still count as whole, in application pixels.
const SLACK: f64 = 0.5;

/// The labels [`PROOF`] names, for those that are set.
pub(super) fn expected() -> Vec<String> {
    PROOF
        .iter()
        .filter_map(|name| env::var(name).ok())
        .filter(|label| !label.is_empty())
        .collect()
}

/// Whether `window` shows a label with each text of `expected`.
pub(super) fn translated(window: &Window, expected: &[String]) -> Readiness {
    let mut shown = vec![false; expected.len()];
    visit(window.upcast_ref(), &mut Vec::new(), &mut |widget, _| {
        if let Some(label) = widget.downcast_ref::<gtk::Label>() {
            for (shown, text) in shown.iter_mut().zip(expected) {
                *shown |= label.text() == *text;
            }
        }
    });
    check(
        shown.into_iter().all(|shown| shown),
        "the window shows “Hardware” and “All Cores” as the catalog translates them",
    )
}

/// Whether everything `window` shows, or the dialog open over it, is whole. When it is not, the
/// window grows by what is left to scroll, which `grown` counts, and is asked again.
pub(super) fn ready(window: &Window, grown: &Cell<i32>) -> Readiness {
    let dialog = window.visible_dialog();
    let mut left = 0;
    visit(&shown(window), &mut Vec::new(), &mut |widget, _| {
        let Some(scrolled) = widget.downcast_ref::<gtk::ScrolledWindow>() else {
            return;
        };
        let adjustment = scrolled.vadjustment();
        let overflow = adjustment.upper() - adjustment.page_size();
        if scrolled.policy().1 == gtk::PolicyType::Never || overflow <= SLACK {
            return;
        }
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a page is a few thousand pixels at most"
        )]
        let overflow = overflow.ceil() as i32;
        // A text shown in a box of a fixed height, such as the share dialog's.
        if scrolled.height_request() > 0 {
            scrolled.set_height_request(scrolled.height_request() + overflow);
        }
        left = left.max(overflow);
    });
    if left == 0 {
        return Ok(());
    }
    let (width, height) = window.default_size();
    if height + left > MAX_HEIGHT {
        return Err("the page fits a window as tall as the compositor's output");
    }
    if let Some(dialog) = dialog
        && let Some(child) = dialog.child()
    {
        dialog.set_content_height(child.height() + left);
    }
    grown.set(grown.get() + left);
    window.set_default_size(width, height + left);
    Err("nothing is left to scroll")
}

/// The lines of `cut.txt` for the shot `name`: a label or a drawn text with no room for its text, or
/// a content wider than the window, each with its place in the widget tree, which is the same in
/// every language, and its text.
pub(super) fn cut(window: &Window, name: &str) -> String {
    let mut lines = String::new();
    let mut line = |place: &str, text: &str| {
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if writeln!(lines, "{name}\t{place}\t{text}").is_err() {
            tracing::error!("Capture: a line of cut.txt could not be written");
        }
    };
    // The content of the dialog, or the window's, may need more width than the window has.
    let content = window
        .visible_dialog()
        .map_or_else(|| window.content(), |dialog| dialog.child());
    if let Some(content) = content
        && needed_width(&content) > window.width()
    {
        line(
            "too-wide",
            &format!(
                "{} px in a window of {} px, for {}",
                needed_width(&content),
                window.width(),
                widest(&content)
            ),
        );
    }
    visit(&shown(window), &mut Vec::new(), &mut |widget, path| {
        let place = || {
            let place: Vec<String> = path.iter().map(ToString::to_string).collect();
            place.join(".")
        };
        if let Some(label) = widget.downcast_ref::<gtk::Label>()
            && label.layout().is_ellipsized()
        {
            line(&place(), &label.text());
        }
        for drawn in drawn::texts(widget).iter().filter(|drawn| drawn.cut) {
            line(&format!("{}@{}", place(), drawn.top), &drawn.text);
        }
    });
    lines
}

/// The lines of `text.txt` for the shot `name`: each text and tooltip it shows that is not in `seen`,
/// the texts of the shots before, so that a reviewer finds the shot of a message.
pub(super) fn texts(window: &Window, name: &str, seen: &mut BTreeSet<String>) -> String {
    let mut lines = String::new();
    visit(&shown(window), &mut Vec::new(), &mut |widget, _| {
        let label = widget
            .downcast_ref::<gtk::Label>()
            .map(|label| ("text", label.text()));
        let tooltip = widget.tooltip_text().map(|text| ("tooltip", text));
        let drawn = drawn::texts(widget)
            .into_iter()
            .map(|drawn| ("text", drawn.text.into()));
        for (what, text) in label.into_iter().chain(tooltip).chain(drawn) {
            let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
            let line = format!("{what}\t{text}\n");
            if !text.is_empty() && !seen.contains(&line) {
                lines.push_str(name);
                lines.push('\t');
                lines.push_str(&line);
                seen.insert(line);
            }
        }
    });
    lines
}

/// The least width `widget` can have.
fn needed_width(widget: &gtk::Widget) -> i32 {
    widget.measure(gtk::Orientation::Horizontal, -1).0
}

/// The widget that makes `widget` as wide as it is, for the reader of a page too wide: down its
/// tree, the widest of the children each time, until none needs most of its parent's width.
fn widest(widget: &gtk::Widget) -> String {
    let mut current = widget.clone();
    loop {
        let mut children = Vec::new();
        let mut child = current.first_child();
        while let Some(next) = child {
            child = next.next_sibling();
            if next.is_mapped() {
                children.push(next);
            }
        }
        let wide = children
            .into_iter()
            .max_by_key(needed_width)
            .filter(|child| needed_width(child) * 4 > needed_width(&current) * 3);
        match wide {
            Some(child) => current = child,
            None => break,
        }
    }
    let mut text = String::new();
    visit(&current, &mut Vec::new(), &mut |widget, _| {
        if let Some(label) = widget.downcast_ref::<gtk::Label>()
            && text.is_empty()
        {
            text = label.text().into();
        }
    });
    format!("{} “{text}”", current.type_())
}

/// What a reader of the shot looks at: the dialog open over `window`, else the window.
fn shown(window: &Window) -> gtk::Widget {
    window
        .visible_dialog()
        .map_or_else(|| window.clone().upcast(), Cast::upcast)
}

/// Calls `seen` with each mapped widget of `widget`'s tree and its place in it, parents first.
fn visit(
    widget: &gtk::Widget,
    path: &mut Vec<usize>,
    seen: &mut impl FnMut(&gtk::Widget, &[usize]),
) {
    if !widget.is_mapped() {
        return;
    }
    seen(widget, path);
    let mut child = widget.first_child();
    let mut index = 0;
    while let Some(current) = child {
        path.push(index);
        visit(&current, path, seen);
        path.pop();
        index += 1;
        child = current.next_sibling();
    }
}
