// show the feature flags in the generated documentation
#![cfg_attr(docsrs, feature(doc_cfg))]
#![doc(
    html_logo_url = "https://raw.githubusercontent.com/ratatui/ratatui/main/assets/logo.png",
    html_favicon_url = "https://raw.githubusercontent.com/ratatui/ratatui/main/assets/favicon.ico"
)]
#![warn(missing_docs)]
//! This crate provides [`CrosstermBackend`], an implementation of the [`Backend`] trait for the
//! [Ratatui] library. It uses the [Crossterm] library for all terminal manipulation.
//!
//! Most application authors should start with the main [`ratatui`] crate, which re-exports this
//! backend and provides higher-level setup helpers. Reach for `ratatui-crossterm` directly when
//! you need to depend on the backend crate itself, choose the Crossterm version explicitly, or
//! integrate with Crossterm APIs beyond Ratatui's higher-level surface.
//!
//! # Crossterm Version and Re-export
//!
//! `ratatui-crossterm` requires you to specify a version of the [Crossterm] library to be used.
//! This is managed via feature flags. The highest enabled feature flag of the available
//! `crossterm_0_xx` features (e.g., `crossterm_0_28`, `crossterm_0_29`) takes precedence. These
//! features determine which version of Crossterm is compiled and used by the backend. Feature
//! unification may mean that any crate in your dependency graph that chooses to depend on a
//! specific version of Crossterm may be affected by the feature flags you enable.
//!
//! Ratatui will support at least the two most recent versions of Crossterm (though we may increase
//! this if crossterm release cadence increases). We will remove support for older versions in major
//! (0.x) releases of `ratatui-crossterm`, and we may add support for newer versions in minor
//! (0.x.y) releases.
//!
//! To promote interoperability within the [Ratatui] ecosystem, the selected Crossterm crate is
//! re-exported as `ratatui_crossterm::crossterm`. This re-export is essential for authors of widget
//! libraries or any applications that need to perform direct Crossterm operations while ensuring
//! compatibility with the version used by `ratatui-crossterm`. By using
//! `ratatui_crossterm::crossterm` for such operations, developers can avoid version conflicts and
//! ensure that all parts of their application use a consistent set of Crossterm types and
//! functions.
//!
//! For example, if your application's `Cargo.toml` enables the `crossterm_0_29` feature for
//! `ratatui-crossterm`, then any code using `ratatui_crossterm::crossterm` will refer to the 0.29
//! version of Crossterm.
//!
//! For more information on how to use the backend, see the documentation for the
//! [`CrosstermBackend`] struct.
//!
//! [Ratatui]: https://ratatui.rs
//! [Crossterm]: https://crates.io/crates/crossterm
//! [`Backend`]: ratatui_core::backend::Backend
//!
//! # Crate Organization
//!
//! `ratatui-crossterm` is part of the Ratatui workspace that was modularized in version 0.30.0.
//! This crate provides the [Crossterm] backend implementation for Ratatui.
//!
//! **When to use `ratatui-crossterm`:**
//!
//! - You want to depend on the Crossterm backend crate directly
//! - You need fine-grained control over the selected Crossterm version
//! - You integrate with Crossterm APIs alongside Ratatui and want the re-exported
//!   `ratatui_crossterm::crossterm` path
//!
//! **When to use the main [`ratatui`] crate:**
//!
//! - Building applications
//! - You want the common Ratatui path that already includes the Crossterm backend by default
//! - You want the backend and higher-level terminal setup in one crate
//!
//! For detailed information about the workspace organization, see [ARCHITECTURE.md].
//!
//! [`ratatui`]: https://crates.io/crates/ratatui
//! [ARCHITECTURE.md]: https://github.com/ratatui/ratatui/blob/main/ARCHITECTURE.md
#![cfg_attr(feature = "document-features", doc = "\n## Features")]
#![cfg_attr(feature = "document-features", doc = document_features::document_features!())]

use std::io::{self, Write};

use crossterm::cursor::{Hide, MoveTo, RestorePosition, SavePosition, Show};
#[cfg(feature = "underline-color")]
use crossterm::style::SetUnderlineColor;
use crossterm::style::{
    Attribute as CrosstermAttribute, Attributes as CrosstermAttributes, Color as CrosstermColor,
    Colors as CrosstermColors, ContentStyle, Print, SetAttribute, SetBackgroundColor, SetColors,
    SetForegroundColor,
};
use crossterm::terminal::{self, Clear};
use crossterm::{execute, queue};

cfg_if::cfg_if! {
    // Re-export the selected Crossterm crate making sure to choose the latest version. We do this
    // to make it possible to easily enable all features when compiling `ratatui-crossterm`.
    if #[cfg(feature = "crossterm_0_29")] {
        pub use crossterm_0_29 as crossterm;
    } else if #[cfg(feature = "crossterm_0_28")] {
        pub use crossterm_0_28 as crossterm;
    } else {
        compile_error!(
            "At least one crossterm feature must be enabled. See the crate docs for more information."
        );
    }
}
// With both versions enabled, 0.29 is re-exported above and 0.28 would otherwise trip cargo's
// unused_dependencies lint.
#[cfg(all(feature = "crossterm_0_28", feature = "crossterm_0_29"))]
use crossterm_0_28 as _;
use ratatui_core::backend::{Backend, ClearType, ScrollByRegion, WindowSize};
use ratatui_core::buffer::{Cell, CellDiffOption, CellWidth};
use ratatui_core::layout::{Position, Size};
use ratatui_core::style::{Color, Modifier, Style};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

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

fn width_is_uncertain(symbol: &str, width: u16, forced_width: bool) -> (bool, bool) {
    if symbol.len() == 1 && matches!(symbol.as_bytes()[0], b' '..=b'~') {
        return (false, false);
    }

    let mut chars = symbol.chars();
    match (chars.next(), chars.next()) {
        (Some(character), None) => {
            let ambiguous =
                UnicodeWidthChar::width(character) != UnicodeWidthChar::width_cjk(character);
            (ambiguous, ambiguous)
        }
        (Some(first), Some(_)) => {
            let first_width = UnicodeWidthChar::width(first).unwrap_or(0);
            let symbol_width = if forced_width {
                UnicodeWidthStr::width(symbol)
            } else {
                usize::from(width)
            };
            let ambiguous_grapheme = !forced_width
                && UnicodeWidthStr::width(symbol) == usize::from(width)
                && UnicodeWidthStr::width(symbol) != UnicodeWidthStr::width_cjk(symbol)
                && UnicodeWidthChar::width(first) != UnicodeWidthChar::width_cjk(first)
                && symbol
                    .chars()
                    .skip(1)
                    .all(|character| UnicodeWidthChar::width(character) == Some(0));
            (
                (forced_width && symbol_width != usize::from(width))
                    || symbol_width > first_width
                    || symbol.contains('\u{FE0F}')
                    || symbol
                        .chars()
                        .filter(|character| {
                            UnicodeWidthChar::width(*character).is_some_and(|width| width > 0)
                        })
                        .take(2)
                        .count()
                        > 1
                    || symbol_width != UnicodeWidthStr::width_cjk(symbol),
                ambiguous_grapheme,
            )
        }
        (None, _) => (false, false),
    }
}

