//! Small apps for benchmarks to draw, each standing for a kind of real app.
//!
//! Apps differ in what they spend their time on, so a change can help one and slow down another.
//! Each file says what its app is there to show. Add one only if it shows something that the others
//! don't.
//!
//! The pictures show small screens, most of them cut down to a few rows.
//!
//! The heavier ones give a widget much more than fits on the screen, as real apps often do. That
//! hides what each cell costs, so the lighter ones are as important.
//!
//! An app is a function that renders its screen as it looks after a number of steps. Nothing is
//! random, so the same step always gives the same screen and results can be compared between
//! commits.
use ratatui::buffer::Buffer;
use ratatui::layout::{Rect, Size};

mod animation;
mod calendar;
mod chat;
mod data_table;
pub mod editor;
mod file_picker;
mod form;
pub mod log;
mod monitor;

/// An app, as a function that renders its screen after a number of updates.
pub type App = fn(usize, Rect, &mut Buffer);

/// The apps by name, roughly from the simplest to the most expensive.
///
/// `idle` is a monitor that never changes. It shows what a frame costs when there is nothing to
/// send, which is what apps that redraw on a timer do most of the time.
pub const APPS: [(&str, App); 11] = [
    ("form", form::render),
    ("log", log::render),
    ("log_unicode", log::render_unicode),
    ("editor", editor::render),
    ("idle", |_, area, buf| monitor::render(0, area, buf)),
    ("monitor", monitor::render),
    ("file_picker", file_picker::render),
    ("animation", animation::render),
    ("calendar", calendar::render),
    ("data_table", data_table::render),
    ("chat", chat::render),
];

/// The screen of `app` after `step` updates.
pub fn screen(app: App, step: usize, size: Size) -> Buffer {
    let mut buffer = Buffer::empty(size.into());
    app(step, buffer.area, &mut buffer);
    buffer
}
