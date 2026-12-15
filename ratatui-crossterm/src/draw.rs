//! Tracking what the terminal holds while a frame is drawn.

use std::io::{self, Write};

use crossterm::QueueableCommand;
use crossterm::cursor::MoveTo;
#[cfg(feature = "underline-color")]
use crossterm::style::SetUnderlineColor;
use crossterm::style::{
    Attribute as CrosstermAttribute, Color as CrosstermColor, Colors as CrosstermColors,
    SetAttribute, SetBackgroundColor, SetColors, SetForegroundColor,
};
use ratatui_core::buffer::{Cell, CellWidth};
use ratatui_core::layout::Position;
use ratatui_core::style::{Color, Modifier};

use crate::attributes::{ADD_ATTRIBUTES, REMOVE_ATTRIBUTES, matching_attributes};
use crate::{IntoCrossterm, crossterm};

/// The modifiers that `NormalIntensity` clears together.
const INTENSITY: Modifier = Modifier::BOLD.union(Modifier::DIM);

/// What the terminal holds after the cells written so far in a draw.
///
/// Each cell sends only the cursor move and style changes that differ from this state, which
/// keeps the output for a frame small. Every draw starts from a new state, so a draw that fails
/// partway through can't leave a stale one behind for the next.
///
/// The writer is passed to each method rather than held here: holding it measured about 40
/// instructions per cell slower.
#[derive(Debug)]
pub struct TerminalState {
    /// The foreground color of the last cell written.
    fg: Color,

    /// The background color of the last cell written.
    bg: Color,

    /// The underline color of the last cell written.
    #[cfg(feature = "underline-color")]
    underline_color: Color,

    /// The modifiers of the last cell written.
    modifier: Modifier,

    /// Position and width of the last cell written, if the cursor advance it caused is known.
    last: Option<(Position, u16)>,
}

impl TerminalState {
    /// Creates the state of a terminal with default colors and no modifiers.
    pub const fn new() -> Self {
        Self {
            fg: Color::Reset,
            bg: Color::Reset,
            #[cfg(feature = "underline-color")]
            underline_color: Color::Reset,
            modifier: Modifier::empty(),
            last: None,
        }
    }

    /// Moves the cursor to (x, y), unless it is already there because this cell directly follows
    /// the last one on the same row.
    #[inline]
    pub fn move_cursor<W: Write>(&self, writer: &mut W, x: u16, y: u16) -> io::Result<()> {
        if !self.cursor_is_at(x, y) {
            writer.queue(MoveTo(x, y))?;
        }
        Ok(())
    }

    /// Whether the cursor already sits at (x, y) because the last cell printed ends just before
    /// it on the same row.
    #[inline]
    fn cursor_is_at(&self, x: u16, y: u16) -> bool {
        matches!(self.last, Some((p, w)) if p.x.checked_add(w) == Some(x) && y == p.y)
    }

    /// Brings the terminal's style in line with `cell`, sending only the parts that changed.
    #[inline]
    pub fn set_style<W: Write>(&mut self, writer: &mut W, cell: &Cell) -> io::Result<()> {
        self.set_modifier(writer, cell.modifier)?;
        self.set_colors(writer, cell.fg, cell.bg)?;
        #[cfg(feature = "underline-color")]
        self.set_underline_color(writer, cell.underline_color)?;
        Ok(())
    }

    /// Queues only the attributes for modifiers that differ from the last cell, so a cell that
    /// keeps most of its neighbor's style costs a few bytes rather than a full reset.
    #[inline]
    fn set_modifier<W: Write>(&mut self, writer: &mut W, modifier: Modifier) -> io::Result<()> {
        if modifier == self.modifier {
            return Ok(());
        }
        let removed = self.modifier - modifier;
        let mut added = modifier - self.modifier;
        if removed.intersects(INTENSITY) {
            // NormalIntensity clears both bold and dim, so re-add whichever one is kept.
            writer.queue(SetAttribute(CrosstermAttribute::NormalIntensity))?;
            added |= modifier & INTENSITY;
        }
        for attribute in matching_attributes(removed, &REMOVE_ATTRIBUTES) {
            writer.queue(SetAttribute(attribute))?;
        }
        for attribute in matching_attributes(added, &ADD_ATTRIBUTES) {
            writer.queue(SetAttribute(attribute))?;
        }
        self.modifier = modifier;
        Ok(())
    }