fn bounded_padding_width(cell_width: u16, x: u16, terminal_width: Option<u16>) -> u16 {
    let remaining_columns = terminal_width.map_or(cell_width, |columns| columns.saturating_sub(x));
    cell_width.min(remaining_columns)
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
        let mut fg = Color::Reset;
        let mut bg = Color::Reset;
        #[cfg(feature = "underline-color")]
        let mut underline_color = Color::Reset;
        let mut modifier = Modifier::empty();
        // Logical position and width of the last cell in the natural stream.
        let mut last: Option<(Position, u16)> = None;
        // An ambiguous grapheme may advance the real terminal cursor beyond its buffer column.
        let mut natural_stream = false;
        let mut last_written_position: Option<(u16, u16)> = None;
        let mut terminal_width_checked = false;
        let mut terminal_width = None;
        for (x, y, cell) in content {
            // Keep an uninterrupted natural write stream after ambiguous graphemes: the terminal
            // may have advanced beyond the buffer column, so moving back can overwrite a glyph.
            let follows_last =
                matches!(last, Some((p, w)) if p.x.checked_add(w) == Some(x) && y == p.y);
            if !follows_last {
                queue!(self.writer, MoveTo(x, y))?;
                natural_stream = false;
            }
            let width = cell.cell_width();
            let symbol = cell.symbol();
            let forced_width = matches!(cell.diff_option, CellDiffOption::ForcedWidth(_));
            // Terminals can shape graphemes to a width different from unicode-width reports.
            let (uncertain_width, ambiguous_grapheme) =
                width_is_uncertain(symbol, width, forced_width);
            let contains_control = symbol.chars().any(char::is_control);

            // Ambiguous graphemes can move the real cursor beyond the buffer's expected column.
            // Keep writing naturally until a gap or row change makes an explicit MoveTo necessary.
            natural_stream |= ambiguous_grapheme;
            // An ambiguous-width glyph remains part of the natural stream, but a different
            // uncertain-width grapheme can end at either column. Drop the cursor anchor after the
            // latter so the next update is explicitly positioned.
            last = (!uncertain_width || ambiguous_grapheme).then_some((Position { x, y }, width));
            if cell.modifier != modifier {
                let diff = ModifierDiff {
                    from: modifier,
                    to: cell.modifier,
                };
                diff.queue(&mut self.writer)?;
                modifier = cell.modifier;
            }
            if cell.fg != fg || cell.bg != bg {
                queue!(
                    self.writer,
                    SetColors(CrosstermColors::new(
                        cell.fg.into_crossterm(),
                        cell.bg.into_crossterm(),
                    ))
                )?;
                fg = cell.fg;
                bg = cell.bg;
            }
            #[cfg(feature = "underline-color")]
            if cell.underline_color != underline_color {
                let color = cell.underline_color.into_crossterm();
                queue!(self.writer, SetUnderlineColor(color))?;
                underline_color = cell.underline_color;
            }

            // Forced-width cells can contain stateful escape sequences. Printing spaces before
            // them could change what the sequence does, so only clear reserved columns for text.
            // Escape/control payloads can have terminal side effects, so padding before them
            // would change what the payload does.
            let trailing_cell_was_updated = x
                .checked_add(1)
                .is_some_and(|trailing_x| last_written_position == Some((trailing_x, y)));
            if uncertain_width
                && !natural_stream
                && !ambiguous_grapheme
                && !forced_width
                && !contains_control
                && !trailing_cell_was_updated
            {
                if !terminal_width_checked {
                    terminal_width = terminal::size()
                        .ok()
                        .map(|(columns, _)| columns)
                        .filter(|columns| *columns > 0);
                    terminal_width_checked = true;
                }
                for _ in 0..bounded_padding_width(width, x, terminal_width) {
                    queue!(self.writer, Print(' '))?;
                }
                queue!(self.writer, MoveTo(x, y))?;
            }
            queue!(self.writer, Print(symbol))?;
            last_written_position = Some((x, y));
        }

        #[cfg(feature = "underline-color")]
        return queue!(
            self.writer,
            SetForegroundColor(CrosstermColor::Reset),
            SetBackgroundColor(CrosstermColor::Reset),
            SetUnderlineColor(CrosstermColor::Reset),
            SetAttribute(CrosstermAttribute::Reset),
        );
        #[cfg(not(feature = "underline-color"))]
        return queue!(
            self.writer,
            SetForegroundColor(CrosstermColor::Reset),
            SetBackgroundColor(CrosstermColor::Reset),
            SetAttribute(CrosstermAttribute::Reset),
        );
    }

    fn hide_cursor(&mut self) -> io::Result<()> {
        execute!(self.writer, Hide)
    }

    fn show_cursor(&mut self) -> io::Result<()> {
        execute!(self.writer, Show)
    }

    fn get_cursor_position(&mut self) -> io::Result<Position> {
        crossterm::cursor::position()
            .map(|(x, y)| Position { x, y })
            .map_err(io::Error::other)
    }

    fn set_cursor_position<P: Into<Position>>(&mut self, position: P) -> io::Result<()> {
        let Position { x, y } = position.into();
        execute!(self.writer, MoveTo(x, y))
    }

    fn save_cursor_position(&mut self) -> io::Result<bool> {
        execute!(self.writer, SavePosition)?;
        Ok(true)
    }

    fn restore_cursor_position(&mut self) -> io::Result<()> {
        execute!(self.writer, RestorePosition)
    }

    fn clear(&mut self) -> io::Result<()> {
        self.clear_region(ClearType::All)
    }

    fn clear_region(&mut self, clear_type: ClearType) -> io::Result<()> {
        execute!(
            self.writer,
            Clear(match clear_type {
                ClearType::All => crossterm::terminal::ClearType::All,
                ClearType::AfterCursor => crossterm::terminal::ClearType::FromCursorDown,
                ClearType::BeforeCursor => crossterm::terminal::ClearType::FromCursorUp,
                ClearType::CurrentLine => crossterm::terminal::ClearType::CurrentLine,
                ClearType::UntilNewLine => crossterm::terminal::ClearType::UntilNewLine,
            })
        )
    }

    fn append_lines(&mut self, n: u16) -> io::Result<()> {
        for _ in 0..n {
            queue!(self.writer, Print("\n"))?;
        }
        self.writer.flush()
    }

    fn size(&self) -> io::Result<Size> {
        let (width, height) = terminal::size()?;
        Ok(Size { width, height })
    }

    fn window_size(&mut self) -> io::Result<WindowSize> {
        let crossterm::terminal::WindowSize {
            columns,
            rows,
            width,
            height,
        } = terminal::window_size()?;
        Ok(WindowSize {
            columns_rows: Size {
                width: columns,
                height: rows,
            },
            pixels: Size { width, height },
        })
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
        queue!(
            self.writer,
            ScrollUpInRegion {
                first_row: region.start,
                last_row: region.end.saturating_sub(1),
                lines_to_scroll: amount,
            }
        )?;
        self.writer.flush()
    }

    fn scroll_region_down(&mut self, region: std::ops::Range<u16>, amount: u16) -> io::Result<()> {
        queue!(
            self.writer,
            ScrollDownInRegion {
                first_row: region.start,
                last_row: region.end.saturating_sub(1),
                lines_to_scroll: amount,
            }
        )?;
        self.writer.flush()
    }
}

/// A trait for converting a Ratatui type to a Crossterm type.
///
/// This trait is needed for avoiding the orphan rule when implementing `From` for crossterm types
/// once these are moved to a separate crate.
pub trait IntoCrossterm<C> {
    /// Converts the ratatui type to a crossterm type.
    fn into_crossterm(self) -> C;
}

/// A trait for converting a Crossterm type to a Ratatui type.
///
/// This trait is needed for avoiding the orphan rule when implementing `From` for crossterm types
/// once these are moved to a separate crate.
pub trait FromCrossterm<C> {
    /// Converts the crossterm type to a ratatui type.
    fn from_crossterm(value: C) -> Self;
}

impl IntoCrossterm<CrosstermColor> for Color {
    fn into_crossterm(self) -> CrosstermColor {
        match self {
            Self::Reset => CrosstermColor::Reset,
            Self::Black => CrosstermColor::Black,
            Self::Red => CrosstermColor::DarkRed,
            Self::Green => CrosstermColor::DarkGreen,
            Self::Yellow => CrosstermColor::DarkYellow,
            Self::Blue => CrosstermColor::DarkBlue,
            Self::Magenta => CrosstermColor::DarkMagenta,
            Self::Cyan => CrosstermColor::DarkCyan,
            Self::Gray => CrosstermColor::Grey,
            Self::DarkGray => CrosstermColor::DarkGrey,
            Self::LightRed => CrosstermColor::Red,
            Self::LightGreen => CrosstermColor::Green,
            Self::LightBlue => CrosstermColor::Blue,
            Self::LightYellow => CrosstermColor::Yellow,
            Self::LightMagenta => CrosstermColor::Magenta,
            Self::LightCyan => CrosstermColor::Cyan,
            Self::White => CrosstermColor::White,
            Self::Indexed(i) => CrosstermColor::AnsiValue(i),
            Self::Rgb(r, g, b) => CrosstermColor::Rgb { r, g, b },
        }
    }
}

