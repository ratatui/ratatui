use crate::backend::Backend;
use crate::layout::Position;
use crate::terminal::{CursorVisibility, Terminal};

impl<B: Backend> Terminal<B> {
    /// Hides the cursor.
    ///
    /// When using [`Terminal::draw`] / [`Terminal::try_draw`], prefer controlling the cursor with
    /// [`Frame::set_cursor_position`]. A later successful [`Terminal::draw`] /
    /// [`Terminal::try_draw`] call may overwrite this change.
    ///
    /// [`Frame::set_cursor_position`]: crate::terminal::Frame::set_cursor_position
    /// [`Terminal::draw`]: crate::terminal::Terminal::draw
    /// [`Terminal::try_draw`]: crate::terminal::Terminal::try_draw
    pub fn hide_cursor(&mut self) -> Result<(), B::Error> {
        self.backend.hide_cursor()?;
        self.cursor_visibility = CursorVisibility::Hidden;
        Ok(())
    }

    /// Shows the cursor.
    ///
    /// When using [`Terminal::draw`] / [`Terminal::try_draw`], prefer controlling the cursor with
    /// [`Frame::set_cursor_position`]. A later successful [`Terminal::draw`] /
    /// [`Terminal::try_draw`] call may overwrite this change.
    ///
    /// Ratatui only sends a show sequence when it doesn't already know the cursor is visible. If
    /// something else hides the cursor without going through Ratatui (for example a child process
    /// run while the app is suspended, or a direct write to stdout), call this method so the
    /// cursor is visible again before the next draw.
    ///
    /// [`Frame::set_cursor_position`]: crate::terminal::Frame::set_cursor_position
    /// [`Terminal::draw`]: crate::terminal::Terminal::draw
    /// [`Terminal::try_draw`]: crate::terminal::Terminal::try_draw
    pub fn show_cursor(&mut self) -> Result<(), B::Error> {
        self.backend.show_cursor()?;
        self.cursor_visibility = CursorVisibility::Visible;
        Ok(())
    }