    /// Sets the foreground and background colors if either differs from the last cell.
    ///
    /// Both go in one command because a cell's colors usually change together.
    #[inline]
    fn set_colors<W: Write>(&mut self, writer: &mut W, fg: Color, bg: Color) -> io::Result<()> {
        if fg != self.fg || bg != self.bg {
            let colors = CrosstermColors::new(fg.into_crossterm(), bg.into_crossterm());
            writer.queue(SetColors(colors))?;
            self.fg = fg;
            self.bg = bg;
        }
        Ok(())
    }

    /// Sets the underline color if it differs from the last cell.
    #[cfg(feature = "underline-color")]
    #[inline]
    fn set_underline_color<W: Write>(&mut self, writer: &mut W, color: Color) -> io::Result<()> {
        if color != self.underline_color {
            writer.queue(SetUnderlineColor(color.into_crossterm()))?;
            self.underline_color = color;
        }
        Ok(())
    }

    /// Records where the cursor ends up after printing `cell` at (x, y).
    #[inline]
    pub fn advance_cursor(&mut self, x: u16, y: u16, cell: &Cell) {
        let width = cell.cell_width();
        // A VS16 cluster's terminal cursor advance is not reliably predictable.
        let uncertain_width = width > 1 && cell.symbol().chars().any(|c| c == '\u{FE0F}');
        self.last = (!uncertain_width).then_some((Position { x, y }, width));
    }

