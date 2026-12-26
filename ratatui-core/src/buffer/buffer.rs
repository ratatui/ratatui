use alloc::vec;
use alloc::vec::Vec;
use core::ops::{Index, IndexMut};
use core::{cmp, fmt};

use unicode_segmentation::UnicodeSegmentation;

use crate::buffer::{BufferDiff, Cell, CellDiffOption, CellWidth};
use crate::layout::{Position, Rect};
use crate::style::Style;
use crate::text::{Line, Span};

/// A buffer that maps to the desired content of the terminal after the draw call
///
/// No widget in the library interacts directly with the terminal. Instead each of them is required
/// to draw their state to an intermediate buffer. It is basically a grid where each cell contains
/// a grapheme, a foreground color and a background color. This grid will then be used to output
/// the appropriate escape sequences and characters to draw the UI as the user has defined it.
///
/// For text rendering, prefer rendering [`Span`], [`Line`], or [`Text`](crate::text::Text) as
/// widgets. These text widgets restrict rendering to the intersection of the requested area and
/// the buffer's area. For unstyled text in an area known to be inside the buffer, a [`&str`](str)
/// or [`String`](alloc::string::String) can also be rendered directly. Their widget implementations
/// currently delegate to [`set_stringn`](Self::set_stringn) and retain its bounds behavior.
/// The coordinate-based text setters retain historical behavior for compatibility. For individual
/// cells, use [`cell`](Self::cell) and [`cell_mut`](Self::cell_mut) when a position might be
/// outside the buffer, or indexing when the position is known to be inside it.
///
/// # Examples
///
/// ```
/// use ratatui_core::buffer::{Buffer, Cell};
/// use ratatui_core::layout::{Position, Rect};
/// use ratatui_core::style::{Color, Style};
/// use ratatui_core::text::Span;
/// use ratatui_core::widgets::Widget;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let mut buf = Buffer::empty(Rect {
///     x: 0,
///     y: 0,
///     width: 10,
///     height: 5,
/// });
///
/// // indexing using Position
/// buf[Position { x: 0, y: 0 }].set_symbol("A");
/// assert_eq!(buf[Position { x: 0, y: 0 }].symbol(), "A");
///
/// // indexing using (x, y) tuple (which is converted to Position)
/// buf[(0, 1)].set_symbol("B");
/// assert_eq!(buf[(0, 1)].symbol(), "B");
///
/// // getting an Option instead of panicking if the position is outside the buffer
/// let cell = buf
///     .cell_mut(Position { x: 0, y: 2 })
///     .ok_or("cell not found")?;
/// cell.set_symbol("C");
///
/// let cell = buf.cell(Position { x: 0, y: 2 }).ok_or("cell not found")?;
/// assert_eq!(cell.symbol(), "C");
///
/// buf.set_string(
///     3,
///     0,
///     "string",
///     Style::default().fg(Color::Red).bg(Color::White),
/// );
/// let cell = &buf[(5, 0)]; // cannot move out of buf, so we borrow it
/// assert_eq!(cell.symbol(), "r");
/// assert_eq!(cell.fg, Color::Red);
/// assert_eq!(cell.bg, Color::White);
///
/// // Preferred for general text rendering: express the position and width as an area.
/// let span = Span::styled("string", Style::default().fg(Color::Red).bg(Color::White));
/// span.render(Rect::new(3, 0, 7, 1), &mut buf);
/// # Ok(())
/// # }
/// ```
#[derive(Default, Clone, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Buffer {
    /// The area represented by this buffer
    pub area: Rect,
    /// The content of the buffer. The length of this Vec should always be equal to area.width *
    /// area.height
    pub content: Vec<Cell>,
}

impl Buffer {
    /// Returns a Buffer with all cells set to the default one
    #[must_use]
    pub fn empty(area: Rect) -> Self {
        Self::filled(area, Cell::EMPTY)
    }

    /// Returns a Buffer with all cells initialized with the attributes of the given Cell
    #[must_use]
    pub fn filled(area: Rect, cell: Cell) -> Self {
        let size = area.area() as usize;
        let content = vec![cell; size];
        Self { area, content }
    }

    /// Returns a Buffer containing the given lines
    #[must_use]
    pub fn with_lines<'a, Iter>(lines: Iter) -> Self
    where
        Iter: IntoIterator,
        Iter::Item: Into<Line<'a>>,
    {
        let lines = lines.into_iter().map(Into::into).collect::<Vec<_>>();
        let height = lines.len() as u16;
        let width = lines.iter().map(Line::width).max().unwrap_or_default() as u16;
        let mut buffer = Self::empty(Rect::new(0, 0, width, height));
        for (y, line) in lines.iter().enumerate() {
            buffer.set_line(0, y as u16, line, width);
        }
        buffer
    }

    /// Returns the content of the buffer as a slice
    pub fn content(&self) -> &[Cell] {
        &self.content
    }

    /// Returns the area covered by this buffer
    pub const fn area(&self) -> &Rect {
        &self.area
    }