    /// Gets the current cursor position.
    ///
    /// This queries the backend for the current cursor position and returns it as an `(x, y)`
    /// tuple.
    #[deprecated(
        since = "0.28.0",
        note = "use `get_cursor_position()` instead which returns `Result<Position>`"
    )]
    pub fn get_cursor(&mut self) -> Result<(u16, u16), B::Error> {
        let Position { x, y } = self.get_cursor_position()?;
        Ok((x, y))
    }

    /// Sets the cursor position.
    #[deprecated(
        since = "0.28.0",
        note = "use `set_cursor_position((x, y))` instead which takes `impl Into<Position>`"
    )]
    pub fn set_cursor(&mut self, x: u16, y: u16) -> Result<(), B::Error> {
        self.set_cursor_position(Position { x, y })
    }

    /// Gets the current cursor position.
    ///
    /// This queries the backend for the current cursor position. It is not limited to Ratatui's
    /// last render pass, so direct backend mutations may also affect the returned value.
    ///
    /// When using [`Terminal::draw`] / [`Terminal::try_draw`], prefer controlling the cursor with
    /// [`Frame::set_cursor_position`]. For direct control, see [`Terminal::set_cursor_position`].
    ///
    /// [`Frame::set_cursor_position`]: crate::terminal::Frame::set_cursor_position
    /// [`Terminal::draw`]: crate::terminal::Terminal::draw
    /// [`Terminal::try_draw`]: crate::terminal::Terminal::try_draw
    pub fn get_cursor_position(&mut self) -> Result<Position, B::Error> {
        self.backend.get_cursor_position()
    }

    /// Sets the cursor position.
    ///
    /// This updates the backend cursor and Ratatui's internal cursor tracking. Inline viewports
    /// use that tracking when recomputing the viewport on resize.
    ///
    /// When using [`Terminal::draw`] / [`Terminal::try_draw`], consider using
    /// [`Frame::set_cursor_position`] instead so the cursor is updated as part of the normal
    /// rendering flow. A later successful
    /// [`Terminal::draw`] / [`Terminal::try_draw`] call may overwrite a direct cursor move.
    ///
    /// [`Frame::set_cursor_position`]: crate::terminal::Frame::set_cursor_position
    /// [`Terminal::draw`]: crate::terminal::Terminal::draw
    /// [`Terminal::try_draw`]: crate::terminal::Terminal::try_draw
    pub fn set_cursor_position<P: Into<Position>>(&mut self, position: P) -> Result<(), B::Error> {
        let position = position.into();
        self.backend.set_cursor_position(position)?;
        self.last_known_cursor_pos = position;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::backend::{Backend, TestBackend};
    use crate::layout::Position;
    use crate::terminal::{CursorVisibility, Terminal};

    #[test]
    fn hide_cursor_updates_terminal_state() {
        let backend = TestBackend::new(10, 5);
        let mut terminal = Terminal::new(backend).unwrap();

        terminal.hide_cursor().unwrap();

        assert_eq!(terminal.cursor_visibility, CursorVisibility::Hidden);
        assert!(!terminal.backend().cursor_visible());
    }

    #[test]
    fn show_cursor_updates_terminal_state() {
        let backend = TestBackend::new(10, 5);
        let mut terminal = Terminal::new(backend).unwrap();

        terminal.hide_cursor().unwrap();
        terminal.show_cursor().unwrap();

        assert_eq!(terminal.cursor_visibility, CursorVisibility::Visible);
        assert!(terminal.backend().cursor_visible());
    }

    #[test]
    fn set_cursor_position_updates_backend_and_tracking() {
        let backend = TestBackend::new(10, 5);
        let mut terminal = Terminal::new(backend).unwrap();

        terminal.set_cursor_position((3, 4)).unwrap();

        assert_eq!(terminal.last_known_cursor_pos, Position { x: 3, y: 4 });
        terminal
            .backend_mut()
            .assert_cursor_position(Position { x: 3, y: 4 });
    }

    #[test]
    fn get_cursor_position_queries_backend() {
        let backend = TestBackend::new(10, 5);
        let mut terminal = Terminal::new(backend).unwrap();

        terminal
            .backend_mut()
            .set_cursor_position(Position { x: 7, y: 2 })
            .unwrap();

        assert_eq!(
            terminal.get_cursor_position().unwrap(),
            Position { x: 7, y: 2 }
        );
    }

    #[test]
    fn draw_hides_cursor_while_writing_a_changed_frame() {
        let backend = TestBackend::new(10, 2);
        let mut terminal = Terminal::new(backend).unwrap();

        // First frame: the cursor is unknown to Ratatui, so only a `Show` is sent.
        terminal
            .draw(|frame| {
                frame.render_widget("first", frame.area());
                frame.set_cursor_position((0, 1));
            })
            .unwrap();
        assert_eq!(terminal.backend().hide_cursor_count(), 0);
        assert_eq!(terminal.backend().show_cursor_count(), 1);

        // A changed frame must be written with the cursor hidden, so the caret does not
        // ride across the cells being written, and must be visible again afterwards.
        terminal
            .draw(|frame| {
                frame.render_widget("second", frame.area());
                frame.set_cursor_position((0, 1));
            })
            .unwrap();
        assert_eq!(terminal.backend().hide_cursor_count(), 1);
        assert_eq!(terminal.backend().show_cursor_count(), 2);
        assert!(terminal.backend().cursor_visible());

        // An unchanged frame writes no cells, so the cursor is left untouched.
        terminal
            .draw(|frame| {
                frame.render_widget("second", frame.area());
                frame.set_cursor_position((0, 1));
            })
            .unwrap();
        assert_eq!(terminal.backend().hide_cursor_count(), 1);
        assert_eq!(terminal.backend().show_cursor_count(), 2);
    }

    #[test]
    fn draw_hides_cursor_before_writing_when_apply_buffer_has_no_position() {
        let backend = TestBackend::new(10, 2);
        let mut terminal = Terminal::new(backend).unwrap();

        terminal
            .draw(|frame| {
                frame.render_widget("first", frame.area());
                frame.set_cursor_position((0, 1));
            })
            .unwrap();

        terminal
            .draw(|frame| {
                frame.render_widget("second", frame.area());
            })
            .unwrap();

        // The changed frame was written with the cursor hidden and stays hidden afterwards,
        // matching the `cursor_position = None` contract.
        assert_eq!(terminal.backend().hide_cursor_count(), 1);
        assert_eq!(terminal.backend().show_cursor_count(), 1);
        assert!(!terminal.backend().cursor_visible());
    }

    #[test]
    #[allow(deprecated)]
    fn deprecated_cursor_wrappers_delegate_to_position_apis() {
        let backend = TestBackend::new(10, 5);
        let mut terminal = Terminal::new(backend).unwrap();

        terminal.set_cursor(4, 1).unwrap();

        assert_eq!(terminal.get_cursor().unwrap(), (4, 1));
        assert_eq!(terminal.last_known_cursor_pos, Position { x: 4, y: 1 });
        terminal
            .backend_mut()
            .assert_cursor_position(Position { x: 4, y: 1 });
    }
}