impl IntoCrossterm<ContentStyle> for Style {
    fn into_crossterm(mut self) -> ContentStyle {
        self = Self::new().patch(self);
        let mut attributes = CrosstermAttributes::default();

        // Add modifiers
        if self.add_modifier.contains(Modifier::BOLD) {
            attributes.set(CrosstermAttribute::Bold);
        }
        if self.add_modifier.contains(Modifier::DIM) {
            attributes.set(CrosstermAttribute::Dim);
        }
        if self.add_modifier.contains(Modifier::ITALIC) {
            attributes.set(CrosstermAttribute::Italic);
        }
        if self.add_modifier.contains(Modifier::UNDERLINED) {
            attributes.set(CrosstermAttribute::Underlined);
        }
        if self.add_modifier.contains(Modifier::UNDER_CURLED) {
            attributes.set(CrosstermAttribute::Undercurled);
        }
        if self.add_modifier.contains(Modifier::DOUBLE_UNDERLINED) {
            attributes.set(CrosstermAttribute::DoubleUnderlined);
        }
        if self.add_modifier.contains(Modifier::UNDER_DOTTED) {
            attributes.set(CrosstermAttribute::Underdotted);
        }
        if self.add_modifier.contains(Modifier::UNDER_DASHED) {
            attributes.set(CrosstermAttribute::Underdashed);
        }
        if self.add_modifier.contains(Modifier::SLOW_BLINK) {
            attributes.set(CrosstermAttribute::SlowBlink);
        }
        if self.add_modifier.contains(Modifier::RAPID_BLINK) {
            attributes.set(CrosstermAttribute::RapidBlink);
        }
        if self.add_modifier.contains(Modifier::REVERSED) {
            attributes.set(CrosstermAttribute::Reverse);
        }
        if self.add_modifier.contains(Modifier::HIDDEN) {
            attributes.set(CrosstermAttribute::Hidden);
        }
        if self.add_modifier.contains(Modifier::CROSSED_OUT) {
            attributes.set(CrosstermAttribute::CrossedOut);
        }

        // Sub modifiers (remove modifiers)
        if self.sub_modifier.contains(Modifier::BOLD) {
            attributes.set(CrosstermAttribute::NoBold);
        }
        if self.sub_modifier.contains(Modifier::DIM) {
            attributes.set(CrosstermAttribute::NormalIntensity);
        }
        if self.sub_modifier.contains(Modifier::ITALIC) {
            attributes.set(CrosstermAttribute::NoItalic);
        }
        if self.add_modifier & Modifier::ALL_UNDERLINES == Modifier::empty()
            && self.sub_modifier & Modifier::ALL_UNDERLINES != Modifier::empty()
        {
            attributes.set(CrosstermAttribute::NoUnderline);
        }
        if self.sub_modifier.contains(Modifier::SLOW_BLINK)
            || self.sub_modifier.contains(Modifier::RAPID_BLINK)
        {
            attributes.set(CrosstermAttribute::NoBlink);
        }
        if self.sub_modifier.contains(Modifier::REVERSED) {
            attributes.set(CrosstermAttribute::NoReverse);
        }
        if self.sub_modifier.contains(Modifier::HIDDEN) {
            attributes.set(CrosstermAttribute::NoHidden);
        }
        if self.sub_modifier.contains(Modifier::CROSSED_OUT) {
            attributes.set(CrosstermAttribute::NotCrossedOut);
        }

        ContentStyle {
            foreground_color: self.fg.map(IntoCrossterm::into_crossterm),
            background_color: self.bg.map(IntoCrossterm::into_crossterm),
            #[cfg(feature = "underline-color")]
            underline_color: self.underline_color.map(IntoCrossterm::into_crossterm),
            #[cfg(not(feature = "underline-color"))]
            underline_color: None,
            attributes,
        }
    }
}

impl FromCrossterm<CrosstermColor> for Color {
    fn from_crossterm(value: CrosstermColor) -> Self {
        match value {
            CrosstermColor::Reset => Self::Reset,
            CrosstermColor::Black => Self::Black,
            CrosstermColor::DarkRed => Self::Red,
            CrosstermColor::DarkGreen => Self::Green,
            CrosstermColor::DarkYellow => Self::Yellow,
            CrosstermColor::DarkBlue => Self::Blue,
            CrosstermColor::DarkMagenta => Self::Magenta,
            CrosstermColor::DarkCyan => Self::Cyan,
            CrosstermColor::Grey => Self::Gray,
            CrosstermColor::DarkGrey => Self::DarkGray,
            CrosstermColor::Red => Self::LightRed,
            CrosstermColor::Green => Self::LightGreen,
            CrosstermColor::Blue => Self::LightBlue,
            CrosstermColor::Yellow => Self::LightYellow,
            CrosstermColor::Magenta => Self::LightMagenta,
            CrosstermColor::Cyan => Self::LightCyan,
            CrosstermColor::White => Self::White,
            CrosstermColor::Rgb { r, g, b } => Self::Rgb(r, g, b),
            CrosstermColor::AnsiValue(v) => Self::Indexed(v),
        }
    }
}

/// The `ModifierDiff` struct is used to calculate the difference between two `Modifier`
/// values. This is useful when updating the terminal display, as it allows for more
/// efficient updates by only sending the necessary changes.
struct ModifierDiff {
    pub from: Modifier,
    pub to: Modifier,
}

impl ModifierDiff {
    fn queue<W>(self, mut w: W) -> io::Result<()>
    where
        W: io::Write,
    {
        let removed = self.from - self.to;
        if removed.contains(Modifier::REVERSED) {
            queue!(w, SetAttribute(CrosstermAttribute::NoReverse))?;
        }

        let reset_intensity = removed.contains(Modifier::BOLD) || removed.contains(Modifier::DIM);
        if reset_intensity {
            // Bold and Dim are both reset by applying the Normal intensity
            queue!(w, SetAttribute(CrosstermAttribute::NormalIntensity))?;

            // The remaining Bold and Dim attributes must be
            // reapplied after the intensity reset above.
            if self.to.contains(Modifier::DIM) {
                queue!(w, SetAttribute(CrosstermAttribute::Dim))?;
            }

            if self.to.contains(Modifier::BOLD) {
                queue!(w, SetAttribute(CrosstermAttribute::Bold))?;
            }
        }

        if removed.contains(Modifier::ITALIC) {
            queue!(w, SetAttribute(CrosstermAttribute::NoItalic))?;
        }
        if (removed & Modifier::ALL_UNDERLINES) != Modifier::empty() {
            queue!(w, SetAttribute(CrosstermAttribute::NoUnderline))?;
        }
        if removed.contains(Modifier::CROSSED_OUT) {
            queue!(w, SetAttribute(CrosstermAttribute::NotCrossedOut))?;
        }
        if removed.contains(Modifier::HIDDEN) {
            queue!(w, SetAttribute(CrosstermAttribute::NoHidden))?;
        }
        if removed.contains(Modifier::SLOW_BLINK) || removed.contains(Modifier::RAPID_BLINK) {
            queue!(w, SetAttribute(CrosstermAttribute::NoBlink))?;
        }

        let added = self.to - self.from;
        if added.contains(Modifier::REVERSED) {
            queue!(w, SetAttribute(CrosstermAttribute::Reverse))?;
        }
        if added.contains(Modifier::BOLD) && !reset_intensity {
            queue!(w, SetAttribute(CrosstermAttribute::Bold))?;
        }
        if added.contains(Modifier::ITALIC) {
            queue!(w, SetAttribute(CrosstermAttribute::Italic))?;
        }
        if added.contains(Modifier::UNDERLINED) {
            queue!(w, SetAttribute(CrosstermAttribute::Underlined))?;
        }
        if added.contains(Modifier::UNDER_CURLED) {
            queue!(w, SetAttribute(CrosstermAttribute::Undercurled))?;
        }
        if added.contains(Modifier::DOUBLE_UNDERLINED) {
            queue!(w, SetAttribute(CrosstermAttribute::DoubleUnderlined))?;
        }
        if added.contains(Modifier::UNDER_DOTTED) {
            queue!(w, SetAttribute(CrosstermAttribute::Underdotted))?;
        }
        if added.contains(Modifier::UNDER_DASHED) {
            queue!(w, SetAttribute(CrosstermAttribute::Underdashed))?;
        }
        if added.contains(Modifier::DIM) && !reset_intensity {
            queue!(w, SetAttribute(CrosstermAttribute::Dim))?;
        }
        if added.contains(Modifier::CROSSED_OUT) {
            queue!(w, SetAttribute(CrosstermAttribute::CrossedOut))?;
        }
        if added.contains(Modifier::HIDDEN) {
            queue!(w, SetAttribute(CrosstermAttribute::Hidden))?;
        }
        if added.contains(Modifier::SLOW_BLINK) {
            queue!(w, SetAttribute(CrosstermAttribute::SlowBlink))?;
        }
        if added.contains(Modifier::RAPID_BLINK) {
            queue!(w, SetAttribute(CrosstermAttribute::RapidBlink))?;
        }

        Ok(())
    }
}