    /// Returns a reference to the [`Cell`] at the given coordinates
    ///
    /// Callers should use [`Buffer[]`](Self::index) or [`Buffer::cell`] instead of this method.
    ///
    /// Note: idiomatically methods named `get` usually return `Option<&T>`, but this method panics
    /// instead. This is kept for backwards compatibility. See [`cell`](Self::cell) for a safe
    /// alternative.
    ///
    /// # Panics
    ///
    /// Panics if the position is outside the buffer's area.
    ///
    /// # Examples
    ///
    /// Compare this method with [`Buffer::cell`], which also handles positions outside the buffer
    /// without panicking:
    ///
    /// ```
    /// use ratatui_core::buffer::Buffer;
    /// use ratatui_core::layout::Rect;
    ///
    /// let buffer = Buffer::empty(Rect::new(0, 0, 57, 1));
    /// # #[allow(deprecated)]
    /// let cell = buffer.get(1, 0);
    /// assert_eq!(cell.symbol(), " ");
    ///
    /// // Preferred: return an Option when the position might be outside the buffer.
    /// assert_eq!(buffer.cell((1, 0)).map(|cell| cell.symbol()), Some(" "));
    /// assert_eq!(buffer.cell((1, 1)).map(|cell| cell.symbol()), None);
    /// ```
    #[track_caller]
    #[deprecated(
        since = "0.28.0",
        note = "use `Buffer[(x, y)]` instead. To avoid panicking, use `Buffer::cell((x, y))`. Both methods take `impl Into<Position>`."
    )]
    #[must_use]
    pub fn get(&self, x: u16, y: u16) -> &Cell {
        let i = self.index_of(x, y);
        &self.content[i]
    }

    /// Returns a mutable reference to the [`Cell`] at the given coordinates.
    ///
    /// Callers should use [`Buffer[]`](Self::index_mut) or [`Buffer::cell_mut`] instead of this
    /// method.
    ///
    /// Note: idiomatically methods named `get_mut` usually return `Option<&mut T>`, but this method
    /// panics instead. This is kept for backwards compatibility. See [`cell_mut`](Self::cell_mut)
    /// for a safe alternative.
    ///
    /// # Panics
    ///
    /// Panics if the position is outside the `Buffer`'s area.
    ///
    /// # Examples
    ///
    /// Compare this method with [`Buffer::cell_mut`], which also handles positions outside the
    /// buffer without panicking:
    ///
    /// ```
    /// use ratatui_core::buffer::Buffer;
    /// use ratatui_core::layout::Rect;
    ///
    /// let mut buffer = Buffer::empty(Rect::new(0, 0, 57, 1));
    /// # #[allow(deprecated)]
    /// let cell = buffer.get_mut(1, 0);
    /// cell.set_symbol("A");
    ///
    /// // Preferred: handle a missing cell without panicking.
    /// if let Some(cell) = buffer.cell_mut((1, 0)) {
    ///     cell.set_symbol("B");
    /// }
    /// assert_eq!(buffer[(1, 0)].symbol(), "B");
    /// assert_eq!(buffer.cell_mut((1, 1)), None);
    /// ```
    #[track_caller]
    #[deprecated(
        since = "0.28.0",
        note = "use `Buffer[(x, y)]` instead. To avoid panicking, use `Buffer::cell_mut((x, y))`. Both methods take `impl Into<Position>`."
    )]
    #[must_use]
    pub fn get_mut(&mut self, x: u16, y: u16) -> &mut Cell {
        let i = self.index_of(x, y);
        &mut self.content[i]
    }

    /// Returns a reference to the [`Cell`] at the given position or [`None`] if the position is
    /// outside the `Buffer`'s area.
    ///
    /// This method accepts any value that can be converted to [`Position`] (e.g. `(x, y)` or
    /// `Position::new(x, y)`).
    ///
    /// For a method that panics when the position is outside the buffer instead of returning
    /// `None`, use [`Buffer[]`](Self::index).
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::buffer::{Buffer, Cell};
    /// use ratatui_core::layout::{Position, Rect};
    ///
    /// let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 10));
    ///
    /// assert_eq!(buffer.cell(Position::new(0, 0)), Some(&Cell::default()));
    /// assert_eq!(buffer.cell(Position::new(10, 10)), None);
    /// assert_eq!(buffer.cell((0, 0)), Some(&Cell::default()));
    /// assert_eq!(buffer.cell((10, 10)), None);
    /// ```
    #[must_use]
    pub fn cell<P: Into<Position>>(&self, position: P) -> Option<&Cell> {
        let position = position.into();
        let index = self.index_of_opt(position)?;
        self.content.get(index)
    }

    /// Returns a mutable reference to the [`Cell`] at the given position or [`None`] if the
    /// position is outside the `Buffer`'s area.
    ///
    /// This method accepts any value that can be converted to [`Position`] (e.g. `(x, y)` or
    /// `Position::new(x, y)`).
    ///
    /// For a method that panics when the position is outside the buffer instead of returning
    /// `None`, use [`Buffer[]`](Self::index_mut).
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::buffer::{Buffer, Cell};
    /// use ratatui_core::layout::{Position, Rect};
    /// use ratatui_core::style::{Color, Style};
    /// let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 10));
    ///
    /// if let Some(cell) = buffer.cell_mut(Position::new(0, 0)) {
    ///     cell.set_symbol("A");
    /// }
    /// if let Some(cell) = buffer.cell_mut((0, 0)) {
    ///     cell.set_style(Style::default().fg(Color::Red));
    /// }
    /// ```
    #[must_use]
    pub fn cell_mut<P: Into<Position>>(&mut self, position: P) -> Option<&mut Cell> {
        let position = position.into();
        let index = self.index_of_opt(position)?;
        self.content.get_mut(index)
    }

    /// Returns the index in the `Vec<Cell>` for the given global (x, y) coordinates.
    ///
    /// Global coordinates are offset by the Buffer's area offset (`x`/`y`).
    ///
    /// Usage discouraged, as it exposes `self.content` as a linearly indexable array, which limits
    /// potential future abstractions. See <https://github.com/ratatui/ratatui/issues/1122>.
    ///
    /// # Examples
    ///
    /// ```
    /// use ratatui_core::buffer::Buffer;
    /// use ratatui_core::layout::Rect;
    ///
    /// let buffer = Buffer::empty(Rect::new(200, 100, 10, 10));
    /// // Global coordinates to the top corner of this buffer's area
    /// assert_eq!(buffer.index_of(200, 100), 0);
    /// ```
    ///
    /// Prefer [`Buffer::cell`] when accessing a cell, avoiding an intermediate index and returning
    /// `None` for positions outside the buffer:
    ///
    /// ```
    /// use ratatui_core::buffer::Buffer;
    /// use ratatui_core::layout::Rect;
    ///
    /// let buffer = Buffer::empty(Rect::new(200, 100, 10, 10));
    /// assert!(buffer.cell((200, 100)).is_some());
    /// assert_eq!(buffer.cell((0, 0)), None);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics when given a coordinate that is outside the buffer's area.
    ///
    /// ```should_panic
    /// use ratatui_core::buffer::Buffer;
    /// use ratatui_core::layout::Rect;
    ///
    /// let buffer = Buffer::empty(Rect::new(200, 100, 10, 10));
    /// // Top coordinate is outside of the buffer in global coordinate space, as the Buffer's area
    /// // starts at (200, 100).
    /// buffer.index_of(0, 0); // Panics
    /// ```
    #[track_caller]
    #[must_use]
    pub fn index_of(&self, x: u16, y: u16) -> usize {
        self.index_of_opt(Position { x, y }).unwrap_or_else(|| {
            panic!(
                "index outside of buffer: the area is {area:?} but index is ({x}, {y})",
                area = self.area,
            )
        })
    }

    /// Returns the index in the `Vec<Cell>` for the given global (x, y) coordinates.
    ///
    /// Returns `None` if the given coordinates are outside of the Buffer's area.
    ///
    /// Note that this is private because of <https://github.com/ratatui/ratatui/issues/1122>
    #[must_use]
    const fn index_of_opt(&self, position: Position) -> Option<usize> {
        let area = self.area;
        if !area.contains(position) {
            return None;
        }
        // remove offset
        let y = (position.y - self.area.y) as usize;
        let x = (position.x - self.area.x) as usize;
        let width = self.area.width as usize;
        Some(y * width + x)
    }

    /// Returns the (global) coordinates of a cell given its index.
    ///
    /// Global coordinates are offset by the Buffer's area offset (`x`/`y`).
    ///
    /// Usage discouraged, as it exposes `self.content` as a linearly indexable array, which limits
    /// potential future abstractions. See <https://github.com/ratatui/ratatui/issues/1122>.
    ///
    /// # Examples
    ///
    /// ```
    /// use ratatui_core::buffer::Buffer;
    /// use ratatui_core::layout::Rect;
    ///
    /// let rect = Rect::new(200, 100, 10, 10);
    /// let buffer = Buffer::empty(rect);
    /// assert_eq!(buffer.pos_of(0), (200, 100));
    /// assert_eq!(buffer.pos_of(14), (204, 101));
    /// ```
    ///
    /// Prefer [`Buffer::cell`] or [`Buffer::cell_mut`] when accessing a cell by position:
    ///
    /// ```
    /// use ratatui_core::buffer::Buffer;
    /// use ratatui_core::layout::Rect;
    ///
    /// let buffer = Buffer::empty(Rect::new(200, 100, 10, 10));
    /// assert!(buffer.cell((200, 100)).is_some());
    /// assert_eq!(buffer.cell((0, 0)), None);
    /// ```
    ///
    /// # Panics
    ///
    /// Panics in debug builds when `index` is outside the buffer's content. In all builds,
    /// panics if the buffer's width is zero or the calculated coordinates do not fit in `u16`.
    /// Callers must provide a valid index even in release builds.
    #[must_use]
    pub fn pos_of(&self, index: usize) -> (u16, u16) {
        debug_assert!(
            index < self.content.len(),
            "Trying to get the coords of a cell outside the buffer: i={index} len={}",
            self.content.len()
        );
        let x = index % self.area.width as usize + self.area.x as usize;
        let y = index / self.area.width as usize + self.area.y as usize;
        (
            u16::try_from(x).expect("x overflow. This should never happen as area.width is u16"),
            u16::try_from(y).expect("y overflow. This should never happen as area.height is u16"),
        )
    }

    /// Print a string, starting at the position (x, y).
    ///
    /// Prefer rendering a [`Span`], [`Line`], or [`Text`](crate::text::Text) as a widget for
    /// general text rendering. Widget rendering restricts writes to the available area. This
    /// coordinate-based method retains historical behavior for compatibility. For unstyled text,
    /// render a [`&str`](str) or [`String`](alloc::string::String) directly when the rendering area
    /// is known to be inside the buffer. These widget implementations delegate to
    /// [`set_stringn`](Self::set_stringn), so they retain this method's bounds behavior.
    ///
    /// If `(x, y)` is outside the buffer's area, nothing is written.
    ///
    /// # Examples
    ///
    /// Compare the coordinate-based setter with the preferred widget rendering:
    ///
    /// ```
    /// use ratatui_core::buffer::Buffer;
    /// use ratatui_core::layout::Rect;
    /// use ratatui_core::style::Style;
    /// use ratatui_core::text::Span;
    /// use ratatui_core::widgets::Widget;
    ///
    /// let mut buffer = Buffer::empty(Rect::new(0, 0, 5, 1));
    /// buffer.set_string(1, 0, "Hello", Style::new().green());
    /// assert_eq!(buffer[(1, 0)].symbol(), "H");
    ///
    /// // Preferred: render the same text into the remaining area of the row.
    /// buffer.reset();
    /// Span::styled("Hello", Style::new().green()).render(Rect::new(1, 0, 4, 1), &mut buffer);
    /// assert_eq!(buffer[(0, 0)].symbol(), " ");
    /// assert_eq!(buffer[(1, 0)].symbol(), "H");
    ///
    /// // Unstyled text can be rendered directly without constructing a Span.
    /// "Hello".render(Rect::new(0, 0, 5, 1), &mut buffer);
    ///
    /// // Rendering outside the buffer is a no-op, even with nonempty content.
    /// Span::raw("Hello").render(Rect::new(1, 1, 5, 1), &mut buffer);
    /// ```
    pub fn set_string<T, S>(&mut self, x: u16, y: u16, string: T, style: S)
    where
        T: AsRef<str>,
        S: Into<Style>,
    {
        self.set_stringn(x, y, string, usize::MAX, style);
    }

    /// Print a string up to `max_width` terminal cells, starting at the position (x, y).
    ///
    /// Stops at the buffer's right edge. Skips zero-width graphemes and control characters.
    /// Returns the position immediately after the last written grapheme, or `(x, y)` if nothing
    /// is written.
    ///
    /// Prefer rendering a [`Span`] as a widget with the width limit expressed by the rendering
    /// area. Widget rendering handles clipping and preserves zero-width graphemes. This method
    /// retains historical behavior for compatibility. Widget rendering does not return an ending
    /// position; account for this when migrating code that uses the return value. For unstyled
    /// text, render a [`&str`](str) or [`String`](alloc::string::String) directly.
    ///
    /// If `(x, y)` is outside the buffer's area, nothing is written and `(x, y)` is returned.
    ///
    /// # Examples
    ///
    /// Compare the coordinate-based setter with the preferred widget rendering:
    ///
    /// ```
    /// use ratatui_core::buffer::Buffer;
    /// use ratatui_core::layout::Rect;
    /// use ratatui_core::style::Style;
    /// use ratatui_core::text::Span;
    /// use ratatui_core::widgets::Widget;
    ///
    /// let mut buffer = Buffer::empty(Rect::new(0, 0, 5, 1));
    /// let end = buffer.set_stringn(0, 0, "Hello", 3, Style::new().green());
    /// assert_eq!(end, (3, 0));
    ///
    /// // Preferred: express the width limit as the rendering area's width.
    /// buffer.reset();
    /// Span::styled("Hello", Style::new().green()).render(Rect::new(0, 0, 3, 1), &mut buffer);
    /// assert_eq!(buffer[(0, 0)].symbol(), "H");
    /// assert_eq!(buffer[(1, 0)].symbol(), "e");
    ///
    /// // The same width limit can be used when rendering unstyled text directly.
    /// "Hello".render(Rect::new(0, 0, 3, 1), &mut buffer);
    ///
    /// // Rendering outside the buffer is a no-op, even with nonempty content.
    /// Span::raw("Hello").render(Rect::new(1, 1, 5, 1), &mut buffer);
    /// ```
    pub fn set_stringn<T, S>(
        &mut self,
        mut x: u16,
        y: u16,
        string: T,
        max_width: usize,
        style: S,
    ) -> (u16, u16)
    where
        T: AsRef<str>,
        S: Into<Style>,
    {
        let max_width = max_width.try_into().unwrap_or(u16::MAX);
        if !self.area.contains(Position::new(x, y)) {
            return (x, y);
        }
        let mut remaining_width = self.area.right().saturating_sub(x).min(max_width);
        let string = string.as_ref();
        let style = style.into();
        // Writing the bytes straight into the row gives the same cells as the grapheme path below,
        // without segmenting the string.
        if is_printable_ascii(string) {
            let width = string.len().min(usize::from(remaining_width));
            let start = self.index_of(x, y);
            let row = &mut self.content[start..start + width];
            for (cell, byte) in row.iter_mut().zip(string.bytes()) {
                cell.set_char(char::from(byte)).set_style(style);
            }
            return (x + width as u16, y);
        }
        let graphemes = UnicodeSegmentation::graphemes(string, true)
            .filter(|symbol| !symbol.contains(char::is_control))
            .map(|symbol| (symbol, symbol.cell_width()))
            .filter(|(_symbol, width)| *width > 0)
            .map_while(|(symbol, width)| {
                remaining_width = remaining_width.checked_sub(width)?;
                Some((symbol, width))
            });
        for (symbol, width) in graphemes {
            self[(x, y)].set_symbol(symbol).set_style(style);
            let next_symbol = x + width;
            x += 1;
            // Reset following cells if multi-width (they would be hidden by the grapheme),
            while x < next_symbol {
                self[(x, y)].reset();
                x += 1;
            }
        }
        (x, y)
    }

    /// Print a line, starting at the position (x, y).
    ///
    /// Writes up to `max_width` terminal cells, stopping at the buffer's right edge, and returns
    /// the position immediately after the last written grapheme. If nothing is written, returns
    /// `(x, y)`. Skips zero-width graphemes and control characters, and ignores the line's
    /// alignment.
    ///
    /// Prefer rendering the [`Line`] as a widget. This method retains historical behavior for
    /// compatibility.
    ///
    /// # Rendering a line as a widget
    ///
    /// When migrating to rendering the [`Line`] as a widget:
    ///
    /// - Express `(x, y)` and `max_width` as a rendering [`Rect`] with height `1`. Widget rendering
    ///   restricts writes to its intersection with the buffer's area; this method skips the write
    ///   when `(x, y)` is outside the buffer.
    /// - This method skips zero-width graphemes; widget rendering preserves them.
    /// - This method returns the ending position; widget rendering returns `()`. Account for
    ///   callers that use this position to place subsequent content.
    /// - This method ignores the line's alignment; widget rendering respects it, including when
    ///   truncating a line that is wider than the rendering area.
    /// - This method applies the line style to written graphemes. Widget rendering also applies it
    ///   to padding in the first row of the rendering area when the line has nonzero width.
    ///
    /// If `(x, y)` is outside the buffer's area, nothing is written and `(x, y)` is returned.
    ///
    /// # Examples
    ///
    /// Compare the coordinate-based setter with the preferred widget rendering:
    ///
    /// ```
    /// use ratatui_core::buffer::Buffer;
    /// use ratatui_core::layout::Rect;
    /// use ratatui_core::text::Line;
    /// use ratatui_core::widgets::Widget;
    ///
    /// let mut buffer = Buffer::empty(Rect::new(0, 0, 5, 1));
    /// let line = Line::from("Hi").right_aligned();
    /// let end = buffer.set_line(0, 0, &line, 5);
    /// assert_eq!(end, (2, 0));
    /// assert_eq!(buffer, Buffer::with_lines(["Hi   "])); // Alignment is ignored.
    ///
    /// // Preferred: render the line as a widget, which respects its alignment.
    /// buffer.reset();
    /// line.render(Rect::new(0, 0, 5, 1), &mut buffer);
    /// assert_eq!(buffer, Buffer::with_lines(["   Hi"]));
    ///
    /// // Rendering outside the buffer is a no-op, even with nonempty content.
    /// Line::raw("Hello").render(Rect::new(1, 1, 5, 1), &mut buffer);
    /// ```
    pub fn set_line(&mut self, x: u16, y: u16, line: &Line<'_>, max_width: u16) -> (u16, u16) {
        let mut remaining_width = max_width;
        let mut x = x;
        for span in line {
            if remaining_width == 0 {
                break;
            }
            let pos = self.set_stringn(
                x,
                y,
                span.content.as_ref(),
                remaining_width as usize,
                line.style.patch(span.style),
            );
            let w = pos.0.saturating_sub(x);
            x = pos.0;
            remaining_width = remaining_width.saturating_sub(w);
        }
        (x, y)
    }

    /// Print a span, starting at the position (x, y).
    ///
    /// Writes up to `max_width` terminal cells, stopping at the buffer's right edge, and returns
    /// the position immediately after the last written grapheme. If nothing is written, returns
    /// `(x, y)`. Skips zero-width graphemes and control characters.
    ///
    /// Prefer rendering the [`Span`] as a widget. This method retains historical behavior for
    /// compatibility.
    ///
    /// # Rendering a span as a widget
    ///
    /// When migrating to rendering the [`Span`] as a widget:
    ///
    /// - Express `(x, y)` and `max_width` as a rendering [`Rect`] with height `1`. Widget rendering
    ///   restricts writes to its intersection with the buffer's area; this method skips the write
    ///   when `(x, y)` is outside the buffer.
    /// - This method skips zero-width graphemes; widget rendering preserves them.
    /// - This method returns the ending position; widget rendering returns `()`. Account for
    ///   callers that use this position to place subsequent content.
    ///
    /// If `(x, y)` is outside the buffer's area, nothing is written and `(x, y)` is returned.
    ///
    /// # Examples
    ///
    /// Compare the coordinate-based setter with the preferred widget rendering:
    ///
    /// ```
    /// use ratatui_core::buffer::Buffer;
    /// use ratatui_core::layout::Rect;
    /// use ratatui_core::style::Style;
    /// use ratatui_core::text::Span;
    /// use ratatui_core::widgets::Widget;
    ///
    /// let mut buffer = Buffer::empty(Rect::new(0, 0, 5, 1));
    /// let span = Span::styled("Hello", Style::new().green());
    /// let end = buffer.set_span(0, 0, &span, 3);
    /// assert_eq!(end, (3, 0));
    ///
    /// // Preferred: render the span with the same position and width limit.
    /// buffer.reset();
    /// span.render(Rect::new(0, 0, 3, 1), &mut buffer);
    /// assert_eq!(buffer[(0, 0)].symbol(), "H");
    /// assert_eq!(buffer[(1, 0)].symbol(), "e");
    ///
    /// // Rendering outside the buffer is a no-op, even with nonempty content.
    /// Span::raw("Hello").render(Rect::new(1, 1, 5, 1), &mut buffer);
    /// ```
    pub fn set_span(&mut self, x: u16, y: u16, span: &Span<'_>, max_width: u16) -> (u16, u16) {
        self.set_stringn(x, y, &span.content, max_width as usize, span.style)
    }

    /// Set the style of all cells in the given area.
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// [`Color`]: crate::style::Color
    pub fn set_style<S: Into<Style>>(&mut self, area: Rect, style: S) {
        let style = style.into();
        let area = self.area.intersection(area);
        // Most widgets are unstyled.
        if area.is_empty() || style == Style::new() {
            return;
        }
        for y in area.top()..area.bottom() {
            let start = self.index_of(area.x, y);
            for cell in &mut self.content[start..start + usize::from(area.width)] {
                cell.set_style(style);
            }
        }
    }

    /// Resizes the buffer so that its mapped area matches `area`.
    ///
    /// Cells within the intersection of the previous area and `area` are preserved at their global
    /// `(x, y)` coordinates. Cells outside the previous area are initialized to [`Cell::EMPTY`],
    /// and cells outside `area` are discarded. Multi-width cells (including
    /// [`CellDiffOption::ForcedWidth`]) that are split by a clipped left or right edge, along with
    /// their covered trailing cells, are replaced with [`Cell::EMPTY`]. Resizing to the same
    /// `area` is a no-op when `self.content.len()` matches `self.area.area() as usize`. If that
    /// invariant is broken, existing cells are not copied and the resized buffer is initialized to
    /// [`Cell::EMPTY`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ratatui_core::buffer::Buffer;
    /// use ratatui_core::layout::Rect;
    ///
    /// let mut buffer = Buffer::with_lines(["01234", "abcde"]);
    /// buffer.resize(Rect::new(1, 1, 3, 1));
    /// assert_eq!(buffer[(1, 1)].symbol(), "b");
    /// assert_eq!(buffer[(2, 1)].symbol(), "c");
    /// assert_eq!(buffer[(3, 1)].symbol(), "d");
    /// ```
    pub fn resize(&mut self, area: Rect) {
        let length = area.area() as usize;
        if self.area == area && self.content.len() == length {
            return;
        }

        if self.area.x == area.x
            && self.area.y == area.y
            && self.area.width == area.width
            && self.content.len() == self.area.area() as usize
        {
            self.content.resize(length, Cell::EMPTY);
            self.area = area;
            return;
        }

        let mut new_content = vec![Cell::EMPTY; length];
        let intersection = self.area.intersection(area);
        if !intersection.is_empty() && self.content.len() == self.area.area() as usize {
            let row_width = usize::from(intersection.width);
            let old_width = usize::from(self.area.width);
            let new_width = usize::from(area.width);
            let left_clip = usize::from(intersection.left() - self.area.x);
            let new_x_offset = usize::from(intersection.left() - area.x);
            let clip_end = left_clip + row_width;
            let right_clipped = clip_end < old_width;

            for y in intersection.top()..intersection.bottom() {
                let old_row_start = usize::from(y - self.area.y) * old_width;
                let old_row = &mut self.content[old_row_start..old_row_start + old_width];

                let mut col = 0;
                if left_clip > 0 {
                    while col < left_clip {
                        col = col.saturating_add(cell_span(&old_row[col]));
                    }
                }
                let copy_start = col.min(clip_end);

                let mut copy_end = clip_end;
                if right_clipped {
                    let mut c = copy_start;
                    while c < clip_end {
                        let span = cell_span(&old_row[c]);
                        if c.saturating_add(span) > clip_end {
                            copy_end = c;
                            break;
                        }
                        c += span;
                    }
                }

                if copy_start < copy_end {
                    let copy_len = copy_end - copy_start;
                    let new_start = usize::from(y - area.y) * new_width
                        + new_x_offset
                        + (copy_start - left_clip);
                    new_content[new_start..new_start + copy_len]
                        .swap_with_slice(&mut old_row[copy_start..copy_end]);
                }
            }
        }
        self.content = new_content;
        self.area = area;
    }

    /// Reset all cells in the buffer
    pub fn reset(&mut self) {
        for cell in &mut self.content {
            cell.reset();
        }
    }

    /// Merge an other buffer into this one
    pub fn merge(&mut self, other: &Self) {
        let area = self.area.union(other.area);
        let content = area
            .positions()
            .map(|position| other.cell(position).or_else(|| self.cell(position)))
            .map(|cell| cell.cloned().unwrap_or(Cell::EMPTY))
            .collect();
        *self = Self { area, content };
    }

    /// Collects the diff between `self` and `other` into a `Vec`.
    ///
    /// This is a convenience wrapper around [`diff_iter`](Self::diff_iter) that collects the
    /// results. Prefer `diff_iter` to avoid the intermediate allocation.
    ///
    /// # Panics
    ///
    /// Panics if the two buffers have different `x`, `y`, or `width` values.
    pub fn diff<'a>(&self, other: &'a Self) -> Vec<(u16, u16, &'a Cell)> {
        self.diff_iter(other).collect()
    }

    /// Builds a minimal sequence of coordinates and Cells necessary to update the UI from
    /// self to other.
    ///
    /// We're assuming that buffers are well-formed, that is no double-width cell is followed by
    /// a non-blank cell.
    ///
    /// # Multi-width characters handling:
    ///
    /// ```text
    /// (Index:) `01`
    /// Prev:    `コ`
    /// Next:    `aa`
    /// Updates: `0: a, 1: a'
    /// ```
    ///
    /// ```text
    /// (Index:) `01`
    /// Prev:    `a `
    /// Next:    `コ`
    /// Updates: `0: コ` (double width symbol at index 0 - skip index 1)
    /// ```
    ///
    /// ```text
    /// (Index:) `012`
    /// Prev:    `aaa`
    /// Next:    `aコ`
    /// Updates: `0: a, 1: コ` (double width symbol at index 1 - skip index 2)
    /// ```
    /// # Panics
    ///
    /// Panics if the two buffers have different `x`, `y`, or `width` values.
    pub fn diff_iter<'prev, 'next>(&'prev self, other: &'next Self) -> BufferDiff<'prev, 'next> {
        BufferDiff::new(self, other)
    }
}

