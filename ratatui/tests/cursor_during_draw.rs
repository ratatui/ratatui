#![cfg(all(feature = "crossterm", feature = "unstable-backend-writer"))]

use ratatui::backend::CrosstermBackend;
use ratatui::layout::Rect;
use ratatui::{Terminal, TerminalOptions, Viewport};

const HIDE: &str = "\x1b[?25l";

/// Regression test for [#3002]: a frame must not be written while the cursor is still
/// visible, otherwise the caret rides across every changed run of cells.
///
/// [#3002]: https://github.com/ratatui/ratatui/issues/3002
#[test]
fn frame_is_not_written_while_the_cursor_is_visible() {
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
    let first_cell = output.find("second").expect("the frame writes its cells");
    let written_before_cells = output
        .get(..first_cell)
        .expect("`find` returns an index at a char boundary");
    assert!(
        written_before_cells.contains(HIDE),
        "cells were written with the cursor still visible: {output:?}"
    );
}
