#![cfg(all(feature = "crossterm", feature = "unstable-backend-writer"))]

use ratatui::backend::CrosstermBackend;
use ratatui::layout::Rect;
use ratatui::{Terminal, TerminalOptions, Viewport};

const BEGIN_SYNCHRONIZED_UPDATE: &str = "\x1b[?2026h";
const END_SYNCHRONIZED_UPDATE: &str = "\x1b[?2026l";
const HIDE: &str = "\x1b[?25l";
const SHOW: &str = "\x1b[?25h";

#[test]
fn frame_is_wrapped_in_synchronized_update_when_cursor_is_visible() {
    let backend = CrosstermBackend::new(Vec::new());
    let viewport = Viewport::Fixed(Rect::new(0, 0, 10, 2));
    let mut terminal = Terminal::with_options(backend, TerminalOptions { viewport }).unwrap();

    terminal
        .draw(|frame| {
            frame.render_widget("first", frame.area());
            frame.set_cursor_position((0, 1));
        })
        .unwrap();
    let first_frame_len = terminal.backend().writer().len();

    terminal
        .draw(|frame| {
            frame.render_widget("second", frame.area());
            frame.set_cursor_position((0, 1));
        })
        .unwrap();

    let output =
        String::from_utf8(terminal.backend().writer()[first_frame_len..].to_vec()).unwrap();
    println!("second frame: {output:?}");

    let begin = output
        .find(BEGIN_SYNCHRONIZED_UPDATE)
        .expect("frame begins a synchronized update");
    let cells = output.find("second").expect("the frame writes its cells");
    let end = output
        .rfind(END_SYNCHRONIZED_UPDATE)
        .expect("frame ends a synchronized update");

    assert!(
        begin < cells,
        "cells are written inside synchronized output"
    );
    assert!(cells < end, "synchronized output ends after the cells");
    assert!(
        !output.contains(HIDE),
        "synchronized frames must not hide the cursor: {output:?}"
    );
    assert!(
        !output.contains(SHOW),
        "synchronized frames must not re-show an already-visible cursor: {output:?}"
    );
}