/// Whether `text` has only printable ASCII characters, so that each byte is a grapheme one cell
/// wide.
pub(crate) fn is_printable_ascii(text: &str) -> bool {
    text.bytes()
        .fold(true, |all, byte| all & (b' '..=b'~').contains(&byte))
}

impl<P: Into<Position>> Index<P> for Buffer {
    type Output = Cell;

    /// Returns a reference to the [`Cell`] at the given position.
    ///
    /// This method accepts any value that can be converted to [`Position`] (e.g. `(x, y)` or
    /// `Position::new(x, y)`).
    ///
    /// # Panics
    ///
    /// Panics if the given position is outside the buffer's area. For a method that returns
    /// `None` instead of panicking, use [`Buffer::cell`](Self::cell).
    ///
    /// # Examples
    ///
    /// ```
    /// use ratatui_core::buffer::{Buffer, Cell};
    /// use ratatui_core::layout::{Position, Rect};
    ///
    /// let buf = Buffer::empty(Rect::new(0, 0, 10, 10));
    /// let cell = &buf[(0, 0)];
    /// let cell = &buf[Position::new(0, 0)];
    ///
    /// // Use `cell` when the position may be outside the buffer.
    /// assert_eq!(buf.cell((10, 10)), None);
    /// ```
    fn index(&self, position: P) -> &Self::Output {
        let position = position.into();
        let index = self.index_of(position.x, position.y);
        &self.content[index]
    }
}

impl<P: Into<Position>> IndexMut<P> for Buffer {
    /// Returns a mutable reference to the [`Cell`] at the given position.
    ///
    /// This method accepts any value that can be converted to [`Position`] (e.g. `(x, y)` or
    /// `Position::new(x, y)`).
    ///
    /// # Panics
    ///
    /// Panics if the given position is outside the buffer's area. For a method that returns
    /// `None` instead of panicking, use [`Buffer::cell_mut`](Self::cell_mut).
    ///
    /// # Examples
    ///
    /// ```
    /// use ratatui_core::buffer::{Buffer, Cell};
    /// use ratatui_core::layout::{Position, Rect};
    ///
    /// let mut buf = Buffer::empty(Rect::new(0, 0, 10, 10));
    /// buf[(0, 0)].set_symbol("A");
    /// buf[Position::new(0, 0)].set_symbol("B");
    ///
    /// // Use `cell_mut` when the position may be outside the buffer.
    /// if let Some(cell) = buf.cell_mut((10, 10)) {
    ///     cell.set_symbol("C");
    /// }
    /// ```
    fn index_mut(&mut self, position: P) -> &mut Self::Output {
        let position = position.into();
        let index = self.index_of(position.x, position.y);
        &mut self.content[index]
    }
}

impl fmt::Debug for Buffer {
    /// Writes a debug representation of the buffer to the given formatter.
    ///
    /// The format is like a pretty printed struct, with the following fields:
    /// * `area`: displayed as `Rect { x: 1, y: 2, width: 3, height: 4 }`
    /// * `content`: displayed as a list of strings representing the content of the buffer
    /// * `styles`: displayed as a list of: `{ x: 1, y: 2, fg: Color::Red, bg: Color::Blue,
    ///   modifier: Modifier::BOLD }` only showing a value when there is a change in style.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_fmt(format_args!("Buffer {{\n    area: {:?}", self.area))?;

        if self.area.is_empty() {
            return f.write_str("\n}");
        }

