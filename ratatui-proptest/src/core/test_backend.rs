use proptest::collection::vec;
use proptest::prelude::*;
use ratatui_core::backend::{Backend, TestBackend};
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Position;
use ratatui_core::terminal::{Terminal, TerminalOptions, Viewport};

use crate::config;
use crate::strategies::size;

fn test_backend() -> impl Strategy<Value = TestBackend> {
    (0..=40_u16, 0..=16_u16).prop_map(|(width, height)| TestBackend::new(width, height))
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn append_lines_keeps_cursor_on_screen(
        mut backend in test_backend(),
        (x, y) in (size(), size()),
        line_count in 0..=40_u16,
    ) {
        let size = backend.size()?;
        prop_assume!(size.width > 0 && size.height > 0);
        backend.set_cursor_position(Position::new(x, y))?;

        backend.append_lines(line_count)?;

        let cursor = backend.get_cursor_position()?;
        prop_assert!(cursor.x < size.width && cursor.y < size.height);
    }

    /// Uses small viewports because drawing a very tall one takes seconds.
    #[test]
    fn insert_before_does_not_panic(
        backend in test_backend(),
        viewport_height in 0..=24_u16,
        inserted_heights in vec(0..=40_u16, 0..=4),
    ) {
        let viewport = Viewport::Inline(viewport_height);
        let mut terminal = Terminal::with_options(backend, TerminalOptions { viewport })?;
        for height in inserted_heights {
            terminal.insert_before(height, Buffer::reset)?;
            terminal.draw(|frame| frame.render_widget("text", frame.area()))?;
        }
    }
}