impl FromCrossterm<CrosstermAttribute> for Modifier {
    fn from_crossterm(value: CrosstermAttribute) -> Self {
        // `Attribute*s*` (note the *s*) contains multiple `Attribute` We convert `Attribute` to
        // `Attribute*s*` (containing only 1 value) to avoid implementing the conversion again
        Self::from_crossterm(CrosstermAttributes::from(value))
    }
}

impl FromCrossterm<CrosstermAttributes> for Modifier {
    fn from_crossterm(value: CrosstermAttributes) -> Self {
        let mut res = Self::empty();
        if value.has(CrosstermAttribute::Bold) {
            res |= Self::BOLD;
        }
        if value.has(CrosstermAttribute::Dim) {
            res |= Self::DIM;
        }
        if value.has(CrosstermAttribute::Italic) {
            res |= Self::ITALIC;
        }
        if value.has(CrosstermAttribute::Underlined) {
            res |= Self::UNDERLINED;
        }
        if value.has(CrosstermAttribute::Undercurled) {
            res |= Self::UNDER_CURLED;
        }
        if value.has(CrosstermAttribute::DoubleUnderlined) {
            res |= Self::DOUBLE_UNDERLINED;
        }
        if value.has(CrosstermAttribute::Underdotted) {
            res |= Self::UNDER_DOTTED;
        }
        if value.has(CrosstermAttribute::Underdashed) {
            res |= Self::UNDER_DASHED;
        }
        if value.has(CrosstermAttribute::SlowBlink) {
            res |= Self::SLOW_BLINK;
        }
        if value.has(CrosstermAttribute::RapidBlink) {
            res |= Self::RAPID_BLINK;
        }
        if value.has(CrosstermAttribute::Reverse) {
            res |= Self::REVERSED;
        }
        if value.has(CrosstermAttribute::Hidden) {
            res |= Self::HIDDEN;
        }
        if value.has(CrosstermAttribute::CrossedOut) {
            res |= Self::CROSSED_OUT;
        }
        res
    }
}

impl FromCrossterm<ContentStyle> for Style {
    fn from_crossterm(value: ContentStyle) -> Self {
        let mut sub_modifier = Modifier::empty();
        if value.attributes.has(CrosstermAttribute::NoBold) {
            sub_modifier |= Modifier::BOLD;
        }
        if value.attributes.has(CrosstermAttribute::NormalIntensity) {
            sub_modifier |= Modifier::BOLD | Modifier::DIM;
        }
        if value.attributes.has(CrosstermAttribute::NoItalic) {
            sub_modifier |= Modifier::ITALIC;
        }
        if value.attributes.has(CrosstermAttribute::NotCrossedOut) {
            sub_modifier |= Modifier::CROSSED_OUT;
        }
        if value.attributes.has(CrosstermAttribute::NoUnderline) {
            sub_modifier |= Modifier::ALL_UNDERLINES;
        }
        if value.attributes.has(CrosstermAttribute::NoHidden) {
            sub_modifier |= Modifier::HIDDEN;
        }
        if value.attributes.has(CrosstermAttribute::NoBlink) {
            sub_modifier |= Modifier::RAPID_BLINK | Modifier::SLOW_BLINK;
        }
        if value.attributes.has(CrosstermAttribute::NoReverse) {
            sub_modifier |= Modifier::REVERSED;
        }

        let style = Self {
            fg: value.foreground_color.map(FromCrossterm::from_crossterm),
            bg: value.background_color.map(FromCrossterm::from_crossterm),
            #[cfg(feature = "underline-color")]
            underline_color: value.underline_color.map(FromCrossterm::from_crossterm),
            add_modifier: Modifier::from_crossterm(value.attributes),
            sub_modifier,
        };
        Self::new().patch(style)
    }
}

/// A command that scrolls the terminal screen a given number of rows up in a specific scrolling
/// region.
///
/// This will hopefully be replaced by a struct in crossterm proper. There are two outstanding
/// crossterm PRs that will address this:
///   - [918](https://github.com/crossterm-rs/crossterm/pull/918)
///   - [923](https://github.com/crossterm-rs/crossterm/pull/923)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ScrollUpInRegion {
    /// The first row of the scrolling region.
    pub first_row: u16,

    /// The last row of the scrolling region.
    pub last_row: u16,

    /// The number of lines to scroll up by.
    pub lines_to_scroll: u16,
}

impl crate::crossterm::Command for ScrollUpInRegion {
    fn write_ansi(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        if self.lines_to_scroll != 0 {
            // Set a scrolling region that contains just the desired lines.
            write!(
                f,
                crate::crossterm::csi!("{};{}r"),
                self.first_row.saturating_add(1),
                self.last_row.saturating_add(1)
            )?;
            // Scroll the region by the desired count.
            write!(f, crate::crossterm::csi!("{}S"), self.lines_to_scroll)?;
            // Reset the scrolling region to be the whole screen.
            write!(f, crate::crossterm::csi!("r"))?;
        }
        Ok(())
    }

    #[cfg(windows)]
    fn execute_winapi(&self) -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "ScrollUpInRegion command not supported for winapi",
        ))
    }
}

/// A command that scrolls the terminal screen a given number of rows down in a specific scrolling
/// region.
///
/// This will hopefully be replaced by a struct in crossterm proper. There are two outstanding
/// crossterm PRs that will address this:
///   - [918](https://github.com/crossterm-rs/crossterm/pull/918)
///   - [923](https://github.com/crossterm-rs/crossterm/pull/923)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ScrollDownInRegion {
    /// The first row of the scrolling region.
    pub first_row: u16,

    /// The last row of the scrolling region.
    pub last_row: u16,

    /// The number of lines to scroll down by.
    pub lines_to_scroll: u16,
}

impl crate::crossterm::Command for ScrollDownInRegion {
    fn write_ansi(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        if self.lines_to_scroll != 0 {
            // Set a scrolling region that contains just the desired lines.
            write!(
                f,
                crate::crossterm::csi!("{};{}r"),
                self.first_row.saturating_add(1),
                self.last_row.saturating_add(1)
            )?;
            // Scroll the region by the desired count.
            write!(f, crate::crossterm::csi!("{}T"), self.lines_to_scroll)?;
            // Reset the scrolling region to be the whole screen.
            write!(f, crate::crossterm::csi!("r"))?;
        }
        Ok(())
    }

    #[cfg(windows)]
    fn execute_winapi(&self) -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "ScrollDownInRegion command not supported for winapi",
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU16;

    use ratatui_core::buffer::{Buffer, CellDiffOption};
    use ratatui_core::layout::Rect;
    use rstest::rstest;

    use super::*;

    /// Renders `content` and returns the emitted bytes as a lossy string.
    fn draw_to_string(content: &[(u16, u16, &Cell)]) -> String {
        let mut out = Vec::new();
        CrosstermBackend::new(&mut out)
            .draw(content.iter().copied())
            .unwrap();
        String::from_utf8_lossy(&out).into_owned()
    }

    #[test]
    fn draw_moves_cursor_after_wide_symbol() {
        // A double-width glyph advances the terminal cursor by two columns, so writing the
        // very next cell requires an explicit cursor move. See issue #2651.
        let wide = Cell::new("\u{2764}\u{FE0F}"); // ❤️ (VS16 emoji presentation)
        let next = Cell::new("a");
        let output = draw_to_string(&[(0, 0, &wide), (1, 0, &next)]);
        let move_to = MoveTo(1, 0).to_string();
        assert!(
            output.contains(&move_to),
            "expected `MoveTo(1, 0)` after a wide glyph, got: {output:?}"
        );
    }

