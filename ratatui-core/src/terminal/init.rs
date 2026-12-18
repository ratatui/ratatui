use crate::backend::Backend;
use crate::buffer::Buffer;
use crate::layout::Position;
use crate::terminal::inline::compute_inline_size;
use crate::terminal::{CursorVisibility, Terminal, TerminalOptions, Viewport};

impl<B: Backend> Terminal<B> {
    /// Creates a new [`Terminal`] with the given [`Backend`] with a full screen viewport.
    ///
    /// This is a convenience for [`Terminal::with_options`] with [`Viewport::Fullscreen`].
    /// Ratatui initializes two empty buffers sized to the backend's current screen area and treats
    /// future backend size changes as redraw-triggering resizes during render passes.
    ///
    /// After creating a terminal, call [`Terminal::draw`] (or [`Terminal::try_draw`]) in a loop to
    /// render your UI.
    ///
    /// Note that unlike [`ratatui::init`], this does not install a panic hook, so it is
    /// recommended to do that manually when using this function, otherwise any panic messages will
    /// be printed to the alternate screen and the terminal may be left in an unusable state.
    ///
    /// See [how to set up panic hooks](https://ratatui.rs/recipes/apps/panic-hooks/) and
    /// [`better-panic` example](https://ratatui.rs/recipes/apps/better-panic/) for more
    /// information.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # #![allow(unexpected_cfgs)]
    /// # #[cfg(feature = "crossterm")]
    /// # {
    /// use std::io::stdout;
    ///
    /// use ratatui::Terminal;
    /// use ratatui::backend::CrosstermBackend;
    ///
    /// let backend = CrosstermBackend::new(stdout());
    /// let _terminal = Terminal::new(backend)?;
    ///
    /// // Optionally set up a panic hook to restore the terminal on panic.
    /// let old_hook = std::panic::take_hook();
    /// std::panic::set_hook(Box::new(move |info| {
    ///     ratatui::restore();
    ///     old_hook(info);
    /// }));
    /// # }
    /// # #[cfg(not(feature = "crossterm"))]
    /// # {
    /// # use ratatui_core::{backend::TestBackend, terminal::Terminal};
    /// # let backend = TestBackend::new(10, 10);
    /// # let _terminal = Terminal::new(backend)?;
    /// # }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// [`ratatui::init`]: https://docs.rs/ratatui/latest/ratatui/fn.init.html
    pub fn new(backend: B) -> Result<Self, B::Error> {
        Self::with_options(
            backend,
            TerminalOptions {
                viewport: Viewport::Fullscreen,
                ..Default::default()
            },
        )
    }

    /// Creates a new [`Terminal`] with the given [`Backend`] and [`TerminalOptions`].
    ///
    /// The viewport determines what area is exposed to widgets via [`Frame::area`] and how Ratatui
    /// keeps its internal buffers synchronized with the backend. See [`Viewport`] for an overview
    /// of the available modes.
    ///
    /// For viewport behavior after initialization, see [`Terminal::resize`] and
    /// [`Terminal::autoresize`].
    ///
    /// [`Frame::area`]: crate::terminal::Frame::area
    /// [`Terminal::autoresize`]: crate::terminal::Terminal::autoresize
    /// [`Terminal::resize`]: crate::terminal::Terminal::resize
    ///
    /// After creating a terminal, call [`Terminal::draw`] (or [`Terminal::try_draw`]) in a loop to
    /// render your UI.
    ///
    /// Resize behavior depends on the selected viewport:
    ///
    /// - [`Viewport::Fullscreen`] and [`Viewport::Inline`] are automatically resized during
    ///   [`Terminal::draw`] / [`Terminal::try_draw`] (via [`Terminal::autoresize`]).
    /// - [`Viewport::Fixed`] is not automatically resized; call [`Terminal::resize`] if the region
    ///   should change.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # #![allow(unexpected_cfgs)]
    /// # #[cfg(feature = "crossterm")]
    /// # {
    /// use std::io::stdout;
    ///
    /// use ratatui::backend::CrosstermBackend;
    /// use ratatui::layout::Rect;
    /// use ratatui::{Terminal, TerminalOptions, Viewport};
    ///
    /// let backend = CrosstermBackend::new(stdout());
    /// let viewport = Viewport::Fixed(Rect::new(0, 0, 10, 10));
    /// let _terminal = Terminal::with_options(backend, TerminalOptions { viewport, ..Default::default() })?;
    /// # }
    /// # #[cfg(not(feature = "crossterm"))]
    /// # {
    /// # use ratatui_core::{
    /// #     backend::TestBackend,
    /// #     layout::Rect,
    /// #     terminal::{Terminal, TerminalOptions, Viewport},
    /// # };
    /// # let backend = TestBackend::new(10, 10);
    /// # let viewport = Viewport::Fixed(Rect::new(0, 0, 10, 10));
    /// # let _terminal = Terminal::with_options(backend, TerminalOptions { viewport, ..Default::default() })?;
    /// # }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// When the viewport is [`Viewport::Inline`], Ratatui anchors the viewport to the current
    /// cursor row at initialization time (always starting at column 0). Ratatui may append lines
    /// and thereby scroll the terminal to make enough room for the requested height so the
    /// viewport stays fully visible.
    pub fn with_options(backend: B, options: TerminalOptions) -> Result<Self, B::Error> {
        Self::with_options_inner(backend, options, None)
    }

