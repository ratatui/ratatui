//! The [`CrosstermBackend`] and its [`Backend`] implementation.

use std::io::{self, BufWriter, IntoInnerError, Write};

use ratatui_core::backend::{Backend, ClearType, ScrollByRegion, WindowSize};
use ratatui_core::buffer::Cell;
use ratatui_core::layout::{Position, Size};

use crate::cell_writer::CellWriter;
use crate::crossterm::cursor::{Hide, MoveTo, RestorePosition, SavePosition, Show};
use crate::crossterm::style::Print;
use crate::crossterm::terminal::{self, Clear};
use crate::crossterm::{Command, ExecutableCommand, QueueableCommand};
use crate::scroll_region::ScrollInRegion;
use crate::{FromCrossterm, IntoCrossterm};

/// A [`Backend`] implementation that uses [Crossterm] to render to the terminal.
///
/// The `CrosstermBackend` struct is a wrapper around a writer implementing [`Write`], which is
/// used to send commands to the terminal. It provides methods for drawing content, manipulating
/// the cursor, and clearing the terminal screen.
///
/// Most applications should not call the methods on `CrosstermBackend` directly, but will instead
/// use the [`Terminal`] struct, which provides a more ergonomic interface.
///
/// Usually applications will enable raw mode and switch to alternate screen mode after creating
/// a `CrosstermBackend`. This is done by calling [`crossterm::terminal::enable_raw_mode`] and
/// [`crossterm::terminal::EnterAlternateScreen`] (and the corresponding disable/leave functions
/// when the application exits). This is not done automatically by the backend because it is
/// possible that the application may want to use the terminal for other purposes (like showing
/// help text) before entering alternate screen mode.
///
/// # Example
///
/// ```rust,ignore
/// use std::io::{stderr, stdout};
///
/// use crossterm::ExecutableCommand;
/// use crossterm::terminal::{
///     EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
/// };
/// use ratatui::Terminal;
/// use ratatui::backend::CrosstermBackend;
///
/// let mut backend = CrosstermBackend::new(stdout());
/// // or
/// let backend = CrosstermBackend::new(stderr());
/// let mut terminal = Terminal::new(backend)?;
///
/// enable_raw_mode()?;
/// stdout().execute(EnterAlternateScreen)?;
///
/// terminal.clear()?;
/// terminal.draw(|frame| {
///     // -- snip --
/// })?;
///
/// stdout().execute(LeaveAlternateScreen)?;
/// disable_raw_mode()?;
///
/// # std::io::Result::Ok(())
/// ```
///
/// See the [Examples] directory for more examples. See the [`backend`] module documentation
/// for more details on raw mode and alternate screen.
///
/// [`Write`]: std::io::Write
/// [`Terminal`]: https://docs.rs/ratatui/latest/ratatui/struct.Terminal.html
/// [`backend`]: ratatui_core::backend
/// [Crossterm]: https://crates.io/crates/crossterm
/// [Examples]: https://github.com/ratatui/ratatui/tree/main/examples/README.md
/// [`crossterm::terminal::enable_raw_mode`]: crate::crossterm::terminal::enable_raw_mode
/// [`crossterm::terminal::EnterAlternateScreen`]: crate::crossterm::terminal::EnterAlternateScreen
#[derive(Debug, Default, Clone, Eq, PartialEq, Hash)]
pub struct CrosstermBackend<W: Write> {
    /// The writer used to send commands to the terminal.
    writer: W,
}

