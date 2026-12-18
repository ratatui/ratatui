#![cfg(all(feature = "crossterm", feature = "unstable-backend-writer"))]

use std::io::{self, Write};

use ratatui::backend::CrosstermBackend;
use ratatui::layout::Rect;
use ratatui::{Terminal, TerminalOptions, Viewport};

const BEGIN_SYNCHRONIZED_UPDATE: &str = "\x1b[?2026h";
const END_SYNCHRONIZED_UPDATE: &str = "\x1b[?2026l";
const HIDE: &str = "\x1b[?25l";
const SHOW: &str = "\x1b[?25h";

/// A writer that, like a terminal behind a buffered stdout, only sees bytes once they are flushed.
#[derive(Debug, Default)]
struct FlushedWriter {
    buffered: Vec<u8>,
    flushed: Vec<u8>,
}

impl Write for FlushedWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.buffered.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.flushed.append(&mut self.buffered);
        Ok(())
    }
}

/// Draws two frames with a visible cursor and returns what reached the terminal for the second.
fn second_frame_output(synchronized_output: bool) -> String {
    let backend = CrosstermBackend::new(FlushedWriter::default());
    let options = TerminalOptions {
        viewport: Viewport::Fixed(Rect::new(0, 0, 10, 2)),
        synchronized_output,
    };
    let mut terminal = Terminal::with_options(backend, options).unwrap();

    terminal
        .draw(|frame| {
            frame.render_widget("first", frame.area());
            frame.set_cursor_position((0, 1));
        })
        .unwrap();
    let first_frame_len = terminal.backend().writer().flushed.len();

    terminal
        .draw(|frame| {
            frame.render_widget("second", frame.area());
            frame.set_cursor_position((0, 1));
        })
        .unwrap();

    let writer = terminal.backend().writer();
    assert!(
        writer.buffered.is_empty(),
        "draw leaves no output waiting in the writer: {:?}",
        String::from_utf8_lossy(&writer.buffered)
    );
    String::from_utf8(writer.flushed[first_frame_len..].to_vec()).unwrap()
}

#[test]
fn frame_is_wrapped_in_synchronized_update_when_cursor_is_visible() {
    let output = second_frame_output(true);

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

#[test]
fn frame_hides_cursor_when_synchronized_output_is_off() {
    let output = second_frame_output(false);

    assert!(
        !output.contains(BEGIN_SYNCHRONIZED_UPDATE) && !output.contains(END_SYNCHRONIZED_UPDATE),
        "synchronized output is off: {output:?}"
    );
    let hide = output.find(HIDE).expect("the cursor is hidden");
    let cells = output.find("second").expect("the frame writes its cells");
    let show = output.rfind(SHOW).expect("the cursor is shown again");
    assert!(hide < cells, "the cursor is hidden before the cells");
    assert!(cells < show, "the cursor is shown after the cells");
}