    /// Creates a new [`Terminal`] with a known cursor position and the given options.
    ///
    /// This is useful with [`Viewport::Inline`] when querying the backend for the cursor position
    /// would race with an input event stream that reads from the same terminal. The supplied
    /// position must be the cursor's current position before the terminal is initialized. For
    /// other viewport types, this behaves like [`Terminal::with_options`].
    ///
    /// ```rust
    /// use ratatui_core::backend::TestBackend;
    /// use ratatui_core::layout::Position;
    /// use ratatui_core::terminal::{Terminal, TerminalOptions, Viewport};
    ///
    /// let options = TerminalOptions {
    ///     viewport: Viewport::Inline(4),
    ///     ..Default::default()
    /// };
    /// let terminal =
    ///     Terminal::with_cursor_position(TestBackend::new(80, 24), options, Position { x: 0, y: 3 })?;
    /// # Ok::<(), core::convert::Infallible>(())
    /// ```
    pub fn with_cursor_position(
        backend: B,
        options: TerminalOptions,
        cursor_position: Position,
    ) -> Result<Self, B::Error> {
        Self::with_options_inner(backend, options, Some(cursor_position))
    }

    fn with_options_inner(
        mut backend: B,
        options: TerminalOptions,
        inline_cursor_position: Option<Position>,
    ) -> Result<Self, B::Error> {
        let area = match options.viewport {
            Viewport::Fullscreen | Viewport::Inline(_) => backend.size()?.into(),
            Viewport::Fixed(area) => area,
        };
        let (viewport_area, cursor_pos) = match options.viewport {
            Viewport::Fullscreen => (area, Position::ORIGIN),
            Viewport::Inline(height) => compute_inline_size(
                &mut backend,
                height,
                area.as_size(),
                0,
                inline_cursor_position,
            )?,
            Viewport::Fixed(area) => (area, area.as_position()),
        };
        Ok(Self {
            backend,
            buffers: [Buffer::empty(viewport_area), Buffer::empty(viewport_area)],
            current: 0,
            cursor_visibility: CursorVisibility::Unknown,
            viewport: options.viewport,
            viewport_area,
            last_known_area: area,
            last_known_cursor_pos: cursor_pos,
            frame_count: 0,
            synchronized_output: options.synchronized_output,
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::backend::{Backend, TestBackend};
    use crate::layout::{Position, Rect};
    use crate::terminal::{CursorVisibility, Terminal, TerminalOptions, Viewport};

    #[test]
    fn new_fullscreen_initializes_state() {
        let backend = TestBackend::new(10, 5);
        let terminal = Terminal::new(backend).unwrap();

        assert_eq!(terminal.viewport, Viewport::Fullscreen);
        assert_eq!(terminal.viewport_area, Rect::new(0, 0, 10, 5));
        assert_eq!(terminal.last_known_area, Rect::new(0, 0, 10, 5));
        assert_eq!(terminal.last_known_cursor_pos, Position::ORIGIN);
        assert_eq!(terminal.current, 0);
        assert_eq!(terminal.cursor_visibility, CursorVisibility::Unknown);
        assert_eq!(terminal.frame_count, 0);
        assert_eq!(terminal.buffers[0].area, terminal.viewport_area);
        assert_eq!(terminal.buffers[1].area, terminal.viewport_area);
    }

    #[test]
    fn with_options_fixed_uses_fixed_area() {
        let backend = TestBackend::new(10, 10);
        let viewport = Viewport::Fixed(Rect::new(2, 3, 5, 4));
        let terminal = Terminal::with_options(
            backend,
            TerminalOptions {
                viewport: viewport.clone(),
                ..Default::default()
            },
        )
        .unwrap();

        assert_eq!(terminal.viewport, viewport);
        assert_eq!(terminal.viewport_area, Rect::new(2, 3, 5, 4));
        assert_eq!(terminal.last_known_area, Rect::new(2, 3, 5, 4));
        assert_eq!(terminal.last_known_cursor_pos, Position { x: 2, y: 3 });
        assert_eq!(terminal.buffers[0].area, terminal.viewport_area);
        assert_eq!(terminal.buffers[1].area, terminal.viewport_area);
    }

    #[test]
    fn with_options_inline_anchors_to_cursor_when_space_available() {
        let mut backend = TestBackend::new(10, 10);
        backend
            .set_cursor_position(Position { x: 0, y: 3 })
            .unwrap();

        let terminal = Terminal::with_options(
            backend,
            TerminalOptions {
                viewport: Viewport::Inline(4),
                ..Default::default()
            },
        )
        .unwrap();

        assert_eq!(terminal.viewport_area, Rect::new(0, 3, 10, 4));
        assert_eq!(terminal.last_known_cursor_pos, Position { x: 0, y: 3 });
    }

    #[test]
    fn with_cursor_position_uses_supplied_position() {
        let backend = TestBackend::new(10, 10);
        let terminal = Terminal::with_cursor_position(
            backend,
            TerminalOptions {
                viewport: Viewport::Inline(4),
                ..Default::default()
            },
            Position { x: 0, y: 3 },
        )
        .unwrap();

        assert_eq!(terminal.viewport_area, Rect::new(0, 3, 10, 4));
        assert_eq!(terminal.last_known_cursor_pos, Position { x: 0, y: 3 });
        // `TestBackend::append_lines` queries its own cursor position once. Initialization must
        // not make an additional query to discover the supplied position.
        assert_eq!(terminal.backend().cursor_position_query_count(), 1);
    }

    #[test]
    fn with_options_inline_shifts_up_when_near_bottom() {
        let mut backend = TestBackend::new(10, 10);
        backend
            .set_cursor_position(Position { x: 0, y: 8 })
            .unwrap();

        let terminal = Terminal::with_options(
            backend,
            TerminalOptions {
                viewport: Viewport::Inline(4),
                ..Default::default()
            },
        )
        .unwrap();

        assert_eq!(terminal.viewport_area, Rect::new(0, 6, 10, 4));
        assert_eq!(terminal.last_known_cursor_pos, Position { x: 0, y: 8 });
    }

    #[test]
    fn with_options_inline_clamps_height_to_terminal() {
        let mut backend = TestBackend::new(10, 3);
        backend
            .set_cursor_position(Position { x: 0, y: 0 })
            .unwrap();

        let terminal = Terminal::with_options(
            backend,
            TerminalOptions {
                viewport: Viewport::Inline(10),
                ..Default::default()
            },
        )
        .unwrap();

        assert_eq!(terminal.viewport_area, Rect::new(0, 0, 10, 3));
    }
}