    #[test]
    fn draw_clears_reserved_cells_and_repositions_after_indic_grapheme() {
        let grapheme = Cell::new("हा");
        let next = Cell::new("b");
        let output = draw_to_string(&[(0, 0, &grapheme), (2, 0, &next)]);

        assert_eq!(output.matches(' ').count(), 2);
        let grapheme_position = output.find("हा").unwrap();
        let move_to_start = MoveTo(0, 0).to_string();
        let before_grapheme = output.get(..grapheme_position).unwrap();
        let clear_and_rewind = before_grapheme.rfind(&move_to_start).unwrap();
        let move_to_next = output.find(&MoveTo(2, 0).to_string()).unwrap();
        assert!(clear_and_rewind < grapheme_position && grapheme_position < move_to_next);
    }

    #[test]
    fn draw_uses_contiguous_fast_path_for_precomposed_latin_grapheme() {
        let accented = Cell::new("é");
        let next = Cell::new("x");
        let output = draw_to_string(&[(0, 0, &accented), (1, 0, &next)]);

        assert!(!output.contains(&MoveTo(1, 0).to_string()));
        assert_eq!(output.matches(' ').count(), 0);
    }

    #[test]
    fn draw_keeps_east_asian_ambiguous_graphemes_in_the_natural_write_stream() {
        let ambiguous = Cell::new("¡");
        let next = Cell::new("x");
        let output = draw_to_string(&[(0, 0, &ambiguous), (1, 0, &next)]);

        assert!(output.contains("¡x"));
        assert!(!output.contains(&MoveTo(1, 0).to_string()));
    }

    #[test]
    fn draw_keeps_ambiguous_graphemes_with_combining_marks_in_the_natural_stream() {
        let ambiguous = Cell::new("¡\u{301}");
        let next = Cell::new("x");
        let output = draw_to_string(&[(0, 0, &ambiguous), (1, 0, &next)]);

        assert!(output.contains("¡\u{301}x"));
        assert!(!output.contains(&MoveTo(1, 0).to_string()));
    }

    #[test]
    fn draw_does_not_rewind_after_cjk_ambiguous_prefix_before_indic_padding() {
        let ambiguous = Cell::new("¡");
        let indic = Cell::new("हा");
        let output = draw_to_string(&[(0, 0, &ambiguous), (1, 0, &indic)]);

        assert!(output.contains("¡हा"));
        assert!(!output.contains(&MoveTo(1, 0).to_string()));
    }

    #[test]
    fn draw_replays_ambiguous_prefix_before_deferred_indic_cell() {
        let area = Rect::new(0, 0, 3, 1);
        let prev = Buffer::empty(area);
        let mut next = Buffer::empty(area);
        next.content[0].set_symbol("¡");
        next.content[1].set_symbol("हा");

        let updates: Vec<_> = prev.diff(&next).into_iter().collect();
        let output = draw_to_string(&updates);
        let replayed_prefix = output.rfind('¡').unwrap();
        let indic_grapheme = output.find("हा").unwrap();

        assert_eq!(output.matches('¡').count(), 2, "{output:?}");
        assert!(replayed_prefix < indic_grapheme, "{output:?}");
        assert!(
            !output
                .get(replayed_prefix + '¡'.len_utf8()..indic_grapheme)
                .expect("valid output boundaries")
                .contains(&MoveTo(1, 0).to_string()),
            "{output:?}"
        );
    }

    #[test]
    fn draw_repositions_after_vs16_following_narrow_ambiguous_prefix() {
        let prefix = Cell::new("¡");
        let heart = Cell::new("❤️");
        let following = Cell::new("X");
        assert!(width_is_uncertain(prefix.symbol(), prefix.cell_width(), false).1);
        let output = draw_to_string(&[(0, 0, &prefix), (1, 0, &heart), (3, 0, &following)]);
        let after_heart = output.find("❤️").unwrap() + "❤️".len();

        assert!(
            output
                .get(after_heart..)
                .expect("valid output boundary")
                .contains(&MoveTo(3, 0).to_string()),
            "expected a cursor correction before X, got: {output:?}"
        );
    }

    #[test]
    fn padding_is_clamped_to_the_terminal_right_edge() {
        assert_eq!(bounded_padding_width(2, 4, Some(5)), 1);
        assert_eq!(bounded_padding_width(2, 3, Some(5)), 2);
        assert_eq!(bounded_padding_width(2, 5, Some(5)), 0);
    }

    #[test]
    fn draw_preserves_a_changed_trailing_cell_after_a_vs16_grapheme() {
        let area = Rect::new(0, 0, 3, 1);
        let mut prev = Buffer::empty(area);
        prev.set_string(0, 0, "aaa", Style::default());
        let mut next = Buffer::empty(area);
        next.set_string(0, 0, "\u{2764}\u{FE0F}", Style::default());
        next.set_string(1, 0, "X", Style::default());

        let updates: Vec<_> = prev.diff(&next).into_iter().collect();
        assert_eq!(
            updates
                .iter()
                .map(|(x, _, cell)| (*x, cell.symbol()))
                .collect::<Vec<_>>(),
            [(1, "X"), (0, "\u{2764}\u{FE0F}"), (2, " ")]
        );
        let output = draw_to_string(&updates);
        let changed_cell = output.find('X').unwrap();
        let grapheme = output.find("\u{2764}\u{FE0F}").unwrap();
        assert!(changed_cell < grapheme, "{output:?}");
        assert!(
            !output
                .get(changed_cell..grapheme)
                .expect("valid output boundaries")
                .contains(' '),
            "{output:?}"
        );
    }

    #[test]
    fn draw_repositions_between_indic_graphemes_in_frame_diff() {
        let area = Rect::new(0, 0, 18, 1);
        let mut prev = Buffer::empty(area);
        prev.set_string(0, 0, "\"Date\": \"Датаxyz\",", Style::default());
        let mut next = Buffer::empty(area);
        next.set_string(0, 0, "\"Date\": \"हाहा\",", Style::default());

        let updates: Vec<_> = prev.diff(&next).into_iter().collect();
        let output = draw_to_string(&updates);
        let grapheme_len = "हा".len();
        let first_grapheme = output.find("हा").unwrap();
        let after_first_grapheme = output.get(first_grapheme + grapheme_len..).unwrap();
        let second_grapheme =
            first_grapheme + grapheme_len + after_first_grapheme.find("हा").unwrap();
        let move_to_second_grapheme = MoveTo(11, 0).to_string();
        let between_graphemes = output
            .get(first_grapheme + grapheme_len..second_grapheme)
            .unwrap();
        assert!(between_graphemes.contains(&move_to_second_grapheme));

        let after_second_grapheme = second_grapheme + grapheme_len;
        let suffix = output.get(after_second_grapheme..).unwrap();
        let quote = suffix.find("\",").unwrap();
        assert!(
            suffix
                .get(..quote)
                .unwrap()
                .contains(&MoveTo(13, 0).to_string())
        );
    }

    #[test]
    fn draw_skips_cursor_move_for_contiguous_cells() {
        let a = Cell::new("a");
        let b = Cell::new("b");
        let output = draw_to_string(&[(0, 0, &a), (1, 0, &b)]);
        assert_eq!(output.matches(&MoveTo(0, 0).to_string()).count(), 1);
        assert!(!output.contains(&MoveTo(1, 0).to_string()));
    }

    #[test]
    fn draw_uses_forced_width_for_cursor_tracking() {
        // A forced width lets the backend track the cursor advance of a printable ASCII cell.

        let mut forced = Cell::new("a");
        forced.set_diff_option(CellDiffOption::ForcedWidth(NonZeroU16::new(2).unwrap()));
        let next = Cell::new("c");
        let output = draw_to_string(&[(0, 0, &forced), (2, 0, &next)]);
        assert!(!output.contains(&MoveTo(2, 0).to_string()));
        let output = draw_to_string(&[(0, 0, &forced), (1, 0, &next)]);
        assert!(output.contains(&MoveTo(1, 0).to_string()));
    }