    /// Resets the terminal's colors and modifiers at the end of a draw, so later output isn't
    /// styled by the last cell.
    #[expect(
        clippy::unused_self,
        reason = "taking the state by value ends its use with the draw"
    )]
    pub fn reset<W: Write>(self, writer: &mut W) -> io::Result<()> {
        // `SetAttribute(Reset)` alone resets colors too on ANSI terminals, but legacy Windows
        // consoles ignore attributes and only honor the explicit color resets.
        writer.queue(SetForegroundColor(CrosstermColor::Reset))?;
        writer.queue(SetBackgroundColor(CrosstermColor::Reset))?;
        #[cfg(feature = "underline-color")]
        writer.queue(SetUnderlineColor(CrosstermColor::Reset))?;
        writer.queue(SetAttribute(CrosstermAttribute::Reset))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU16;

    use crossterm::queue;
    use crossterm::style::Print;
    use ratatui_core::backend::Backend;
    use ratatui_core::buffer::{Buffer, CellDiffOption};
    use ratatui_core::layout::Rect;
    use ratatui_core::style::Style;
    use rstest::rstest;

    use super::*;
    use crate::CrosstermBackend;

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
    fn draw_skips_cursor_move_for_contiguous_cells() {
        let a = Cell::new("a");
        let b = Cell::new("b");
        let output = draw_to_string(&[(0, 0, &a), (1, 0, &b)]);
        assert_eq!(output.matches(&MoveTo(0, 0).to_string()).count(), 1);
        assert!(!output.contains(&MoveTo(1, 0).to_string()));
    }

    #[test]
    fn draw_uses_forced_width_for_cursor_tracking() {
        // A cell with an escape sequence has an arbitrary text width; the forced width tells
        // us how far the terminal cursor actually advances.
        let mut forced = Cell::new("\u{1b}[?25hab");
        forced.set_diff_option(CellDiffOption::ForcedWidth(NonZeroU16::new(2).unwrap()));
        let next = Cell::new("c");
        let output = draw_to_string(&[(0, 0, &forced), (2, 0, &next)]);
        assert!(!output.contains(&MoveTo(2, 0).to_string()));
        let output = draw_to_string(&[(0, 0, &forced), (1, 0, &next)]);
        assert!(output.contains(&MoveTo(1, 0).to_string()));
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
    fn draw_skips_cursor_move_after_wide_symbol_when_contiguous() {
        // The cell right after a wide glyph's trailing column is where the cursor already is.
        let wide = Cell::new("\u{1F600}"); // 😀
        let next = Cell::new("a");
        let output = draw_to_string(&[(0, 0, &wide), (2, 0, &next)]);
        assert!(!output.contains(&MoveTo(2, 0).to_string()));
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
    fn set_modifier_writes_changed_attributes(
        #[case] from: Modifier,
        #[case] to: Modifier,
        #[case] expected_attributes: &[CrosstermAttribute],
    ) -> io::Result<()> {
        let mut actual = Vec::new();
        let mut terminal = TerminalState {
            modifier: from,
            ..TerminalState::new()
        };
        terminal.set_modifier(&mut actual, to)?;

        let mut expected = Vec::new();
        for attribute in expected_attributes {
            queue!(&mut expected, SetAttribute(*attribute))?;
        }

        assert_eq!(actual, expected);

        Ok(())
    }

    /// Renders `content` and returns the emitted bytes.
    fn draw_bytes(content: &[(u16, u16, &Cell)]) -> Vec<u8> {
        let mut out = Vec::new();
        CrosstermBackend::new(&mut out)
            .draw(content.iter().copied())
            .unwrap();
        out
    }

    /// The bytes `TerminalState::reset` writes at the end of every draw.
    fn reset_bytes() -> Vec<u8> {
        let mut out = Vec::new();
        TerminalState::new().reset(&mut out).unwrap();
        out
    }

    #[test]
    fn draw_sends_an_unchanged_style_once() {
        let mut cell = Cell::new("a");
        cell.set_style(Style::new().fg(Color::Red).bg(Color::Blue));

        let actual = draw_bytes(&[(0, 0, &cell), (1, 0, &cell)]);

        let mut expected = Vec::new();
        let colors = CrosstermColors::new(CrosstermColor::DarkRed, CrosstermColor::DarkBlue);
        queue!(
            expected,
            MoveTo(0, 0),
            SetColors(colors),
            Print("a"),
            Print("a")
        )
        .unwrap();
        expected.extend(reset_bytes());
        assert_eq!(actual, expected);
    }

    #[test]
    fn draw_moves_cursor_for_the_first_cell_of_each_draw() {
        let cell = Cell::new("a");
        let mut out = Vec::new();
        let mut backend = CrosstermBackend::new(&mut out);

        backend.draw([(0, 0, &cell)].into_iter()).unwrap();
        backend.draw([(1, 0, &cell)].into_iter()).unwrap();

        let mut expected = Vec::new();
        queue!(expected, MoveTo(0, 0), Print("a")).unwrap();
        expected.extend(reset_bytes());
        queue!(expected, MoveTo(1, 0), Print("a")).unwrap();
        expected.extend(reset_bytes());
        assert_eq!(out, expected);
    }

    #[cfg(feature = "underline-color")]
    #[test]
    fn draw_sends_underline_color_when_it_changes() {
        let mut cell = Cell::new("a");
        cell.set_style(Style::new().underline_color(Color::Green));

        let actual = draw_bytes(&[(0, 0, &cell), (1, 0, &cell)]);

        let mut expected = Vec::new();
        queue!(
            expected,
            MoveTo(0, 0),
            SetUnderlineColor(CrosstermColor::DarkGreen),
            Print("a"),
            Print("a")
        )
        .unwrap();
        expected.extend(reset_bytes());
        assert_eq!(actual, expected);
    }

    /// A writer that fails the first write that would take it past `fail_at` bytes, then accepts
    /// everything after that.
    struct FailOnceWriter {
        bytes: Vec<u8>,
        fail_at: Option<usize>,
    }

    impl Write for FailOnceWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            if self
                .fail_at
                .is_some_and(|limit| self.bytes.len() + buf.len() > limit)
            {
                self.fail_at = None;
                return Err(io::Error::other("write failed"));
            }
            self.bytes.write(buf)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn draw_after_a_failed_draw_resends_cursor_and_style() {
        let mut cell = Cell::new("a");
        cell.set_style(Style::new().fg(Color::Red).bg(Color::Blue));
        let colors = CrosstermColors::new(CrosstermColor::DarkRed, CrosstermColor::DarkBlue);
        let mut before_print = Vec::new();
        queue!(before_print, MoveTo(0, 0), SetColors(colors)).unwrap();
        let writer = FailOnceWriter {
            bytes: Vec::new(),
            fail_at: Some(before_print.len()),
        };
        let mut backend = CrosstermBackend::new(writer);

        let failed = backend.draw([(0, 0, &cell)].into_iter());
        backend.writer_mut().bytes.clear();
        backend.draw([(1, 0, &cell)].into_iter()).unwrap();

        assert!(failed.is_err());
        let mut expected = Vec::new();
        queue!(expected, MoveTo(1, 0), SetColors(colors), Print("a")).unwrap();
        expected.extend(reset_bytes());
        assert_eq!(backend.writer().bytes, expected);
    }
}