        f.write_str(",\n    content: [\n")?;
        let mut last_style = None;
        let mut styles = vec![];
        for (y, line) in self.content.chunks(self.area.width as usize).enumerate() {
            let mut overwritten = vec![];
            let mut skip: u16 = 0;
            f.write_str("        \"")?;
            for (x, c) in line.iter().enumerate() {
                let sym = c.symbol();
                if skip == 0 {
                    f.write_str(sym)?;
                } else {
                    overwritten.push((x, sym));
                }
                skip = cmp::max(skip, c.cell_width()).saturating_sub(1);
                #[cfg(feature = "underline-color")]
                {
                    let style = (c.fg, c.bg, c.underline_color, c.modifier);
                    if last_style != Some(style) {
                        last_style = Some(style);
                        styles.push((x, y, c.fg, c.bg, c.underline_color, c.modifier));
                    }
                }
                #[cfg(not(feature = "underline-color"))]
                {
                    let style = (c.fg, c.bg, c.modifier);
                    if last_style != Some(style) {
                        last_style = Some(style);
                        styles.push((x, y, c.fg, c.bg, c.modifier));
                    }
                }
            }
            f.write_str("\",")?;
            if !overwritten.is_empty() {
                f.write_fmt(format_args!(
                    " // hidden by multi-width symbols: {overwritten:?}"
                ))?;
            }
            f.write_str("\n")?;
        }
        f.write_str("    ],\n    styles: [\n")?;
        for s in styles {
            #[cfg(feature = "underline-color")]
            f.write_fmt(format_args!(
                "        x: {}, y: {}, fg: {:?}, bg: {:?}, underline: {:?}, modifier: {:?},\n",
                s.0, s.1, s.2, s.3, s.4, s.5
            ))?;
            #[cfg(not(feature = "underline-color"))]
            f.write_fmt(format_args!(
                "        x: {}, y: {}, fg: {:?}, bg: {:?}, modifier: {:?},\n",
                s.0, s.1, s.2, s.3, s.4
            ))?;
        }
        f.write_str("    ]\n}")?;
        Ok(())
    }
}

/// Returns the horizontal display span of a cell as interpreted by [`BufferDiff`].
///
/// Skipped cells do not paint over following columns, so they advance by one cell. All other cells
/// occupy at least one column using [`CellWidth::cell_width`], which respects
/// [`CellDiffOption::ForcedWidth`].
#[allow(deprecated)]
fn cell_span(cell: &Cell) -> usize {
    if matches!(cell.diff_option, CellDiffOption::Skip)
        || (cell.skip && matches!(cell.diff_option, CellDiffOption::None))
    {
        1
    } else {
        usize::from(cell.cell_width()).max(1)
    }
}

#[cfg(test)]
mod tests {
    #[cfg(not(feature = "std"))]
    extern crate std;

    use alloc::format;
    use alloc::string::{String, ToString};
    use core::iter;
    use core::num::NonZeroU16;
    use std::{dbg, println};

    use itertools::Itertools;
    use rstest::{fixture, rstest};

    use super::*;
    use crate::style::{Color, Modifier, Stylize};

    #[test]
    fn debug_empty_buffer() {
        let buffer = Buffer::empty(Rect::ZERO);
        let result = format!("{buffer:?}");
        println!("{result}");
        let expected = "Buffer {\n    area: Rect { x: 0, y: 0, width: 0, height: 0 }\n}";
        assert_eq!(result, expected);
    }

    #[cfg(feature = "underline-color")]
    #[test]
    fn debug_grapheme_override() {
        let buffer = Buffer::with_lines(["a🦀b"]);
        let result = format!("{buffer:?}");
        println!("{result}");
        let expected = indoc::indoc!(
            r#"
            Buffer {
                area: Rect { x: 0, y: 0, width: 4, height: 1 },
                content: [
                    "a🦀b", // hidden by multi-width symbols: [(2, " ")]
                ],
                styles: [
                    x: 0, y: 0, fg: Reset, bg: Reset, underline: Reset, modifier: NONE,
                ]
            }"#
        );
        assert_eq!(result, expected);
    }