    #[test]
    fn draw_repositions_after_forced_width_escape_sequence() {
        let before = Cell::new("a");
        let mut forced = Cell::new("\u{1b}[2b");
        forced.set_diff_option(CellDiffOption::ForcedWidth(NonZeroU16::new(2).unwrap()));
        let next = Cell::new("c");
        let output = draw_to_string(&[(0, 0, &before), (1, 0, &forced), (3, 0, &next)]);

        assert!(output.contains("a\u{1b}[2b"));
        assert!(!output.contains(" \u{1b}[2b"));
        assert!(output.contains(&MoveTo(3, 0).to_string()));
    }

    #[test]
    fn draw_does_not_pad_unforced_escape_sequence() {
        let payload = Cell::new("\u{1b}[2b");
        let output = draw_to_string(&[(0, 0, &payload)]);

        assert!(output.contains(payload.symbol()));
        assert!(!output.contains(" \u{1b}[2b"));
    }

    #[test]
    fn draw_moves_cursor_when_previous_width_overflows() {
        let mut forced = Cell::new("a");
        forced.set_diff_option(CellDiffOption::ForcedWidth(NonZeroU16::MAX));
        let next = Cell::new("b");
        let output = draw_to_string(&[(1, 0, &forced), (0, 0, &next)]);
        assert!(output.contains(&MoveTo(0, 0).to_string()));
    }

    #[test]
    fn draw_moves_cursor_after_wide_symbol_from_buffer_diff() {
        // End-to-end version of the report in #2651: the diff emits the trailing cell of a
        // VS16 emoji sequence on purpose, and the backend must reposition before writing it.
        let area = Rect::new(0, 0, 4, 1);
        let mut prev = Buffer::empty(area);
        prev.set_string(0, 0, "aaaa", Style::default());
        let mut next = Buffer::empty(area);
        next.set_string(0, 0, "\u{2764}\u{FE0F}bc", Style::default());

        let updates: Vec<_> = prev.diff(&next).into_iter().collect();
        assert_eq!(
            updates.iter().map(|(x, _, _)| *x).collect::<Vec<_>>(),
            [1, 0, 2, 3]
        );
        let output = draw_to_string(&updates);
        assert!(output.contains(&MoveTo(1, 0).to_string()));
        assert!(output.contains(&MoveTo(0, 0).to_string()));
        assert!(output.contains(&MoveTo(2, 0).to_string()));
        assert!(!output.contains(&MoveTo(3, 0).to_string()));
    }

    #[test]
    fn draw_clears_trailing_cell_before_repainting_styled_wide_glyph() {
        let area = Rect::new(0, 0, 3, 1);
        let mut prev = Buffer::empty(area);
        prev.set_string(
            0,
            0,
            "한",
            Style::new()
                .fg(Color::Red)
                .add_modifier(Modifier::UNDERLINED),
        );

        let mut next = Buffer::empty(area);
        next.set_string(0, 0, "한", Style::default());

        let updates: Vec<_> = prev.diff(&next).into_iter().collect();
        assert_eq!(
            updates
                .iter()
                .map(|(x, y, cell)| (*x, *y, cell.symbol()))
                .collect::<Vec<_>>(),
            [(1, 0, " "), (0, 0, "한")]
        );

        let output = draw_to_string(&updates);
        let clear = output.find(&MoveTo(1, 0).to_string()).unwrap();
        let repaint = output.find(&MoveTo(0, 0).to_string()).unwrap();
        let cleared_cell = output.find(' ').unwrap();
        let repainted_glyph = output.find('한').unwrap();

        assert!(
            clear < cleared_cell && cleared_cell < repaint && repaint < repainted_glyph,
            "trailing cell must be cleared before repainting the glyph: {output:?}"
        );
    }

    #[test]
    fn draw_tracks_contiguous_single_scalar_wide_symbol() {
        // Single-scalar wide characters have a defined width, so the backend can track their
        // cursor advance without padding or an extra cursor move.
        let wide = Cell::new("\u{1F600}"); // 😀
        let next = Cell::new("a");
        let output = draw_to_string(&[(0, 0, &wide), (2, 0, &next)]);
        assert!(!output.contains(&MoveTo(2, 0).to_string()));
    }

    #[test]
    fn save_and_restore_cursor_position_write_escape_sequences() {
        let mut backend = CrosstermBackend::new(Vec::new());

        assert!(backend.save_cursor_position().unwrap());
        backend.restore_cursor_position().unwrap();

        assert_eq!(backend.writer(), b"\x1b7\x1b8");
    }

    #[rstest]
    #[case(CrosstermColor::Reset, Color::Reset)]
    #[case(CrosstermColor::Black, Color::Black)]
    #[case(CrosstermColor::DarkGrey, Color::DarkGray)]
    #[case(CrosstermColor::Red, Color::LightRed)]
    #[case(CrosstermColor::DarkRed, Color::Red)]
    #[case(CrosstermColor::Green, Color::LightGreen)]
    #[case(CrosstermColor::DarkGreen, Color::Green)]
    #[case(CrosstermColor::Yellow, Color::LightYellow)]
    #[case(CrosstermColor::DarkYellow, Color::Yellow)]
    #[case(CrosstermColor::Blue, Color::LightBlue)]
    #[case(CrosstermColor::DarkBlue, Color::Blue)]
    #[case(CrosstermColor::Magenta, Color::LightMagenta)]
    #[case(CrosstermColor::DarkMagenta, Color::Magenta)]
    #[case(CrosstermColor::Cyan, Color::LightCyan)]
    #[case(CrosstermColor::DarkCyan, Color::Cyan)]
    #[case(CrosstermColor::White, Color::White)]
    #[case(CrosstermColor::Grey, Color::Gray)]
    #[case(CrosstermColor::Rgb { r: 0, g: 0, b: 0 }, Color::Rgb(0, 0, 0) )]
    #[case(CrosstermColor::Rgb { r: 10, g: 20, b: 30 }, Color::Rgb(10, 20, 30) )]
    #[case(CrosstermColor::AnsiValue(32), Color::Indexed(32))]
    #[case(CrosstermColor::AnsiValue(37), Color::Indexed(37))]
    fn from_crossterm_color(#[case] crossterm_color: CrosstermColor, #[case] color: Color) {
        assert_eq!(Color::from_crossterm(crossterm_color), color);
    }

    #[rstest]
    #[case(Modifier::BOLD, Modifier::BOLD | Modifier::HIDDEN, &[CrosstermAttribute::Hidden])]
    #[case(Modifier::BOLD, Modifier::DIM, &[CrosstermAttribute::NormalIntensity, CrosstermAttribute::Dim])]
    #[case(Modifier::CROSSED_OUT, Modifier::empty(), &[CrosstermAttribute::NotCrossedOut])]
    #[case(Modifier::DIM, Modifier::BOLD, &[CrosstermAttribute::NormalIntensity, CrosstermAttribute::Bold])]
    #[case(Modifier::HIDDEN | Modifier::CROSSED_OUT, Modifier::CROSSED_OUT, &[CrosstermAttribute::NoHidden])]
    #[case(Modifier::HIDDEN | Modifier::DIM, Modifier::BOLD | Modifier::DIM, &[CrosstermAttribute::NoHidden, CrosstermAttribute::Bold])]
    #[case(Modifier::HIDDEN, Modifier::HIDDEN, &[])]
    #[case(Modifier::HIDDEN, Modifier::empty(), &[CrosstermAttribute::NoHidden])]
    #[case(Modifier::REVERSED, Modifier::empty(), &[CrosstermAttribute::NoReverse])]
    #[case(Modifier::SLOW_BLINK, Modifier::RAPID_BLINK, &[CrosstermAttribute::NoBlink, CrosstermAttribute::RapidBlink])]
    #[case(Modifier::empty(), Modifier::CROSSED_OUT, &[CrosstermAttribute::CrossedOut])]
    #[case(Modifier::empty(), Modifier::HIDDEN, &[CrosstermAttribute::Hidden])]
    #[case(Modifier::empty(), Modifier::REVERSED, &[CrosstermAttribute::Reverse])]
    #[case(Modifier::empty(), Modifier::UNDERLINED, &[CrosstermAttribute::Underlined])]
    #[case(Modifier::empty(), Modifier::UNDER_CURLED, &[CrosstermAttribute::Undercurled])]
    #[case(Modifier::empty(), Modifier::DOUBLE_UNDERLINED, &[CrosstermAttribute::DoubleUnderlined])]
    #[case(Modifier::empty(), Modifier::UNDER_DOTTED, &[CrosstermAttribute::Underdotted])]
    #[case(Modifier::empty(), Modifier::UNDER_DASHED, &[CrosstermAttribute::Underdashed])]
    #[case(Modifier::UNDERLINED, Modifier::UNDER_DASHED, &[CrosstermAttribute::NoUnderline, CrosstermAttribute::Underdashed])]
    #[case(Modifier::UNDER_DOTTED, Modifier::UNDER_DASHED, &[CrosstermAttribute::NoUnderline, CrosstermAttribute::Underdashed])]
    fn queue_modifier_diff(
        #[case] from: Modifier,
        #[case] to: Modifier,
        #[case] expected_attributes: &[CrosstermAttribute],
    ) -> io::Result<()> {
        let mut actual = Vec::new();
        ModifierDiff { from, to }.queue(&mut actual)?;

        let mut expected = Vec::new();
        for attribute in expected_attributes {
            queue!(&mut expected, SetAttribute(*attribute))?;
        }

        assert_eq!(actual, expected);

        Ok(())
    }

