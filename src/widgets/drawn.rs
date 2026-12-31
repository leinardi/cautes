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

//! The texts a widget draws itself, the graphs' and the histogram's titles, scales and notes, which no
//! label holds: listed for the demo's capture of a translation, which looks for the ones cut off.
//! Nothing is kept while the window draws.

use std::cell::RefCell;

use gtk::{pango, prelude::*};

use super::{BitHistogram, PinnedGraph, graph::Graph};

/// A text a widget draws.
#[derive(Clone, Debug)]
pub(crate) struct DrawnText {
    /// The text, whole even when it is drawn cut off.
    pub(crate) text: String,
    /// Its top, in the widget's pixels: its row, which is the same in every language.
    pub(crate) top: i32,
    /// Whether it has no room: it ends in "…", or passes an edge of the widget.
    pub(crate) cut: bool,
}

/// A text on its way into a snapshot.
struct Put {
    text: String,
    left: f32,
    right: f32,
    top: f32,
    ellipsized: bool,
}

thread_local! {
    /// The texts put so far, while [`texts`] draws a widget for them.
    static PUT: RefCell<Option<Vec<Put>>> = const { RefCell::new(None) };
}

/// Notes `layout`, drawn at `x`, `y`, while [`texts`] asks for the texts of its widget. Each widget
/// that draws text calls it where it does.
pub(super) fn put(layout: &pango::Layout, x: f32, y: f32) {
    PUT.with_borrow_mut(|put| {
        let Some(put) = put else {
            return;
        };
        let (_, extents) = layout.pixel_extents();
        #[expect(
            clippy::cast_precision_loss,
            reason = "a text's place and size of a few hundred pixels"
        )]
        let (left, width) = (x + extents.x() as f32, extents.width() as f32);
        put.push(Put {
            text: layout.text().into(),
            left,
            right: left + width,
            top: y,
            ellipsized: layout.is_ellipsized(),
        });
    });
}

/// The texts `widget` draws itself, in their order; none for a widget that draws none.
pub(crate) fn texts(widget: &gtk::Widget) -> Vec<DrawnText> {
    let snapshot = gtk::Snapshot::new();
    PUT.set(Some(Vec::new()));
    if let Some(graph) = widget.downcast_ref::<Graph>() {
        graph.draw(&snapshot);
    } else if let Some(graph) = widget.downcast_ref::<PinnedGraph>() {
        graph.draw(&snapshot);
    } else if let Some(histogram) = widget.downcast_ref::<BitHistogram>() {
        histogram.draw(&snapshot);
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "a widget's width of a few thousand pixels"
    )]
    let width = widget.width() as f32;
    PUT.take()
        .unwrap_or_default()
        .into_iter()
        .map(|put| {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a place in a widget of a few thousand pixels"
            )]
            let top = put.top.round() as i32;
            DrawnText {
                text: put.text,
                top,
                cut: put.ellipsized || put.left < -0.5 || put.right > width + 0.5,
            }
        })
        .collect()
}