impl<W> CrosstermBackend<W>
where
    W: Write,
{
    /// Creates a new `CrosstermBackend` with the given writer.
    ///
    /// Most applications will use either [`stdout`](std::io::stdout) or
    /// [`stderr`](std::io::stderr) as writer. See the [FAQ] to determine which one to use.
    ///
    /// [FAQ]: https://ratatui.rs/faq/#should-i-use-stdout-or-stderr
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// use std::io::stdout;
    ///
    /// use ratatui::backend::CrosstermBackend;
    ///
    /// let backend = CrosstermBackend::new(stdout());
    /// ```
    pub const fn new(writer: W) -> Self {
        Self { writer }
    }

    /// Gets the writer.
    #[instability::unstable(
        feature = "backend-writer",
        issue = "https://github.com/ratatui/ratatui/pull/991"
    )]
    pub const fn writer(&self) -> &W {
        &self.writer
    }

    /// Gets the writer as a mutable reference.
    ///
    /// Note: writing to the writer may cause incorrect output after the write. This is due to the
    /// way that the Terminal implements diffing Buffers.
    #[instability::unstable(
        feature = "backend-writer",
        issue = "https://github.com/ratatui/ratatui/pull/991"
    )]
    pub const fn writer_mut(&mut self) -> &mut W {
        &mut self.writer
    }

    /// Writes `command` to the terminal and flushes it.
    fn execute(&mut self, command: impl Command) -> io::Result<()> {
        self.writer.execute(command)?;
        Ok(())
    }
}

impl<W> Write for CrosstermBackend<W>
where
    W: Write,
{
    /// Writes a buffer of bytes to the underlying buffer.
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.writer.write(buf)
    }

    /// Flushes the underlying buffer.
    fn flush(&mut self) -> io::Result<()> {
        self.writer.flush()
    }
}