    mod modifier {
        use super::*;

        #[rstest]
        #[case(CrosstermAttribute::Reset, Modifier::empty())]
        #[case(CrosstermAttribute::Bold, Modifier::BOLD)]
        #[case(CrosstermAttribute::NoBold, Modifier::empty())]
        #[case(CrosstermAttribute::Italic, Modifier::ITALIC)]
        #[case(CrosstermAttribute::NoItalic, Modifier::empty())]
        #[case(CrosstermAttribute::Underlined, Modifier::UNDERLINED)]
        #[case(CrosstermAttribute::NoUnderline, Modifier::empty())]
        #[case(CrosstermAttribute::OverLined, Modifier::empty())]
        #[case(CrosstermAttribute::NotOverLined, Modifier::empty())]
        #[case(CrosstermAttribute::DoubleUnderlined, Modifier::DOUBLE_UNDERLINED)]
        #[case(CrosstermAttribute::Undercurled, Modifier::UNDER_CURLED)]
        #[case(CrosstermAttribute::Underdotted, Modifier::UNDER_DOTTED)]
        #[case(CrosstermAttribute::Underdashed, Modifier::UNDER_DASHED)]
        #[case(CrosstermAttribute::Dim, Modifier::DIM)]
        #[case(CrosstermAttribute::NormalIntensity, Modifier::empty())]
        #[case(CrosstermAttribute::CrossedOut, Modifier::CROSSED_OUT)]
        #[case(CrosstermAttribute::NotCrossedOut, Modifier::empty())]
        #[case(CrosstermAttribute::NoUnderline, Modifier::empty())]
        #[case(CrosstermAttribute::SlowBlink, Modifier::SLOW_BLINK)]
        #[case(CrosstermAttribute::RapidBlink, Modifier::RAPID_BLINK)]
        #[case(CrosstermAttribute::Hidden, Modifier::HIDDEN)]
        #[case(CrosstermAttribute::NoHidden, Modifier::empty())]
        #[case(CrosstermAttribute::Reverse, Modifier::REVERSED)]
        #[case(CrosstermAttribute::NoReverse, Modifier::empty())]
        fn from_crossterm_attribute(
            #[case] crossterm_attribute: CrosstermAttribute,
            #[case] ratatui_modifier: Modifier,
        ) {
            assert_eq!(
                Modifier::from_crossterm(crossterm_attribute),
                ratatui_modifier
            );
        }

        #[rstest]
        #[case(&[CrosstermAttribute::Bold], Modifier::BOLD)]
        #[case(&[CrosstermAttribute::Bold, CrosstermAttribute::Italic], Modifier::BOLD | Modifier::ITALIC)]
        #[case(&[CrosstermAttribute::Bold, CrosstermAttribute::NotCrossedOut], Modifier::BOLD)]
        #[case(&[CrosstermAttribute::Dim, CrosstermAttribute::Underdotted], Modifier::DIM | Modifier::UNDER_DOTTED)]
        #[case(&[CrosstermAttribute::Dim, CrosstermAttribute::SlowBlink, CrosstermAttribute::Italic], Modifier::DIM | Modifier::SLOW_BLINK | Modifier::ITALIC)]
        #[case(&[CrosstermAttribute::Hidden, CrosstermAttribute::NoUnderline, CrosstermAttribute::NotCrossedOut], Modifier::HIDDEN)]
        #[case(&[CrosstermAttribute::Reverse], Modifier::REVERSED)]
        #[case(&[CrosstermAttribute::Reset], Modifier::empty())]
        #[case(&[CrosstermAttribute::RapidBlink, CrosstermAttribute::CrossedOut], Modifier::RAPID_BLINK | Modifier::CROSSED_OUT)]
        fn from_crossterm_attributes(
            #[case] crossterm_attributes: &[CrosstermAttribute],
            #[case] ratatui_modifier: Modifier,
        ) {
            assert_eq!(
                Modifier::from_crossterm(CrosstermAttributes::from(crossterm_attributes)),
                ratatui_modifier
            );
        }
    }