    #[test]
    fn debug_some_example() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 12, 2));
        buffer.set_string(0, 0, "Hello World!", Style::default());
        buffer.set_string(
            0,
            1,
            "G'day World!",
            Style::default()
                .fg(Color::Green)
                .bg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        );
        let result = format!("{buffer:?}");
        println!("{result}");
        #[cfg(feature = "underline-color")]
        let expected = indoc::indoc!(
            r#"
            Buffer {
                area: Rect { x: 0, y: 0, width: 12, height: 2 },
                content: [
                    "Hello World!",
                    "G'day World!",
                ],
                styles: [
                    x: 0, y: 0, fg: Reset, bg: Reset, underline: Reset, modifier: NONE,
                    x: 0, y: 1, fg: Green, bg: Yellow, underline: Reset, modifier: BOLD,
                ]
            }"#
        );
        #[cfg(not(feature = "underline-color"))]
        let expected = indoc::indoc!(
            r#"
            Buffer {
                area: Rect { x: 0, y: 0, width: 12, height: 2 },
                content: [
                    "Hello World!",
                    "G'day World!",
                ],
                styles: [
                    x: 0, y: 0, fg: Reset, bg: Reset, modifier: NONE,
                    x: 0, y: 1, fg: Green, bg: Yellow, modifier: BOLD,
                ]
            }"#
        );

        assert_eq!(result, expected);
    }

    #[test]
    fn it_translates_to_and_from_coordinates() {
        let rect = Rect::new(200, 100, 50, 80);
        let buf = Buffer::empty(rect);

        // First cell is at the upper left corner.
        assert_eq!(buf.pos_of(0), (200, 100));
        assert_eq!(buf.index_of(200, 100), 0);

        // Last cell is in the lower right.
        assert_eq!(buf.pos_of(buf.content.len() - 1), (249, 179));
        assert_eq!(buf.index_of(249, 179), buf.content.len() - 1);
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "outside the buffer")]
    fn pos_of_panics_on_out_of_bounds() {
        let rect = Rect::new(0, 0, 10, 10);
        let buf = Buffer::empty(rect);

        // There are a total of 100 cells; zero-indexed means that 100 would be the 101st cell.
        let _ = buf.pos_of(100);
    }

    #[rstest]
    #[case::left(9, 10)]
    #[case::top(10, 9)]
    #[case::right(20, 10)]
    #[case::bottom(10, 20)]
    #[should_panic(
        expected = "index outside of buffer: the area is Rect { x: 10, y: 10, width: 10, height: 10 } but index is"
    )]
    fn index_of_panics_on_out_of_bounds(#[case] x: u16, #[case] y: u16) {
        let _ = Buffer::empty(Rect::new(10, 10, 10, 10)).index_of(x, y);
    }

    #[test]
    fn test_cell() {
        let buf = Buffer::with_lines(["Hello", "World"]);

        let mut expected = Cell::default();
        expected.set_symbol("H");

        assert_eq!(buf.cell((0, 0)), Some(&expected));
        assert_eq!(buf.cell((10, 10)), None);
        assert_eq!(buf.cell(Position::new(0, 0)), Some(&expected));
        assert_eq!(buf.cell(Position::new(10, 10)), None);
    }

    #[test]
    fn test_cell_mut() {
        let mut buf = Buffer::with_lines(["Hello", "World"]);

        let mut expected = Cell::default();
        expected.set_symbol("H");

        assert_eq!(buf.cell_mut((0, 0)), Some(&mut expected));
        assert_eq!(buf.cell_mut((10, 10)), None);
        assert_eq!(buf.cell_mut(Position::new(0, 0)), Some(&mut expected));
        assert_eq!(buf.cell_mut(Position::new(10, 10)), None);
    }

    #[rstest]
    #[case::single_row(Rect::new(0, 0, 57, 1), (1, 1))]
    #[case::zero_width(Rect::new(10, 10, 0, 1), (10, 10))]
    #[case::zero_height(Rect::new(10, 10, 1, 0), (10, 10))]
    #[case::empty(Rect::ZERO, (0, 0))]
    #[case::left(Rect::new(10, 10, 10, 10), (9, 10))]
    #[case::top(Rect::new(10, 10, 10, 10), (10, 9))]
    #[case::right(Rect::new(10, 10, 10, 10), (20, 10))]
    #[case::bottom(Rect::new(10, 10, 10, 10), (10, 20))]
    #[case::maximum_position(Rect::new(0, 0, 1, 1), (u16::MAX, u16::MAX))]
    fn cell_access_out_of_bounds_returns_none(#[case] area: Rect, #[case] position: (u16, u16)) {
        let mut buf = Buffer::empty(area);
        let expected = buf.clone();
        assert_eq!(buf.cell(position), None);
        assert_eq!(buf.cell(Position::from(position)), None);
        assert_eq!(buf.cell_mut(position), None);
        assert_eq!(buf.cell_mut(Position::from(position)), None);
        assert_eq!(buf, expected);
    }

    #[rstest]
    #[should_panic(expected = "index outside of buffer")]
    fn get_panics_on_empty_or_single_row_buffer(
        #[values(
            Rect::ZERO,
            Rect::new(0, 0, 0, 1),
            Rect::new(0, 0, 57, 0),
            Rect::new(0, 0, 57, 1)
        )]
        area: Rect,
    ) {
        let buf = Buffer::empty(area);
        #[allow(deprecated)]
        let _ = buf.get(1, 1);
    }

    #[rstest]
    #[should_panic(expected = "index outside of buffer")]
    fn get_mut_panics_on_empty_or_single_row_buffer(
        #[values(
            Rect::ZERO,
            Rect::new(0, 0, 0, 1),
            Rect::new(0, 0, 57, 0),
            Rect::new(0, 0, 57, 1)
        )]
        area: Rect,
    ) {
        let mut buf = Buffer::empty(area);
        #[allow(deprecated)]
        let _ = buf.get_mut(1, 1);
    }

    #[rstest]
    #[should_panic(expected = "index outside of buffer")]
    fn index_of_panics_on_empty_or_single_row_buffer(
        #[values(
            Rect::ZERO,
            Rect::new(0, 0, 0, 1),
            Rect::new(0, 0, 57, 0),
            Rect::new(0, 0, 57, 1)
        )]
        area: Rect,
    ) {
        let buf = Buffer::empty(area);
        let _ = buf.index_of(1, 1);
    }

    #[rstest]
    #[should_panic(expected = "index outside of buffer")]
    fn index_panics_on_empty_or_single_row_buffer(
        #[values(
            Rect::ZERO,
            Rect::new(0, 0, 0, 1),
            Rect::new(0, 0, 57, 0),
            Rect::new(0, 0, 57, 1)
        )]
        area: Rect,
    ) {
        let buf = Buffer::empty(area);
        let _ = &buf[(1, 1)];
    }

    #[rstest]
    #[should_panic(expected = "index outside of buffer")]
    fn index_mut_panics_on_empty_or_single_row_buffer(
        #[values(
            Rect::ZERO,
            Rect::new(0, 0, 0, 1),
            Rect::new(0, 0, 57, 0),
            Rect::new(0, 0, 57, 1)
        )]
        area: Rect,
    ) {
        let mut buf = Buffer::empty(area);
        buf[(1, 1)].set_symbol("A");
    }

    #[rstest]
    #[case::empty_content(Rect::new(0, 0, 57, 1), (1, 1), "", 5)]
    #[case::single_row(Rect::new(0, 0, 57, 1), (1, 1), "A", 5)]
    #[case::left(Rect::new(10, 10, 10, 10), (9, 10), "A", 5)]
    #[case::top(Rect::new(10, 10, 10, 10), (10, 9), "A", 5)]
    #[case::bottom(Rect::new(10, 10, 10, 10), (10, 20), "A", 5)]
    #[case::zero_height(Rect::new(0, 0, 57, 0), (1, 0), "A", 5)]
    #[case::zero_width_start(Rect::new(10, 10, 0, 1), (10, 10), "A", 5)]
    #[case::zero_width_left(Rect::new(10, 10, 0, 1), (9, 10), "A", 5)]
    #[case::zero_width_limit(Rect::new(0, 0, 57, 1), (1, 0), "A", 0)]
    #[case::wide_grapheme_does_not_fit(Rect::new(0, 0, 57, 1), (1, 0), "界", 1)]
    #[case::right_edge(Rect::new(0, 0, 57, 1), (57, 0), "A", 5)]
    #[case::past_right_edge(Rect::new(0, 0, 57, 1), (58, 0), "A", 5)]
    #[case::zero_width_buffer(Rect::new(0, 0, 0, 1), (0, 0), "A", 5)]
    #[case::empty_buffer(Rect::ZERO, (0, 0), "A", 5)]
    #[case::control_characters(Rect::new(0, 0, 57, 1), (1, 0), "\n\t", 5)]
    #[case::zero_width_grapheme(Rect::new(0, 0, 57, 1), (1, 0), "\u{200B}", 5)]
    fn text_setters_out_of_bounds_or_empty_writes_are_noops(
        #[case] area: Rect,
        #[case] position: (u16, u16),
        #[case] content: &str,
        #[case] max_width: u16,
    ) {
        let mut buf = Buffer::empty(area);
        let expected = buf.clone();
        let (x, y) = position;
        assert_eq!(
            buf.set_stringn(x, y, content, usize::from(max_width), Style::new()),
            position
        );
        assert_eq!(buf.set_span(x, y, &Span::raw(content), max_width), position);
        assert_eq!(buf.set_line(x, y, &Line::raw(content), max_width), position);
        assert_eq!(buf, expected);
        if !area.contains(Position::new(x, y)) {
            buf.set_string(x, y, content, Style::new());
            assert_eq!(buf, expected);
        }
    }

    #[test]
    #[cfg_attr(debug_assertions, should_panic(expected = "outside the buffer"))]
    #[cfg_attr(not(debug_assertions), should_panic(expected = "divisor of zero"))]
    fn pos_of_panics_on_zero_width_buffer() {
        let _ = Buffer::empty(Rect::new(0, 0, 0, 1)).pos_of(0);
    }

    #[test]
    #[cfg(not(debug_assertions))]
    #[should_panic(expected = "y overflow")]
    fn pos_of_panics_on_coordinate_overflow() {
        let _ = Buffer::empty(Rect::new(0, u16::MAX, 1, 0)).pos_of(1);
    }

    #[test]
    fn index() {
        let buf = Buffer::with_lines(["Hello", "World"]);

        let mut expected = Cell::default();
        expected.set_symbol("H");

        assert_eq!(buf[(0, 0)], expected);
    }

    #[rstest]
    #[case::left(9, 10)]
    #[case::top(10, 9)]
    #[case::right(20, 10)]
    #[case::bottom(10, 20)]
    #[should_panic(
        expected = "index outside of buffer: the area is Rect { x: 10, y: 10, width: 10, height: 10 } but index is"
    )]
    fn index_out_of_bounds_panics(#[case] x: u16, #[case] y: u16) {
        let rect = Rect::new(10, 10, 10, 10);
        let buf = Buffer::empty(rect);
        let _ = buf[(x, y)];
    }

    #[test]
    fn index_mut() {
        let mut buf = Buffer::with_lines(["Cat", "Dog"]);
        buf[(0, 0)].set_symbol("B");
        buf[Position::new(0, 1)].set_symbol("L");
        assert_eq!(buf, Buffer::with_lines(["Bat", "Log"]));
    }

    #[rstest]
    #[case::left(9, 10)]
    #[case::top(10, 9)]
    #[case::right(20, 10)]
    #[case::bottom(10, 20)]
    #[should_panic(
        expected = "index outside of buffer: the area is Rect { x: 10, y: 10, width: 10, height: 10 } but index is"
    )]
    fn index_mut_out_of_bounds_panics(#[case] x: u16, #[case] y: u16) {
        let mut buf = Buffer::empty(Rect::new(10, 10, 10, 10));
        buf[(x, y)].set_symbol("A");
    }

    #[test]
    fn set_string() {
        let area = Rect::new(0, 0, 5, 1);
        let mut buffer = Buffer::empty(area);

        // Zero-width
        buffer.set_stringn(0, 0, "aaa", 0, Style::default());
        assert_eq!(buffer, Buffer::with_lines(["     "]));

        buffer.set_string(0, 0, "aaa", Style::default());
        assert_eq!(buffer, Buffer::with_lines(["aaa  "]));

        // Width limit:
        buffer.set_stringn(0, 0, "bbbbbbbbbbbbbb", 4, Style::default());
        assert_eq!(buffer, Buffer::with_lines(["bbbb "]));

        buffer.set_string(0, 0, "12345", Style::default());
        assert_eq!(buffer, Buffer::with_lines(["12345"]));

        // Width truncation:
        buffer.set_string(0, 0, "123456", Style::default());
        assert_eq!(buffer, Buffer::with_lines(["12345"]));

        // multi-line
        buffer = Buffer::empty(Rect::new(0, 0, 5, 2));
        buffer.set_string(0, 0, "12345", Style::default());
        buffer.set_string(0, 1, "67890", Style::default());
        assert_eq!(buffer, Buffer::with_lines(["12345", "67890"]));
    }

    #[rstest]
    #[case::empty(0, "", usize::MAX)]
    #[case::whole(0, "abcdef", usize::MAX)]
    #[case::max_width(1, "abcdef", 2)]
    #[case::buffer_edge(3, "abcdef", usize::MAX)]
    #[case::space_and_tilde(0, " ~ ", usize::MAX)]
    fn set_stringn_writes_printable_ascii_like_graphemes(
        #[case] x: u16,
        #[case] string: &str,
        #[case] max_width: usize,
    ) {
        let area = Rect::new(0, 0, 6, 1);
        let style = Style::new().red();
        let mut ascii = Buffer::filled(area, Cell::new("x"));
        let mut graphemes = ascii.clone();
        // A control character is skipped when written, but it keeps the string off the ASCII path.
        let through_graphemes = format!("{string}\u{7}");
        assert_eq!(
            ascii.set_stringn(x, 0, string, max_width, style),
            graphemes.set_stringn(x, 0, through_graphemes, max_width, style)
        );
        assert_eq!(ascii, graphemes);
    }

    #[test]
    fn set_string_multi_width_overwrite() {
        let area = Rect::new(0, 0, 5, 1);
        let mut buffer = Buffer::empty(area);

        // multi-width overwrite
        buffer.set_string(0, 0, "aaaaa", Style::default());
        buffer.set_string(0, 0, "称号", Style::default());
        assert_eq!(buffer, Buffer::with_lines(["称号a"]));
    }

    #[test]
    fn set_string_zero_width() {
        assert_eq!("\u{200B}".cell_width(), 0);

        let area = Rect::new(0, 0, 1, 1);
        let mut buffer = Buffer::empty(area);

        // Leading grapheme with zero width
        let s = "\u{200B}a";
        buffer.set_stringn(0, 0, s, 1, Style::default());
        assert_eq!(buffer, Buffer::with_lines(["a"]));

        // Trailing grapheme with zero with
        let s = "a\u{200B}";
        buffer.set_stringn(0, 0, s, 1, Style::default());
        assert_eq!(buffer, Buffer::with_lines(["a"]));
    }

    #[test]
    fn set_string_double_width() {
        let area = Rect::new(0, 0, 5, 1);
        let mut buffer = Buffer::empty(area);
        buffer.set_string(0, 0, "コン", Style::default());
        assert_eq!(buffer, Buffer::with_lines(["コン "]));

        // Only 1 space left.
        buffer.set_string(0, 0, "コンピ", Style::default());
        assert_eq!(buffer, Buffer::with_lines(["コン "]));
    }

    #[test]
    fn set_string_halfwidth_katakana_with_dakuten() {
        let area = Rect::new(0, 0, 5, 1);

        // Fullwidth katakana: 2 cells
        let mut buffer = Buffer::empty(area);
        buffer.set_string(0, 0, "ガ", Style::default());
        let mut expected = Buffer::empty(area);
        expected.set_string(0, 0, "ガ", Style::default());
        assert_eq!(buffer, expected);

        // Halfwidth katakana (no dakuten): 1 cell
        let mut buffer = Buffer::empty(area);
        buffer.set_string(0, 0, "ｶ", Style::default());
        assert_eq!(buffer.content[0].symbol(), "ｶ");
        assert_eq!(buffer.content[1].symbol(), " ");

        // Halfwidth katakana + non-combining dakuten (U+FF9E): grapheme cluster takes 2 cells
        let mut buffer = Buffer::empty(area);
        buffer.set_string(0, 0, "ｶﾞ", Style::default());
        // The whole grapheme cluster "ｶﾞ" is placed in cell[0], and cell[1] is reset (width=2)
        assert_eq!(buffer.content[0].symbol(), "ｶﾞ");
        assert_eq!(buffer.content[1].symbol(), " "); // reset cell
        assert_eq!(buffer.content[2].symbol(), " ");

        // Halfwidth katakana + non-combining handakuten (U+FF9F): grapheme cluster takes 2 cells
        let mut buffer = Buffer::empty(area);
        buffer.set_string(0, 0, "ﾊﾟ", Style::default());
        assert_eq!(buffer.content[0].symbol(), "ﾊﾟ");
        assert_eq!(buffer.content[1].symbol(), " "); // reset cell
        assert_eq!(buffer.content[2].symbol(), " ");

        // Multiple halfwidth katakana with dakuten: each cluster takes 2 cells (4 total)
        let mut buffer = Buffer::empty(area);
        buffer.set_string(0, 0, "ｶﾞｷﾞ", Style::default());
        assert_eq!(buffer.content[0].symbol(), "ｶﾞ"); // first cluster: width 2
        assert_eq!(buffer.content[1].symbol(), " "); // reset by first cluster
        assert_eq!(buffer.content[2].symbol(), "ｷﾞ"); // second cluster: width 2
        assert_eq!(buffer.content[3].symbol(), " "); // reset by second cluster
        assert_eq!(buffer.content[4].symbol(), " ");

        // Overflow: only first 2 grapheme clusters fit (4 cells out of 5)
        let mut buffer = Buffer::empty(area);
        buffer.set_string(0, 0, "ｶﾞｷﾞｸﾞ", Style::default());
        assert_eq!(buffer.content[0].symbol(), "ｶﾞ");
        assert_eq!(buffer.content[1].symbol(), " ");
        assert_eq!(buffer.content[2].symbol(), "ｷﾞ");
        assert_eq!(buffer.content[3].symbol(), " ");
        assert_eq!(buffer.content[4].symbol(), " ");
    }

    #[test]
    fn set_string_combining_vs_halfwidth_dakuten() {
        let area = Rect::new(0, 0, 5, 1);

        // Combining dakuten (U+3099): forms 1-cell grapheme cluster with width 1
        let mut buffer1 = Buffer::empty(area);
        let (x1, _) = buffer1.set_stringn(0, 0, "ｶ゙", usize::MAX, Style::default());
        // The combining dakuten merges with ｶ into a single cell (width 1)
        assert_eq!(buffer1.content[0].symbol(), "ｶ゙");
        assert_eq!(buffer1.content[0].cell_width(), 1);
        assert_eq!(x1, 1);

        // Non-combining halfwidth dakuten (U+FF9E): grapheme cluster with width 2
        let mut buffer2 = Buffer::empty(area);
        let (x2, _) = buffer2.set_stringn(0, 0, "ｶﾞ", usize::MAX, Style::default());
        // The grapheme cluster "ｶﾞ" is stored in cell[0], but takes 2 cells width
        assert_eq!(buffer2.content[0].symbol(), "ｶﾞ");
        assert_eq!(buffer2.content[0].cell_width(), 2);
        assert_eq!(x2, 2);
    }

    #[fixture]
    fn small_one_line_buffer() -> Buffer {
        Buffer::empty(Rect::new(0, 0, 5, 1))
    }

    #[rstest]
    #[case::empty("", "     ")]
    #[case::one("1", "1    ")]
    #[case::full("12345", "12345")]
    #[case::overflow("123456", "12345")]
    fn set_line_raw(
        mut small_one_line_buffer: Buffer,
        #[case] content: &str,
        #[case] expected: &str,
    ) {
        let line = Line::raw(content);
        small_one_line_buffer.set_line(0, 0, &line, 5);

        // note: testing with empty / set_string here instead of with_lines because with_lines calls
        // set_line
        let mut expected_buffer = Buffer::empty(small_one_line_buffer.area);
        expected_buffer.set_string(0, 0, expected, Style::default());
        assert_eq!(small_one_line_buffer, expected_buffer);
    }

    #[rstest]
    #[case::empty("", "     ")]
    #[case::one("1", "1    ")]
    #[case::full("12345", "12345")]
    #[case::overflow("123456", "12345")]
    fn set_line_styled(
        mut small_one_line_buffer: Buffer,
        #[case] content: &str,
        #[case] expected: &str,
    ) {
        let color = Color::Blue;
        let line = Line::styled(content, color);
        small_one_line_buffer.set_line(0, 0, &line, 5);

        // note: manually testing the contents here as the Buffer::with_lines calls set_line
        let actual_contents = small_one_line_buffer
            .content
            .iter()
            .map(Cell::symbol)
            .join("");
        let actual_styles = small_one_line_buffer
            .content
            .iter()
            .map(|c| c.fg)
            .collect_vec();

        // set_line only sets the style for non-empty cells (unlike Line::render which sets the
        // style for all cells)
        let expected_styles = iter::repeat_n(color, content.len().min(5))
            .chain(iter::repeat_n(
                Color::default(),
                5_usize.saturating_sub(content.len()),
            ))
            .collect_vec();
        assert_eq!(actual_contents, expected);
        assert_eq!(actual_styles, expected_styles);
    }

    #[test]
    fn set_style() {
        let mut buffer = Buffer::with_lines(["aaaaa", "bbbbb", "ccccc"]);
        buffer.set_style(Rect::new(0, 1, 5, 1), Style::new().red());
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "aaaaa".into(),
            "bbbbb".red(),
            "ccccc".into(),
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn set_style_does_not_panic_when_out_of_area() {
        let mut buffer = Buffer::with_lines(["aaaaa", "bbbbb", "ccccc"]);
        buffer.set_style(Rect::new(0, 1, 10, 3), Style::new().red());
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "aaaaa".into(),
            "bbbbb".red(),
            "ccccc".red(),
        ]);
        assert_eq!(buffer, expected);
    }

    #[rstest]
    #[case::left(5, 1)]
    #[case::right(30, 1)]
    #[case::above(15, 0)]
    #[case::below(15, 2)]
    fn set_stringn_out_of_area_is_noop(#[case] x: u16, #[case] y: u16) {
        let area = Rect::new(10, 1, 20, 1);
        let mut buffer = Buffer::empty(area);
        let pos = buffer.set_stringn(x, y, "hello", 10, Style::default());
        assert_eq!(pos, (x, y));
        assert_eq!(buffer, Buffer::empty(area));
    }

    #[test]
    fn with_lines() {
        #[rustfmt::skip]
        let buffer = Buffer::with_lines([
            "┌────────┐",
            "│コンピュ│",
            "│ーa 上で│",
            "└────────┘",
        ]);
        assert_eq!(buffer.area.x, 0);
        assert_eq!(buffer.area.y, 0);
        assert_eq!(buffer.area.width, 10);
        assert_eq!(buffer.area.height, 4);
    }

    #[test]
    fn set_style_ignores_an_area_without_columns() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 2, 2));
        buffer.set_style(Rect::new(2, 0, 0, 2), Style::new().red());
        assert_eq!(buffer, Buffer::empty(Rect::new(0, 0, 2, 2)));
    }

    #[test]
    fn diff_empty_empty() {
        let area = Rect::new(0, 0, 40, 40);
        let prev = Buffer::empty(area);
        let next = Buffer::empty(area);
        let diff = prev.diff(&next);
        assert_eq!(diff, []);
    }

    #[test]
    fn diff_empty_filled() {
        let area = Rect::new(0, 0, 40, 40);
        let prev = Buffer::empty(area);
        let next = Buffer::filled(area, Cell::new("a"));
        let diff = prev.diff_iter(&next);
        assert_eq!(diff.count(), 40 * 40);
    }

    #[test]
    fn diff_filled_filled() {
        let area = Rect::new(0, 0, 40, 40);
        let prev = Buffer::filled(area, Cell::new("a"));
        let next = Buffer::filled(area, Cell::new("a"));
        let diff = prev.diff(&next);
        assert_eq!(diff, []);
    }

    #[test]
    fn diff_single_width() {
        let prev = Buffer::with_lines([
            "          ",
            "┌Title─┐  ",
            "│      │  ",
            "│      │  ",
            "└──────┘  ",
        ]);
        let next = Buffer::with_lines([
            "          ",
            "┌TITLE─┐  ",
            "│      │  ",
            "│      │  ",
            "└──────┘  ",
        ]);
        let diff = prev.diff(&next);
        assert_eq!(
            diff,
            [
                (2, 1, &Cell::new("I")),
                (3, 1, &Cell::new("T")),
                (4, 1, &Cell::new("L")),
                (5, 1, &Cell::new("E")),
            ]
        );
    }

    #[test]
    fn diff_multi_width() {
        #[rustfmt::skip]
        let prev = Buffer::with_lines([
            "┌Title─┐  ",
            "└──────┘  ",
        ]);
        #[rustfmt::skip]
        let next = Buffer::with_lines([
            "┌称号──┐  ",
            "└──────┘  ",
        ]);
        let diff = prev.diff(&next);
        assert_eq!(
            diff,
            [
                (1, 0, &Cell::new("称")),
                // Skipped "i"
                (3, 0, &Cell::new("号")),
                // Skipped "l"
                (5, 0, &Cell::new("─")),
            ]
        );
    }

    #[test]
    fn diff_multi_width_offset() {
        let prev = Buffer::with_lines(["┌称号──┐"]);
        let next = Buffer::with_lines(["┌─称号─┐"]);

        let diff = prev.diff(&next);
        assert_eq!(
            diff,
            [
                (1, 0, &Cell::new("─")),
                (2, 0, &Cell::new("称")),
                (4, 0, &Cell::new("号")),
            ]
        );
    }

    #[test]
    fn merge_diff_idempotent() {
        let mut prev = Buffer::with_lines(["123"]);
        let next = Buffer::with_lines(["456"]);
        prev.merge(&next);

        let diff = prev.diff(&next);
        assert_eq!(diff, []);
    }

    #[test]
    fn merge_diff_forcedwidth() {
        let mut prev = Buffer::with_lines(["123"]);
        let mut next = Buffer::empty(Rect::new(0, 0, 3, 1));
        next.cell_mut((0, 0))
            .unwrap()
            .set_symbol("456")
            .set_diff_option(CellDiffOption::ForcedWidth(NonZeroU16::new(3).unwrap()));
        prev.merge(&next);

        let diff = prev.diff(&next);
        assert_eq!(diff, []);
    }

    #[test]
    fn merge_diff_link() {
        let mut prev = Buffer::with_lines(["_".repeat(4)]);
        let mut next = Buffer::empty(Rect::new(0, 0, 4, 1));
        // Squeeze everything into the first cell, remaining cells are irrelevant.
        next.cell_mut((0, 0))
            .unwrap()
            .set_symbol("\x1b]8;;http://example.com\x1b\\link\x1b]8;;\x1b\\")
            .set_diff_option(CellDiffOption::ForcedWidth(NonZeroU16::new(4).unwrap()));
        prev.merge(&next);

        let diff = prev.diff(&next);
        assert_eq!(diff, []);
    }

    #[test]
    fn merge_diff_split_link() {
        let mut prev = Buffer::with_lines(["_".repeat(8)]);
        let mut next = Buffer::empty(Rect::new(0, 0, 8, 1));
        // Squeeze starting sequence and first character in first cell.
        next.cell_mut((0, 0))
            .unwrap()
            .set_symbol("\x1b]8;;http://example.com\x1b\\🔗")
            .set_diff_option(CellDiffOption::ForcedWidth(NonZeroU16::new(2).unwrap()));
        // Set inner characters normally.
        next.cell_mut((2, 0)).unwrap().set_symbol("l");
        next.cell_mut((3, 0)).unwrap().set_symbol("i");
        next.cell_mut((4, 0)).unwrap().set_symbol("n");
        next.cell_mut((5, 0)).unwrap().set_symbol("k");
        // Squeeze closing part into last cell.
        next.cell_mut((7, 0))
            .unwrap()
            .set_symbol("🔗\x1b]8;;\x1b\\")
            .set_diff_option(CellDiffOption::ForcedWidth(NonZeroU16::new(2).unwrap()));
        prev.merge(&next);

        let diff = prev.diff(&next);
        assert_eq!(diff, []);
    }

    #[test]
    fn merge_diff_image_sequences() {
        let mut prev = Buffer::empty(Rect::new(0, 0, 20, 1));

        let mut kitty_image_placeholder_start = String::new();
        // The first control sequence is to store the cursors state, including foreground color.
        // It is necessary because we need to introduce a foreground color, but restore later to
        // the previous foreground color, to which we don't have access in this buffer.
        // At this point, the symbol width is already greater than one and would cause the next
        // cell to be skipped, if we don't `set_forced_width(Some(1))`.
        kitty_image_placeholder_start.push_str("\x1b[s");
        // The second control sequence sets the foreground color to some 24 bit value, which is an
        // imaginary "kitty protocol image id".
        kitty_image_placeholder_start.push_str("\x1b[38;2;0;0;0m");
        // The following are some special (reserved) unicode placeholder symbols.
        // 10EEEE is the actual placeholder, and the 3 following characters would contain some row,
        // column, and extra "image id" data.
        kitty_image_placeholder_start.push_str("\u{10EEEE}\u{305}\u{305}\u{305}");

        prev.cell_mut((0, 0))
            .unwrap()
            .set_symbol(&kitty_image_placeholder_start)
            .set_diff_option(CellDiffOption::ForcedWidth(NonZeroU16::new(1).unwrap()));

        // Add two follow up placeholder symbols that have a natural width of 1.
        prev.cell_mut((1, 0)).unwrap().set_char('\u{10EEEE}');
        prev.cell_mut((2, 0)).unwrap().set_char('\u{10EEEE}');
        // The last symbol also has a control sequence which restores the style, so we need to
        // force the width again to 1 to avoid skipping the next cell.
        prev.cell_mut((3, 0))
            .unwrap()
            .set_symbol("\u{10EEEE}\x1b[u")
            .set_diff_option(CellDiffOption::ForcedWidth(NonZeroU16::new(1).unwrap()));

        let mut buffer = Buffer::filled(Rect::new(0, 0, 20, 1), Cell::new("x"));
        buffer.merge(&prev);

        let diff = buffer.diff(&prev);
        assert_eq!(diff, []);
    }

    #[test]
    fn diff_skip() {
        let prev = Buffer::with_lines(["123"]);
        let mut next = Buffer::with_lines(["456"]);
        for cell in &mut next.content[1..3] {
            cell.set_diff_option(CellDiffOption::Skip);
        }

        let diff = prev.diff(&next);
        assert_eq!(diff, [(0, 0, &Cell::new("4"))],);
    }

    #[rstest]
    #[case::below(Rect::new(0, 0, 2, 2), Rect::new(0, 2, 2, 2), ["11", "11", "22", "22"])]
    #[case::beside(Rect::new(0, 0, 2, 2), Rect::new(2, 0, 2, 2), ["1122", "1122"])]
    #[case::diagonal(Rect::new(2, 2, 2, 2), Rect::new(0, 0, 2, 2), ["22  ", "22  ", "  11", "  11"])]
    #[case::inside(Rect::new(0, 0, 4, 3), Rect::new(1, 1, 2, 1), ["1111", "1221", "1111"])]
    #[case::covering(Rect::new(1, 1, 2, 1), Rect::new(0, 0, 4, 3), ["2222", "2222", "2222"])]
    #[case::empty(Rect::new(0, 0, 2, 2), Rect::ZERO, ["11", "11"])]
    fn merge<'line, Lines>(#[case] one: Rect, #[case] two: Rect, #[case] expected: Lines)
    where
        Lines: IntoIterator,
        Lines::Item: Into<Line<'line>>,
    {
        let mut one = Buffer::filled(one, Cell::new("1"));
        let two = Buffer::filled(two, Cell::new("2"));
        one.merge(&two);
        assert_eq!(one, Buffer::with_lines(expected));
    }

    #[test]
    fn merge_with_offset() {
        let mut one = Buffer::filled(
            Rect {
                x: 3,
                y: 3,
                width: 2,
                height: 2,
            },
            Cell::new("1"),
        );
        let two = Buffer::filled(
            Rect {
                x: 1,
                y: 1,
                width: 3,
                height: 4,
            },
            Cell::new("2"),
        );
        one.merge(&two);
        let mut expected = Buffer::with_lines(["222 ", "222 ", "2221", "2221"]);
        expected.area = Rect {
            x: 1,
            y: 1,
            width: 4,
            height: 4,
        };
        assert_eq!(one, expected);
    }

    /// The first buffer's cells move when the merged buffer is wider, so check that they keep their
    /// style and diff option, and that gaps are filled with empty cells.
    #[test]
    fn merge_keeps_styles_and_diff_options() {
        let mut red = Cell::new("r");
        red.set_fg(Color::Red).set_diff_option(CellDiffOption::Skip);
        let mut blue = Cell::new("b");
        blue.set_bg(Color::Blue)
            .set_diff_option(CellDiffOption::AlwaysUpdate);

        let mut buffer = Buffer::filled(Rect::new(0, 0, 1, 2), red.clone());
        buffer.merge(&Buffer::filled(Rect::new(1, 1, 1, 1), blue.clone()));

        assert_eq!(buffer.area, Rect::new(0, 0, 2, 2));
        assert_eq!(buffer.content, [red.clone(), Cell::EMPTY, red, blue]);
    }

    /// Coordinates are `u16`, but a buffer can hold more cells than a `u16` can count. Calculating
    /// cell indexes as `u16` panics in debug builds, and writes to the wrong cells in release
    /// builds. Here, the last row starts at index 256 * 256 = 65,536, one past `u16::MAX`.
    #[test]
    fn merge_more_cells_than_u16_max() {
        let mut buffer = Buffer::filled(Rect::new(0, 0, 256, 256), Cell::new("a"));
        let last_row = Buffer::filled(Rect::new(0, 256, 256, 1), Cell::new("b"));

        buffer.merge(&last_row);

        let mut expected = Buffer::filled(Rect::new(0, 0, 256, 257), Cell::new("a"));
        expected.content[256 * 256..].fill(Cell::new("b"));
        assert_eq!(buffer, expected);
    }

    /// A buffer with fewer cells than `u16::MAX` can still overflow if its `x` offset is added to
    /// the index before the area's offset is subtracted. Here, the last row starts at index
    /// 654 * 100 = 65,400, and adding an `x` of up to 199 goes past `u16::MAX`.
    #[test]
    fn merge_index_plus_x_offset_exceeds_u16_max() {
        let area = Rect::new(100, 0, 100, 655);
        let mut buffer = Buffer::filled(area, Cell::new("a"));
        let first_cell = Buffer::filled(Rect::new(100, 0, 1, 1), Cell::new("b"));

        buffer.merge(&first_cell);

        let mut expected = Buffer::filled(area, Cell::new("a"));
        expected[(100, 0)] = Cell::new("b");
        assert_eq!(buffer, expected);
    }

    #[rstest]
    #[case(CellDiffOption::None, CellDiffOption::Skip, [CellDiffOption::None, CellDiffOption::None, CellDiffOption::Skip, CellDiffOption::Skip, CellDiffOption::Skip, CellDiffOption::Skip])]
    #[case(CellDiffOption::Skip, CellDiffOption::None, [CellDiffOption::Skip, CellDiffOption::Skip, CellDiffOption::None, CellDiffOption::None, CellDiffOption::None, CellDiffOption::None])]
    fn merge_skip(
        #[case] skip_one: CellDiffOption,
        #[case] skip_two: CellDiffOption,
        #[case] expected: [CellDiffOption; 6],
    ) {
        let mut one = {
            let area = Rect {
                x: 0,
                y: 0,
                width: 2,
                height: 2,
            };
            let mut cell = Cell::new("1");
            cell.diff_option = skip_one;
            Buffer::filled(area, cell)
        };
        let two = {
            let area = Rect {
                x: 0,
                y: 1,
                width: 2,
                height: 2,
            };
            let mut cell = Cell::new("2");
            cell.diff_option = skip_two;
            Buffer::filled(area, cell)
        };
        one.merge(&two);
        let skipped = one
            .content()
            .iter()
            .map(|c| c.diff_option)
            .collect::<Vec<_>>();
        assert_eq!(skipped, expected);
    }

    #[test]
    fn with_lines_accepts_into_lines() {
        use crate::style::Stylize;
        let mut buf = Buffer::empty(Rect::new(0, 0, 3, 2));
        buf.set_string(0, 0, "foo", Style::new().red());
        buf.set_string(0, 1, "bar", Style::new().blue());
        assert_eq!(buf, Buffer::with_lines(["foo".red(), "bar".blue()]));
    }

    #[test]
    fn control_sequence_rendered_full() {
        let text = "I \x1b[0;36mwas\x1b[0m here!";

        let mut buffer = Buffer::filled(Rect::new(0, 0, 25, 3), Cell::new("x"));
        buffer.set_string(1, 1, text, Style::new());

        let expected = Buffer::with_lines([
            "xxxxxxxxxxxxxxxxxxxxxxxxx",
            "xI [0;36mwas[0m here!xxxx",
            "xxxxxxxxxxxxxxxxxxxxxxxxx",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn control_sequence_rendered_partially() {
        let text = "I \x1b[0;36mwas\x1b[0m here!";

        let mut buffer = Buffer::filled(Rect::new(0, 0, 11, 3), Cell::new("x"));
        buffer.set_string(1, 1, text, Style::new());

        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "xxxxxxxxxxx",
            "xI [0;36mwa",
            "xxxxxxxxxxx",
        ]);
        assert_eq!(buffer, expected);
    }

    /// Emojis normally contain various characters which should stay part of the Emoji.
    /// This should work fine by utilizing `unicode_segmentation` but a testcase is probably helpful
    /// due to the nature of never perfect Unicode implementations and all of its quirks.
    #[rstest]
    // Shrug without gender or skintone. Has a width of 2 like all emojis have.
    #[case::shrug("🤷", "🤷xxxxx")]
    // Technically this is a (brown) bear, a zero-width joiner and a snowflake
    // As it is joined its a single emoji and should therefore have a width of 2.
    // Prior to unicode-width 0.2, this was incorrectly detected as width 4 for some reason
    #[case::polarbear("🐻‍❄️", "🐻‍❄️xxxxx")]
    // Technically this is an eye, a zero-width joiner and a speech bubble
    // Both eye and speech bubble include a 'display as emoji' variation selector
    // Prior to unicode-width 0.2, this was incorrectly detected as width 4 for some reason
    #[case::eye_speechbubble("👁️‍🗨️", "👁️‍🗨️xxxxx")]
    // Keyboard keycap emoji: base symbol + VS16 for emoji presentation
    // This should render as a single grapheme with width 2.
    #[case::keyboard_emoji("⌨️", "⌨️xxxxx")]
    fn renders_emoji(#[case] input: &str, #[case] expected: &str) {
        use unicode_width::UnicodeWidthChar;

        dbg!(input);
        dbg!(input.len());
        dbg!(
            input
                .graphemes(true)
                .map(|symbol| (
                    symbol,
                    symbol.escape_unicode().to_string(),
                    symbol.cell_width()
                ))
                .collect::<Vec<_>>()
        );
        dbg!(
            input
                .chars()
                .map(|char| (
                    char,
                    char.escape_unicode().to_string(),
                    char.width(),
                    char.is_control()
                ))
                .collect::<Vec<_>>()
        );

        let mut buffer = Buffer::filled(Rect::new(0, 0, 7, 1), Cell::new("x"));
        buffer.set_string(0, 0, input, Style::new());

        let expected = Buffer::with_lines([expected]);
        assert_eq!(buffer, expected);
    }

    /// Regression test for <https://github.com/ratatui/ratatui/issues/1441>
    ///
    /// Previously the `pos_of` function would incorrectly cast the index to a u16 value instead of
    /// using the index as is. This caused incorrect rendering of any buffer with an length > 65535.
    #[test]
    fn index_pos_of_u16_max() {
        let buffer = Buffer::empty(Rect::new(0, 0, 256, 256 + 1));
        assert_eq!(buffer.index_of(255, 255), 65535);
        assert_eq!(buffer.pos_of(65535), (255, 255));

        assert_eq!(buffer.index_of(0, 256), 65536);
        assert_eq!(buffer.pos_of(65536), (0, 256)); // previously (0, 0)

        assert_eq!(buffer.index_of(1, 256), 65537);
        assert_eq!(buffer.pos_of(65537), (1, 256)); // previously (1, 0)

        assert_eq!(buffer.index_of(255, 256), 65791);
        assert_eq!(buffer.pos_of(65791), (255, 256)); // previously (255, 0)
    }

    #[test]
    fn diff_clears_trailing_cell_for_wide_grapheme() {
        // Reproduce: write "ab", then overwrite with a wide emoji like "⌨️"
        let prev = Buffer::with_lines(["ab"]); // width 2 area inferred
        assert_eq!(prev.area.width, 2);

        let mut next = Buffer::with_lines(["  "]); // start with blanks
        next.set_string(0, 0, "⌨️", Style::new());

        // The next buffer contains a wide grapheme occupying cell 0 and implicitly cell 1.
        // The debug formatting shows the hidden trailing space.
        let expected_next = Buffer::with_lines(["⌨️"]);
        assert_eq!(next, expected_next);

        // The diff should include an update for (0,0) to draw the emoji. Depending on
        // terminal behavior, it may or may not be necessary to explicitly clear (1,0).
        // At minimum, ensure the first cell is updated and nothing incorrect is emitted.
        let diff = prev.diff(&next);
        assert!(
            diff.iter()
                .any(|(x, y, c)| *x == 0 && *y == 0 && c.symbol() == "⌨️")
        );
        // And it should explicitly clear the trailing cell (1,0) to avoid leftovers on terminals
        // that don't automatically clear the following cell for wide characters.
        assert!(
            diff.iter()
                .any(|(x, y, c)| *x == 1 && *y == 0 && c.symbol() == " ")
        );
    }

    /// Regression test for a bug where trailing cells of wide VS16 emojis would generate
    /// unnecessary diff updates when only the style (not the symbol) changed.
    ///
    /// This caused visual artifacts when:
    /// 1. A previous widget applied a foreground color to the entire area
    /// 2. A border with VS16 emojis (like ⚠️) was rendered on top
    /// 3. The trailing cells had different styles but the same symbol (space)
    ///
    /// The fix ensures that only symbol changes trigger trailing cell updates,
    /// not style-only changes, since the style of hidden trailing cells is not visible.
    #[test]
    fn diff_ignores_style_only_changes_in_trailing_cells() {
        use crate::style::Color;

        // Previous buffer: spaces with specific fg color
        let mut prev = Buffer::empty(Rect::new(0, 0, 3, 1));
        prev.content[0].set_symbol(" ");
        prev.content[0].set_fg(Color::LightBlue); // <-- style A
        prev.content[1].set_symbol(" ");
        prev.content[1].set_fg(Color::LightBlue);
        prev.content[2].set_symbol("x");

        // Next buffer: emoji but DIFFERENT style on main cell,
        // trailing cell has same symbol but different style
        let mut next = Buffer::empty(Rect::new(0, 0, 3, 1));
        next.content[0].set_symbol("⚠️"); // emoji symbol
        next.content[0].set_fg(Color::Reset); // <-- style B (DIFFERENT from prev!)
        next.content[1].set_symbol(" "); // same symbol (space), trailing cell (hidden by emoji)
        next.content[1].set_fg(Color::Reset);
        next.content[2].set_symbol("x");

        let diff = prev.diff(&next);

        // The first cell (0,0) SHOULD be in the diff because the symbol changed
        assert!(
            diff.iter().any(|(x, y, _)| *x == 0 && *y == 0),
            "Diff should include first cell (0,0) because the symbol changed"
        );

        // The diff should NOT contain an update for the trailing cell (1, 0)
        // because the symbol is the same (space) - only the style changed,
        // and the style of a hidden trailing cell is not visible.
        assert!(
            !diff.iter().any(|(x, y, _)| *x == 1 && *y == 0),
            "Diff should not include trailing cell (1,0) when only style changed. \
             Found updates: {:?}",
            diff.iter()
                .map(|(x, y, c)| (x, y, c.symbol(), c.fg))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn resize_preserves_cells_at_global_coordinates() {
        let mut buffer = Buffer::with_lines(["0123456789", "abcdefghij", "klmnopqrst"]);
        buffer.resize(Rect::new(1, 1, 5, 1));

        let mut expected = Buffer::with_lines(["bcdef"]);
        expected.area = Rect::new(1, 1, 5, 1);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn resize_width_change_preserves_rows() {
        let mut buffer = Buffer::with_lines(["aaaaa", "bbbbb", "ccccc"]);
        buffer.resize(Rect::new(0, 0, 3, 3));

        assert_eq!(buffer, Buffer::with_lines(["aaa", "bbb", "ccc"]));
    }

    #[test]
    fn resize_width_grow_pads_rows_with_empty_cells() {
        let mut buffer = Buffer::with_lines(["aaa", "bbb"]);
        buffer.resize(Rect::new(0, 0, 5, 2));

        assert_eq!(buffer, Buffer::with_lines(["aaa  ", "bbb  "]));
    }

    #[test]
    fn resize_origin_shift_and_expand_preserves_styles_and_diff_option() {
        use crate::style::{Color, Modifier};

        let mut buffer = Buffer::empty(Rect::new(2, 2, 2, 2));
        let styled = Style::new()
            .fg(Color::Red)
            .bg(Color::Blue)
            .add_modifier(Modifier::BOLD);
        buffer[(2, 2)].set_symbol("A").set_style(styled);
        buffer[(3, 2)].set_symbol("B");
        buffer[(2, 3)].set_symbol("C");
        buffer[(3, 3)]
            .set_symbol("D")
            .set_diff_option(CellDiffOption::Skip);

        buffer.resize(Rect::new(1, 1, 4, 4));

        let mut expected_cell = Cell::new("A");
        expected_cell.set_style(styled);

        assert_eq!(*buffer.area(), Rect::new(1, 1, 4, 4));
        assert_eq!(buffer[(2, 2)], expected_cell);
        assert_eq!(buffer[(3, 2)].symbol(), "B");
        assert_eq!(buffer[(2, 3)].symbol(), "C");
        assert_eq!(buffer[(3, 3)].symbol(), "D");
        assert_eq!(buffer[(3, 3)].diff_option, CellDiffOption::Skip);

        for y in 1..5 {
            for x in 1..5 {
                if !(2..4).contains(&x) || !(2..4).contains(&y) {
                    assert_eq!(buffer[(x, y)], Cell::EMPTY);
                }
            }
        }
    }

    #[test]
    fn resize_disjoint_area_fills_with_empty_cells() {
        let mut buffer = Buffer::with_lines(["abc", "def"]);
        buffer.resize(Rect::new(10, 10, 3, 2));

        assert_eq!(buffer, Buffer::empty(Rect::new(10, 10, 3, 2)));
    }

    #[test]
    fn resize_empty_areas() {
        let mut buffer = Buffer::with_lines(["abc", "def"]);
        buffer.resize(Rect::ZERO);
        assert_eq!(buffer, Buffer::empty(Rect::ZERO));

        buffer.resize(Rect::new(1, 1, 2, 2));
        assert_eq!(buffer, Buffer::empty(Rect::new(1, 1, 2, 2)));

        let mut zero_width = Buffer::with_lines(["abc"]);
        zero_width.resize(Rect::new(1, 1, 0, 3));
        assert_eq!(zero_width, Buffer::empty(Rect::new(1, 1, 0, 3)));

        let mut zero_height = Buffer::with_lines(["abc"]);
        zero_height.resize(Rect::new(1, 1, 3, 0));
        assert_eq!(zero_height, Buffer::empty(Rect::new(1, 1, 3, 0)));
    }

    #[test]
    fn resize_height_only_same_origin_and_width() {
        let mut buffer = Buffer::empty(Rect::new(3, 4, 3, 2));
        buffer.set_string(3, 4, "abc", Style::new());
        buffer.set_string(3, 5, "def", Style::new());

        buffer.resize(Rect::new(3, 4, 3, 4));
        assert_eq!(*buffer.area(), Rect::new(3, 4, 3, 4));
        assert_eq!(buffer[(3, 4)].symbol(), "a");
        assert_eq!(buffer[(5, 5)].symbol(), "f");
        assert_eq!(buffer[(3, 6)], Cell::EMPTY);
        assert_eq!(buffer[(5, 7)], Cell::EMPTY);

        buffer.resize(Rect::new(3, 4, 3, 1));
        assert_eq!(*buffer.area(), Rect::new(3, 4, 3, 1));
        assert_eq!(buffer[(3, 4)].symbol(), "a");
        assert_eq!(buffer[(4, 4)].symbol(), "b");
        assert_eq!(buffer[(5, 4)].symbol(), "c");
        assert_eq!(buffer.cell((3, 5)), None);
    }

    #[test]
    fn resize_large_buffer_above_u16_max() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 256, 257));
        buffer[(2, 256)].set_symbol("Z");

        buffer.resize(Rect::new(1, 256, 4, 1));

        let mut expected = Buffer::empty(Rect::new(1, 256, 4, 1));
        expected[(2, 256)].set_symbol("Z");
        assert_eq!(buffer, expected);
    }

    #[test]
    fn resize_right_edge_resets_split_wide_cells_and_preserves_diff() {
        let mut buffer = Buffer::with_lines(["你好", "abcd"]);
        buffer.resize(Rect::new(0, 0, 3, 2));
        assert_eq!(buffer, Buffer::with_lines(["你 ", "abc"]));

        let empty = Buffer::empty(Rect::new(0, 0, 3, 2));
        let diff: Vec<(u16, u16, &str)> = empty
            .diff_iter(&buffer)
            .map(|(x, y, cell)| (x, y, cell.symbol()))
            .collect();
        assert_eq!(
            diff,
            vec![(0, 0, "你"), (0, 1, "a"), (1, 1, "b"), (2, 1, "c")]
        );

        let mut multi_row = Buffer::with_lines(["你好", "世界", "abcd"]);
        multi_row.resize(Rect::new(0, 0, 3, 3));
        assert_eq!(multi_row, Buffer::with_lines(["你 ", "世 ", "abc"]));

        let mut emoji = Buffer::with_lines(["😀😀", "abcd"]);
        emoji.resize(Rect::new(0, 0, 3, 2));
        assert_eq!(emoji, Buffer::with_lines(["😀 ", "abc"]));

        let mut halfwidth_dakuten = Buffer::with_lines(["ｶﾞｶﾞ", "abcd"]);
        halfwidth_dakuten.resize(Rect::new(0, 0, 3, 2));
        assert_eq!(halfwidth_dakuten, Buffer::with_lines(["ｶﾞ ", "abc"]));
    }

    #[test]
    fn resize_right_edge_resets_split_forced_width_and_covered_cells() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 4, 2));
        buffer[(0, 0)].set_symbol("x");
        buffer[(1, 0)]
            .set_symbol("img")
            .set_diff_option(CellDiffOption::ForcedWidth(NonZeroU16::new(3).unwrap()));
        buffer[(2, 0)].set_diff_option(CellDiffOption::Skip);
        buffer[(3, 0)].set_diff_option(CellDiffOption::Skip);
        buffer.set_string(0, 1, "abcd", Style::new());

        buffer.resize(Rect::new(0, 0, 3, 2));

        assert_eq!(buffer[(0, 0)].symbol(), "x");
        assert_eq!(buffer[(1, 0)], Cell::EMPTY);
        assert_eq!(buffer[(2, 0)], Cell::EMPTY);
        assert_eq!(buffer[(2, 0)].diff_option, CellDiffOption::None);

        let empty = Buffer::empty(Rect::new(0, 0, 3, 2));
        let diff: Vec<(u16, u16, &str)> = empty
            .diff_iter(&buffer)
            .map(|(x, y, cell)| (x, y, cell.symbol()))
            .collect();
        assert_eq!(
            diff,
            vec![(0, 0, "x"), (0, 1, "a"), (1, 1, "b"), (2, 1, "c")]
        );

        let mut wide_forced = Buffer::empty(Rect::new(0, 0, 5, 2));
        wide_forced[(0, 0)].set_symbol("x");
        wide_forced[(1, 0)]
            .set_symbol("img")
            .set_diff_option(CellDiffOption::ForcedWidth(NonZeroU16::new(4).unwrap()));
        for x in 2..5 {
            wide_forced[(x, 0)].set_diff_option(CellDiffOption::Skip);
        }
        wide_forced.set_string(0, 1, "abcde", Style::new());

        wide_forced.resize(Rect::new(1, 0, 3, 2));
        for x in 1..4 {
            assert_eq!(wide_forced[(x, 0)], Cell::EMPTY);
        }
        assert_eq!(wide_forced[(1, 1)].symbol(), "b");
        assert_eq!(wide_forced[(2, 1)].symbol(), "c");
        assert_eq!(wide_forced[(3, 1)].symbol(), "d");
    }

    #[test]
    fn resize_left_edge_resets_covered_skip_and_hidden_cells() {
        let mut with_skip = Buffer::empty(Rect::new(0, 0, 4, 1));
        with_skip[(0, 0)].set_symbol("你");
        with_skip[(1, 0)].set_diff_option(CellDiffOption::Skip);
        with_skip[(2, 0)].set_symbol("a");
        with_skip[(3, 0)].set_symbol("b");

        with_skip.resize(Rect::new(1, 0, 3, 1));
        assert_eq!(with_skip[(1, 0)], Cell::EMPTY);
        assert_eq!(with_skip[(2, 0)].symbol(), "a");
        assert_eq!(with_skip[(3, 0)].symbol(), "b");

        let mut prev = Buffer::with_lines(["ZZZ"]);
        prev.area = Rect::new(1, 0, 3, 1);
        let diff: Vec<(u16, u16, &str)> = prev
            .diff_iter(&with_skip)
            .map(|(x, y, cell)| (x, y, cell.symbol()))
            .collect();
        assert_eq!(diff, vec![(1, 0, " "), (2, 0, "a"), (3, 0, "b")]);

        let mut hidden = Buffer::empty(Rect::new(0, 0, 4, 1));
        hidden[(0, 0)].set_symbol("你");
        hidden[(1, 0)].set_symbol("b");
        hidden[(2, 0)].set_symbol("c");
        hidden[(3, 0)].set_symbol("d");

        hidden.resize(Rect::new(1, 0, 3, 1));
        assert_eq!(hidden[(1, 0)], Cell::EMPTY);
        assert_eq!(hidden[(2, 0)].symbol(), "c");
        assert_eq!(hidden[(3, 0)].symbol(), "d");

        let mut forced = Buffer::empty(Rect::new(0, 0, 5, 1));
        forced[(0, 0)]
            .set_symbol("img")
            .set_diff_option(CellDiffOption::ForcedWidth(NonZeroU16::new(4).unwrap()));
        for x in 1..4 {
            forced[(x, 0)].set_diff_option(CellDiffOption::Skip);
        }
        forced[(4, 0)].set_symbol("e");

        forced.resize(Rect::new(2, 0, 3, 1));
        assert_eq!(forced[(2, 0)], Cell::EMPTY);
        assert_eq!(forced[(3, 0)], Cell::EMPTY);
        assert_eq!(forced[(4, 0)].symbol(), "e");
    }

    #[test]
    fn resize_left_edge_preserves_standalone_skip_and_skipped_wide_cell() {
        let mut standalone_skip = Buffer::empty(Rect::new(0, 0, 4, 1));
        standalone_skip[(0, 0)].set_symbol("x");
        standalone_skip[(1, 0)].set_diff_option(CellDiffOption::Skip);
        standalone_skip[(2, 0)].set_symbol("a");
        standalone_skip[(3, 0)].set_symbol("b");

        standalone_skip.resize(Rect::new(1, 0, 3, 1));
        assert_eq!(standalone_skip[(1, 0)].diff_option, CellDiffOption::Skip);
        assert_eq!(standalone_skip[(2, 0)].symbol(), "a");
        assert_eq!(standalone_skip[(3, 0)].symbol(), "b");

        let mut skipped_wide = Buffer::empty(Rect::new(0, 0, 4, 1));
        skipped_wide[(0, 0)]
            .set_symbol("你")
            .set_diff_option(CellDiffOption::Skip);
        skipped_wide[(1, 0)].set_symbol("a");
        skipped_wide[(2, 0)].set_symbol("b");
        skipped_wide[(3, 0)].set_symbol("c");

        skipped_wide.resize(Rect::new(1, 0, 3, 1));
        assert_eq!(skipped_wide[(1, 0)].symbol(), "a");
        assert_eq!(skipped_wide[(2, 0)].symbol(), "b");
        assert_eq!(skipped_wide[(3, 0)].symbol(), "c");
    }

    #[test]
    fn resize_clips_both_left_and_right_wide_cells() {
        let mut buffer = Buffer::with_lines(["你a好", "vwxyz"]);
        buffer.resize(Rect::new(1, 0, 3, 2));

        let mut expected = Buffer::with_lines([" a ", "wxy"]);
        expected.area = Rect::new(1, 0, 3, 2);
        assert_eq!(buffer, expected);
    }
}