impl<W> Backend for CrosstermBackend<W>
where
    W: Write,
{
    type Error = io::Error;

    fn draw<'a, I>(&mut self, content: I) -> io::Result<()>
    where
        I: Iterator<Item = (u16, u16, &'a Cell)>,
    {
        // A frame has thousands of small writes. `Stdout` searches each for a newline, which costs
        // more than collecting them first.
        let mut frame = BufWriter::new(&mut self.writer);
        let mut writer = CellWriter::new(&mut frame);
        for (x, y, cell) in content {
            writer.write_cell(x, y, cell)?;
        }
        writer.reset()?;
        frame.into_inner().map_err(IntoInnerError::into_error)?;
        Ok(())
    }

    fn hide_cursor(&mut self) -> io::Result<()> {
        self.execute(Hide)
    }

    fn show_cursor(&mut self) -> io::Result<()> {
        self.execute(Show)
    }

    fn get_cursor_position(&mut self) -> io::Result<Position> {
        crate::crossterm::cursor::position().map(Position::from)
    }

    fn set_cursor_position<P: Into<Position>>(&mut self, position: P) -> io::Result<()> {
        let position = position.into();
        self.execute(MoveTo(position.x, position.y))
    }

    fn save_cursor_position(&mut self) -> io::Result<bool> {
        self.execute(SavePosition)?;
        Ok(true)
    }

    fn restore_cursor_position(&mut self) -> io::Result<()> {
        self.execute(RestorePosition)
    }

    fn clear(&mut self) -> io::Result<()> {
        self.clear_region(ClearType::All)
    }

    fn clear_region(&mut self, clear_type: ClearType) -> io::Result<()> {
        self.execute(Clear(clear_type.into_crossterm()))
    }

    fn append_lines(&mut self, n: u16) -> io::Result<()> {
        for _ in 0..n {
            self.writer.queue(Print("\n"))?;
        }
        self.writer.flush()
    }

    fn size(&self) -> io::Result<Size> {
        terminal::size().map(Size::from)
    }

    fn window_size(&mut self) -> io::Result<WindowSize> {
        terminal::window_size().map(WindowSize::from_crossterm)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.writer.flush()
    }
}

impl<W> ScrollByRegion for CrosstermBackend<W>
where
    W: Write,
{
    fn scroll_region_up(&mut self, region: std::ops::Range<u16>, amount: u16) -> io::Result<()> {
        self.execute(ScrollInRegion::up(region, amount))
    }

    fn scroll_region_down(&mut self, region: std::ops::Range<u16>, amount: u16) -> io::Result<()> {
        self.execute(ScrollInRegion::down(region, amount))
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[test]
    fn save_and_restore_cursor_position_write_escape_sequences() {
        let mut backend = CrosstermBackend::new(Vec::new());

        assert!(backend.save_cursor_position().unwrap());
        backend.restore_cursor_position().unwrap();

        assert_eq!(backend.writer(), b"\x1b7\x1b8");
    }

    #[test]
    fn hide_and_show_cursor_write_escape_sequences() {
        let mut backend = CrosstermBackend::new(Vec::new());

        backend.hide_cursor().unwrap();
        backend.show_cursor().unwrap();

        assert_eq!(backend.writer(), b"\x1b[?25l\x1b[?25h");
    }

    #[test]
    fn set_cursor_position_writes_one_based_row_and_column() {
        let mut backend = CrosstermBackend::new(Vec::new());

        backend.set_cursor_position(Position::new(3, 4)).unwrap();

        assert_eq!(backend.writer(), b"\x1b[5;4H");
    }

    #[rstest]
    #[case(ClearType::All, b"\x1b[2J")]
    #[case(ClearType::AfterCursor, b"\x1b[J")]
    #[case(ClearType::BeforeCursor, b"\x1b[1J")]
    #[case(ClearType::CurrentLine, b"\x1b[2K")]
    #[case(ClearType::UntilNewLine, b"\x1b[K")]
    fn clear_region_writes_escape_sequence(#[case] clear_type: ClearType, #[case] expected: &[u8]) {
        let mut backend = CrosstermBackend::new(Vec::new());

        backend.clear_region(clear_type).unwrap();

        assert_eq!(backend.writer(), expected);
    }

    #[test]
    fn append_lines_writes_newlines() {
        let mut backend = CrosstermBackend::new(Vec::new());

        backend.append_lines(3).unwrap();

        assert_eq!(backend.writer(), b"\n\n\n");
    }

    #[test]
    fn scroll_region_writes_region_scroll_and_reset() {
        let mut backend = CrosstermBackend::new(Vec::new());

        backend.scroll_region_up(2..5, 2).unwrap();
        backend.scroll_region_down(2..5, 1).unwrap();

        assert_eq!(
            backend.writer(),
            b"\x1b[3;5r\x1b[2S\x1b[r\x1b[3;5r\x1b[1T\x1b[r"
        );
    }

    /// A writer that records what was written and how many times it was flushed.
    #[derive(Default)]
    struct RecordingWriter {
        bytes: Vec<u8>,
        flushes: usize,
    }

    impl Write for RecordingWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.bytes.write(buf)
        }

        fn flush(&mut self) -> io::Result<()> {
            self.flushes += 1;
            Ok(())
        }
    }

    #[test]
    fn write_passes_bytes_through_to_the_writer() {
        let mut backend = CrosstermBackend::new(RecordingWriter::default());

        Write::write_all(&mut backend, b"abc").unwrap();
        Write::flush(&mut backend).unwrap();

        assert_eq!(backend.writer().bytes, b"abc");
        assert_eq!(backend.writer().flushes, 1);
    }

    #[test]
    fn backend_flush_flushes_the_writer() {
        let mut backend = CrosstermBackend::new(RecordingWriter::default());

        Backend::flush(&mut backend).unwrap();

        assert_eq!(backend.writer().flushes, 1);
    }

    #[test]
    fn writer_mut_writes_to_the_writer() {
        let mut backend = CrosstermBackend::new(Vec::new());

        backend.writer_mut().extend_from_slice(b"abc");

        assert_eq!(backend.writer(), b"abc");
    }

    #[test]
    fn clear_clears_the_whole_screen() {
        let mut backend = CrosstermBackend::new(Vec::new());

        backend.clear().unwrap();

        assert_eq!(backend.writer(), b"\x1b[2J");
    }

    #[test]
    fn draw_collects_small_writes() {
        /// Counts writes, as each can be a system call.
        struct CountWrites(usize);

        impl Write for CountWrites {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                self.0 += 1;
                Ok(buf.len())
            }

            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        let mut backend = CrosstermBackend::new(CountWrites(0));
        let cells = [Cell::new("a"), Cell::new("b")];

        backend
            .draw([(0, 0, &cells[0]), (5, 1, &cells[1])].into_iter())
            .unwrap();
        Backend::flush(&mut backend).unwrap();

        assert_eq!(backend.writer().0, 1);
    }
}