    #[rstest]
    #[case(ContentStyle::default(), Style::default())]
    #[case(
        ContentStyle {
            foreground_color: Some(CrosstermColor::DarkYellow),
            ..Default::default()
        },
        Style::default().fg(Color::Yellow)
    )]
    #[case(
        ContentStyle {
            background_color: Some(CrosstermColor::DarkYellow),
            ..Default::default()
        },
        Style::default().bg(Color::Yellow)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::Bold),
            ..Default::default()
        },
        Style::default().add_modifier(Modifier::BOLD)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoBold),
            ..Default::default()
        },
        Style::default().remove_modifier(Modifier::BOLD)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NormalIntensity),
            ..Default::default()
        },
        Style::default().remove_modifier(Modifier::BOLD | Modifier::DIM)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::Italic),
            ..Default::default()
        },
        Style::default().add_modifier(Modifier::ITALIC)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoItalic),
            ..Default::default()
        },
        Style::default().remove_modifier(Modifier::ITALIC)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(
                [CrosstermAttribute::Bold, CrosstermAttribute::Italic].as_ref()
            ),
            ..Default::default()
        },
        Style::default()
            .add_modifier(Modifier::BOLD)
            .add_modifier(Modifier::ITALIC)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(
                [CrosstermAttribute::NoBold, CrosstermAttribute::NoItalic].as_ref()
            ),
            ..Default::default()
        },
        Style::default()
            .remove_modifier(Modifier::BOLD)
            .remove_modifier(Modifier::ITALIC)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(
                [CrosstermAttribute::Bold, CrosstermAttribute::Underlined].as_ref()
            ),
            ..Default::default()
        },
        Style::default()
            .add_modifier(Modifier::BOLD)
            .add_modifier(Modifier::UNDERLINED)
            .remove_modifier(Modifier::UNDER_CURLED)
            .remove_modifier(Modifier::DOUBLE_UNDERLINED)
            .remove_modifier(Modifier::UNDER_DOTTED)
            .remove_modifier(Modifier::UNDER_DASHED)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(
                [CrosstermAttribute::Undercurled].as_ref()
            ),
            ..Default::default()
        },
        Style::default()
            .add_modifier(Modifier::UNDER_CURLED)
            .remove_modifier(Modifier::UNDERLINED)
            .remove_modifier(Modifier::DOUBLE_UNDERLINED)
            .remove_modifier(Modifier::UNDER_DOTTED)
            .remove_modifier(Modifier::UNDER_DASHED)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(
                [CrosstermAttribute::Italic, CrosstermAttribute::DoubleUnderlined].as_ref()
            ),
            ..Default::default()
        },
        Style::default()
            .add_modifier(Modifier::ITALIC)
            .add_modifier(Modifier::DOUBLE_UNDERLINED)
            .remove_modifier(Modifier::UNDERLINED)
            .remove_modifier(Modifier::UNDER_CURLED)
            .remove_modifier(Modifier::UNDER_DOTTED)
            .remove_modifier(Modifier::UNDER_DASHED)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(
                [CrosstermAttribute::Italic, CrosstermAttribute::Underdotted].as_ref()
            ),
            ..Default::default()
        },
        Style::default()
            .add_modifier(Modifier::ITALIC)
            .add_modifier(Modifier::UNDER_DOTTED)
            .remove_modifier(Modifier::UNDERLINED)
            .remove_modifier(Modifier::UNDER_CURLED)
            .remove_modifier(Modifier::DOUBLE_UNDERLINED)
            .remove_modifier(Modifier::UNDER_DASHED)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(
                [CrosstermAttribute::Italic, CrosstermAttribute::Underdashed].as_ref()
            ),
            ..Default::default()
        },
        Style::default()
            .add_modifier(Modifier::ITALIC)
            .add_modifier(Modifier::UNDER_DASHED)
            .remove_modifier(Modifier::UNDERLINED)
            .remove_modifier(Modifier::UNDER_CURLED)
            .remove_modifier(Modifier::UNDER_DOTTED)
            .remove_modifier(Modifier::DOUBLE_UNDERLINED)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(
                [CrosstermAttribute::Bold, CrosstermAttribute::NoUnderline].as_ref()
            ),
            ..Default::default()
        },
        Style::default()
            .add_modifier(Modifier::BOLD)
            .remove_modifier(Modifier::UNDERLINED)
            .remove_modifier(Modifier::UNDER_CURLED)
            .remove_modifier(Modifier::DOUBLE_UNDERLINED)
            .remove_modifier(Modifier::UNDER_DOTTED)
            .remove_modifier(Modifier::UNDER_DASHED)
    )]
    fn from_crossterm_content_style(#[case] content_style: ContentStyle, #[case] style: Style) {
        assert_eq!(Style::from_crossterm(content_style), style);
    }

    #[rstest]
    #[case(&[CrosstermAttribute::Underlined, CrosstermAttribute::Undercurled], Modifier::UNDERLINED)]
    #[case(&[CrosstermAttribute::Undercurled, CrosstermAttribute::DoubleUnderlined], Modifier::UNDER_CURLED)]
    #[case(&[CrosstermAttribute::DoubleUnderlined, CrosstermAttribute::Underdotted], Modifier::DOUBLE_UNDERLINED)]
    #[case(&[CrosstermAttribute::Underdotted, CrosstermAttribute::Underdashed], Modifier::UNDER_DOTTED)]
    #[case(&[CrosstermAttribute::Underlined, CrosstermAttribute::Undercurled, CrosstermAttribute::NoUnderline], Modifier::empty())]
    fn from_crossterm_combined_underlines(
        #[case] attributes: &[CrosstermAttribute],
        #[case] expected: Modifier,
    ) {
        let mut attributes = CrosstermAttributes::from(attributes);
        attributes.set(CrosstermAttribute::Bold);
        let style = Style::from_crossterm(ContentStyle {
            attributes,
            ..Default::default()
        });
        assert_eq!(style.add_modifier, expected | Modifier::BOLD);
        assert_eq!(style.sub_modifier, Modifier::ALL_UNDERLINES - expected);

        let mut cell = Cell::new("a");
        cell.set_style(Modifier::UNDER_DASHED).set_style(style);
        assert_eq!(cell.modifier, expected | Modifier::BOLD);
    }

    #[test]
    #[cfg(feature = "underline-color")]
    fn from_crossterm_content_style_underline() {
        let content_style = ContentStyle {
            underline_color: Some(CrosstermColor::DarkRed),
            ..Default::default()
        };
        assert_eq!(
            Style::from_crossterm(content_style),
            Style::default().underline_color(Color::Red)
        );
    }

    #[rstest]
    fn into_crossterm_explicit_underline_removal(
        #[values(
            Modifier::UNDERLINED,
            Modifier::UNDER_CURLED,
            Modifier::DOUBLE_UNDERLINED,
            Modifier::UNDER_DOTTED,
            Modifier::UNDER_DASHED
        )]
        modifier: Modifier,
    ) {
        let style = Style {
            add_modifier: modifier | Modifier::BOLD,
            sub_modifier: modifier,
            ..Style::new()
        };
        let content_style: ContentStyle = style.into_crossterm();
        assert_eq!(
            content_style.attributes,
            CrosstermAttributes::from(
                [CrosstermAttribute::Bold, CrosstermAttribute::NoUnderline].as_ref()
            )
        );

        let mut cell = Cell::new("a");
        cell.set_style(Modifier::UNDER_DASHED).set_style(style);
        assert_eq!(cell.modifier, Modifier::BOLD);
    }

    #[rstest]
    #[case(CrosstermAttribute::Bold, CrosstermAttribute::NoBold, Modifier::BOLD)]
    #[case(
        CrosstermAttribute::Italic,
        CrosstermAttribute::NoItalic,
        Modifier::ITALIC
    )]
    #[case(
        CrosstermAttribute::Reverse,
        CrosstermAttribute::NoReverse,
        Modifier::REVERSED
    )]
    #[case(
        CrosstermAttribute::Hidden,
        CrosstermAttribute::NoHidden,
        Modifier::HIDDEN
    )]
    #[case(
        CrosstermAttribute::CrossedOut,
        CrosstermAttribute::NotCrossedOut,
        Modifier::CROSSED_OUT
    )]
    fn non_underline_conflicts_preserve_conversion_flags(
        #[case] add: CrosstermAttribute,
        #[case] remove: CrosstermAttribute,
        #[case] modifier: Modifier,
    ) {
        let content_style = ContentStyle {
            attributes: CrosstermAttributes::from([add, remove].as_ref()),
            ..Default::default()
        };
        let style = Style {
            add_modifier: modifier,
            sub_modifier: modifier,
            ..Style::new()
        };
        assert_eq!(Style::from_crossterm(content_style), style);
        assert_eq!(style.into_crossterm(), content_style);
    }

    #[rstest]
    #[case(Style::default(), ContentStyle::default())]
    #[case(
        Style::default().fg(Color::Yellow),
        ContentStyle {
            foreground_color: Some(CrosstermColor::DarkYellow),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().bg(Color::Yellow),
        ContentStyle {
            background_color: Some(CrosstermColor::DarkYellow),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::BOLD),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::Bold),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::BOLD),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoBold),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::ITALIC),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::Italic),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::ITALIC),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoItalic),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::UNDERLINED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::Underlined),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::UNDERLINED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoUnderline),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::UNDER_CURLED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::Undercurled),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::UNDER_CURLED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoUnderline),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::DOUBLE_UNDERLINED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::DoubleUnderlined),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::DOUBLE_UNDERLINED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoUnderline),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::UNDER_DOTTED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::Underdotted),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::UNDER_DOTTED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoUnderline),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::UNDER_DASHED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::Underdashed),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::UNDER_DASHED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoUnderline),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::DIM),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::Dim),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::DIM),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NormalIntensity),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::SLOW_BLINK),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::SlowBlink),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::RAPID_BLINK),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::RapidBlink),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::SLOW_BLINK),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoBlink),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::REVERSED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::Reverse),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::REVERSED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoReverse),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::HIDDEN),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::Hidden),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::HIDDEN),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoHidden),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::CROSSED_OUT),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::CrossedOut),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::CROSSED_OUT),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NotCrossedOut),
            ..Default::default()
        }
    )]
    #[case(
        Style::default()
            .add_modifier(Modifier::BOLD)
            .add_modifier(Modifier::ITALIC),
        ContentStyle {
            attributes: CrosstermAttributes::from(
                [CrosstermAttribute::Bold, CrosstermAttribute::Italic].as_ref()
            ),
            ..Default::default()
        }
    )]
    #[case(
        Style::default()
            .remove_modifier(Modifier::BOLD)
            .remove_modifier(Modifier::ITALIC),
        ContentStyle {
            attributes: CrosstermAttributes::from(
                [CrosstermAttribute::NoBold, CrosstermAttribute::NoItalic].as_ref()
            ),
            ..Default::default()
        }
    )]
    fn into_crossterm_content_style(#[case] style: Style, #[case] content_style: ContentStyle) {
        assert_eq!(style.into_crossterm(), content_style);
    }

    #[test]
    #[cfg(feature = "underline-color")]
    fn into_crossterm_content_style_underline() {
        let style = Style::default().underline_color(Color::Red);
        let content_style = ContentStyle {
            underline_color: Some(CrosstermColor::DarkRed),
            ..Default::default()
        };
        assert_eq!(style.into_crossterm(), content_style);
    }
}
