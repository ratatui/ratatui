use std::convert::Infallible;

use proptest::collection::vec;
use proptest::prelude::*;
use ratatui_core::backend::{Backend, TestBackend};
use ratatui_core::buffer::Buffer;
use ratatui_core::terminal::{Terminal, TerminalOptions, Viewport};

use crate::config;

#[derive(Debug, Clone)]
enum Action {
    Resize(u16, u16),
    SetViewportHeight(u16),
    InsertBefore(u16),
    Clear,
}

fn action() -> impl Strategy<Value = Action> {
    prop_oneof![
        (0..=20_u16, 0..=10_u16).prop_map(|(width, height)| Action::Resize(width, height)),
        (0..=12_u16).prop_map(Action::SetViewportHeight),
        (0..=12_u16).prop_map(Action::InsertBefore),
        Just(Action::Clear),
    ]
}

fn viewport() -> impl Strategy<Value = Viewport> {
    prop_oneof![
        Just(Viewport::Fullscreen),
        (0..=12_u16).prop_map(Viewport::Inline),
    ]
}

/// Resizes the screen, keeping the cursor on it as a real terminal does.
fn resize(backend: &mut TestBackend, width: u16, height: u16) -> Result<(), Infallible> {
    let cursor = backend.get_cursor_position()?;
    backend.resize(width, height);
    let x = cursor.x.min(width.saturating_sub(1));
    let y = cursor.y.min(height.saturating_sub(1));
    backend.set_cursor_position((x, y))
}

proptest! {
    #![proptest_config(config())]

    /// Each frame has different text, so anything left from an earlier frame shows up.
    #[test]
    fn screen_shows_latest_frame(
        viewport in viewport(),
        steps in vec((action(), "[a-c ]{0,20}"), 0..=6),
    ) {
        let backend = TestBackend::new(10, 5);
        let mut terminal = Terminal::with_options(backend, TerminalOptions { viewport })?;
        for (action, text) in steps {
            match action {
                Action::Resize(width, height) => resize(terminal.backend_mut(), width, height)?,
                Action::SetViewportHeight(height) => terminal.set_viewport_height(height)?,
                Action::InsertBefore(height) => terminal.insert_before(height, Buffer::reset)?,
                Action::Clear => terminal.clear()?,
            }

            let frame = terminal.draw(|frame| frame.render_widget(&text, frame.area()))?;

            let expected = frame.buffer.clone();
            let screen = terminal.backend().buffer();
            prop_assert_eq!(expected.area.intersection(screen.area), expected.area);
            for position in expected.area.positions() {
                prop_assert_eq!(&screen[position], &expected[position], "at {}", position);
            }
        }
    }
}
