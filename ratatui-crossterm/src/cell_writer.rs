//! Writing cells to the terminal while tracking what it holds during a draw.

use std::fmt;
use std::io::{self, Write};

use ratatui_core::buffer::{Cell, CellWidth};
use ratatui_core::layout::Position;
use ratatui_core::style::{Color, Modifier};

use crate::crossterm::cursor::MoveTo;
#[cfg(feature = "underline-color")]
use crate::crossterm::style::SetUnderlineColor;
use crate::crossterm::style::{
    Attribute as CrosstermAttribute, Color as CrosstermColor, Colored, Colors as CrosstermColors,
    Print, SetAttribute, SetBackgroundColor, SetColors, SetForegroundColor,
};
use crate::crossterm::{Command, QueueableCommand};
use crate::{IntoCrossterm, attributes};

/// A writer that remembers the cursor position and style it last sent, so it only queues the
/// commands that change them.
///
/// Skipping unchanged cursor moves and style changes keeps the output for a frame small. It
/// borrows the backend's writer for one draw, and every draw starts from a new `CellWriter`, so
/// a draw that fails partway through can't leave stale state behind for the next.
pub struct CellWriter<'a, W> {
    writer: &'a mut W,

    /// The foreground color of the last cell written.
    fg: Color,

    /// The background color of the last cell written.
    bg: Color,

    /// The underline color of the last cell written.
    #[cfg(feature = "underline-color")]
    underline_color: Color,

    /// The modifiers of the last cell written.
    modifier: Modifier,

    /// Where the cursor sits after the last cell written, if its advance is known.
    cursor: Option<Position>,
}

impl<'a, W: Write> CellWriter<'a, W> {
    /// Creates a writer over `writer` that assumes default colors and no modifiers.
    pub const fn new(writer: &'a mut W) -> Self {
        Self {
            writer,
            fg: Color::Reset,
            bg: Color::Reset,
            #[cfg(feature = "underline-color")]
            underline_color: Color::Reset,
            modifier: Modifier::empty(),
            cursor: None,
        }
    }

    /// Writes `cell` at (x, y), sending only the cursor move and style changes it needs.
    #[inline]
    pub fn write_cell(&mut self, x: u16, y: u16, cell: &Cell) -> io::Result<()> {
        self.move_cursor(x, y)?;
        self.set_style(cell)?;
        self.print(cell)?;
        self.advance_cursor(x, y, cell);
        Ok(())
    }

    /// Moves the cursor to (x, y), unless it is already there because this cell directly follows
    /// the last one on the same row.
    #[inline]
    fn move_cursor(&mut self, x: u16, y: u16) -> io::Result<()> {
        if self.cursor != Some(Position { x, y }) {
            self.queue(MoveTo(x, y))?;
        }
        Ok(())
    }

    /// Brings the terminal's style in line with `cell`, sending only the parts that changed.
    #[inline]
    fn set_style(&mut self, cell: &Cell) -> io::Result<()> {
        if cell.modifier != self.modifier {
            let ends_intensity = (self.modifier - cell.modifier).intersects(attributes::INTENSITY);
            self.set_modifier(cell.modifier)?;
            // The Linux console shows bright colors by making the text bold, so ending bold or dim
            // also darkens the color, and dark gray turns black. Send the color again if
            // `set_colors` won't.
            if ends_intensity && cell.fg == self.fg && cell.fg != Color::Reset {
                self.queue(SetForegroundColor(cell.fg.into_crossterm()))?;
            }
        }
        self.set_colors(cell.fg, cell.bg)?;
        #[cfg(feature = "underline-color")]
        self.set_underline_color(cell.underline_color)?;
        Ok(())
    }

    /// Queues only the attributes for modifiers that differ from the last cell, so a cell that
    /// keeps most of its neighbor's style costs a few bytes rather than a full reset.
    ///
    /// Never inlined, as most cells keep the same modifiers and inlining this into the draw loop
    /// makes every cell slower.
    #[inline(never)]
    fn set_modifier(&mut self, modifier: Modifier) -> io::Result<()> {
        for attribute in attributes::changes(self.modifier, modifier) {
            self.queue(SetAttribute(attribute))?;
        }
        self.modifier = modifier;
        Ok(())
    }

    /// Sends whichever of the foreground and background colors differ from the last cell, in one
    /// command when both do.
    ///
    /// Text often changes foreground on an unchanged background (e.g. syntax highlighting), where
    /// resending both makes drawing slower and the output about 50% larger.
    #[inline]
    fn set_colors(&mut self, fg: Color, bg: Color) -> io::Result<()> {
        if fg != self.fg || bg != self.bg {
            // `None` leaves that color as it is.
            let colors = CrosstermColors {
                foreground: (fg != self.fg).then(|| fg.into_crossterm()),
                background: (bg != self.bg).then(|| bg.into_crossterm()),
            };
            self.queue(SetCellColors(colors))?;
            self.fg = fg;
            self.bg = bg;
        }
        Ok(())
    }

    /// Sets the underline color if it differs from the last cell.
    #[cfg(feature = "underline-color")]
    #[inline]
    fn set_underline_color(&mut self, color: Color) -> io::Result<()> {
        if color != self.underline_color {
            self.queue(SetUnderlineColor(color.into_crossterm()))?;
            self.underline_color = color;
        }
        Ok(())
    }

    /// Prints the cell's symbol.
    #[inline]
    fn print(&mut self, cell: &Cell) -> io::Result<()> {
        self.queue(Print(cell.symbol()))
    }

    /// Records where the cursor ends up after printing `cell` at (x, y).
    #[inline]
    fn advance_cursor(&mut self, x: u16, y: u16, cell: &Cell) {
        let width = cell.cell_width();
        // A VS16 cluster's terminal cursor advance is not reliably predictable.
        let uncertain_width = width > 1 && cell.symbol().chars().any(|c| c == '\u{FE0F}');
        self.cursor = if uncertain_width {
            None
        } else {
            x.checked_add(width).map(|x| Position { x, y })
        };
    }

    /// Resets the terminal's colors and modifiers at the end of a draw, so later output isn't
    /// styled by the last cell.
    pub fn reset(mut self) -> io::Result<()> {
        // `SetAttribute(Reset)` alone resets colors too on ANSI terminals, but legacy Windows
        // consoles ignore attributes and only honor the explicit color resets.
        self.queue(SetForegroundColor(CrosstermColor::Reset))?;
        self.queue(SetBackgroundColor(CrosstermColor::Reset))?;
        #[cfg(feature = "underline-color")]
        self.queue(SetUnderlineColor(CrosstermColor::Reset))?;
        self.queue(SetAttribute(CrosstermAttribute::Reset))
    }

    /// Queues `command` on the writer, to be sent with the rest of the frame.
    #[inline]
    fn queue(&mut self, command: impl Command) -> io::Result<()> {
        self.writer.queue(command)?;
        Ok(())
    }
}

/// [`SetColors`] without the cost of [`core::fmt`] for RGB colors, which a frame can hold thousands
/// of.
struct SetCellColors(CrosstermColors);

impl Command for SetCellColors {
    fn write_ansi(&self, f: &mut impl fmt::Write) -> fmt::Result {
        let is_rgb = |color| matches!(color, None | Some(CrosstermColor::Rgb { .. }));
        let CrosstermColors {
            foreground,
            background,
        } = self.0;
        if !is_rgb(foreground) || !is_rgb(background) || Colored::ansi_color_disabled_memoized() {
            return SetColors(self.0).write_ansi(f);
        }
        let mut separator = "\x1b[";
        for (code, color) in [("38;2", foreground), ("48;2", background)] {
            if let Some(CrosstermColor::Rgb { r, g, b }) = color {
                f.write_str(separator)?;
                f.write_str(code)?;
                for channel in [r, g, b] {
                    write_channel(f, channel)?;
                }
                separator = ";";
            }
        }
        f.write_char('m')
    }

    #[cfg(windows)]
    fn execute_winapi(&self) -> io::Result<()> {
        SetColors(self.0).execute_winapi()
    }
}

/// Writes a semicolon and `channel` in decimal, all at once as each write has a cost.
fn write_channel(f: &mut impl fmt::Write, channel: u8) -> fmt::Result {
    let [hundreds, tens, ones] = [channel / 100, channel / 10 % 10, channel % 10].map(|n| b'0' + n);
    let text: &[u8] = match channel {
        0..=9 => &[b';', ones],
        10..=99 => &[b';', tens, ones],
        100..=255 => &[b';', hundreds, tens, ones],
    };
    f.write_str(str::from_utf8(text).expect("digits are ASCII"))
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU16;

    use ratatui_core::backend::Backend;
    use ratatui_core::buffer::{Buffer, CellDiffOption};
    use ratatui_core::layout::Rect;
    use ratatui_core::style::Style;
    use rstest::rstest;

    use super::*;
    use crate::CrosstermBackend;
    use crate::crossterm::queue;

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
    fn set_cell_colors_matches_crossterm() {
        let rgb = |r, g, b| Some(CrosstermColor::Rgb { r, g, b });
        let mut colors = vec![None, Some(CrosstermColor::Reset), Some(CrosstermColor::Red)];
        colors.extend((0..=255).map(|n| rgb(n, 255 - n, n / 2)));
        for &foreground in &colors {
            for &background in &colors {
                let colors = CrosstermColors {
                    foreground,
                    background,
                };
                let (mut actual, mut expected) = (String::new(), String::new());
                SetCellColors(colors).write_ansi(&mut actual).unwrap();
                SetColors(colors).write_ansi(&mut expected).unwrap();
                if colors
                    != (CrosstermColors {
                        foreground: None,
                        background: None,
                    })
                {
                    assert_eq!(actual, expected);
                }
            }
        }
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
    #[case::bold_ends(Modifier::BOLD, Modifier::empty(), Color::DarkGray, true)]
    #[case::dim_ends(Modifier::DIM, Modifier::empty(), Color::DarkGray, true)]
    #[case::bold_becomes_dim(Modifier::BOLD, Modifier::DIM, Color::DarkGray, true)]
    #[case::bold_starts(Modifier::empty(), Modifier::BOLD, Color::DarkGray, false)]
    #[case::italic_ends(Modifier::ITALIC, Modifier::empty(), Color::DarkGray, false)]
    #[case::default_color(Modifier::BOLD, Modifier::empty(), Color::Reset, false)]
    fn draw_resends_unchanged_foreground_when_intensity_ends(
        #[case] from: Modifier,
        #[case] to: Modifier,
        #[case] fg: Color,
        #[case] resends: bool,
    ) {
        let (mut a, mut b) = (Cell::new("a"), Cell::new("b"));
        a.set_style(Style::new().fg(fg).add_modifier(from));
        b.set_style(Style::new().fg(fg).add_modifier(to));
        let output = draw_to_string(&[(0, 0, &a), (1, 0, &b)]);
        let (_, after_a) = output.split_once('a').unwrap();
        let (between, _) = after_a.split_once('b').unwrap();
        let color = SetForegroundColor(fg.into_crossterm()).to_string();
        assert_eq!(between.ends_with(&color), resends, "got: {output:?}");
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
        let mut writer = CellWriter {
            modifier: from,
            ..CellWriter::new(&mut actual)
        };
        writer.set_modifier(to)?;

        let expected: String = expected_attributes
            .iter()
            .map(|attribute| SetAttribute(*attribute).to_string())
            .collect();
        assert_eq!(String::from_utf8(actual).unwrap(), expected);

        Ok(())
    }

    /// The output `CellWriter::reset` writes at the end of every draw.
    fn reset_output() -> String {
        let mut out = Vec::new();
        CellWriter::new(&mut out).reset().unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn draw_sends_an_unchanged_style_once() {
        let mut cell = Cell::new("a");
        cell.set_style(Style::new().fg(Color::Red).bg(Color::Blue));

        let actual = draw_to_string(&[(0, 0, &cell), (1, 0, &cell)]);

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
        expected.extend(reset_output().bytes());
        assert_eq!(actual, String::from_utf8(expected).unwrap());
    }

    #[rstest]
    #[case::neither(Color::Red, Color::Blue, "")]
    #[case::foreground(Color::Green, Color::Blue, "\x1b[38;5;2m")]
    #[case::background(Color::Red, Color::Yellow, "\x1b[48;5;3m")]
    #[case::both(Color::Green, Color::Yellow, "\x1b[38;5;2;48;5;3m")]
    #[case::foreground_reset(Color::Reset, Color::Blue, "\x1b[39m")]
    #[case::background_reset(Color::Red, Color::Reset, "\x1b[49m")]
    fn draw_sends_only_changed_colors(
        #[case] fg: Color,
        #[case] bg: Color,
        #[case] expected: &str,
    ) {
        let mut a = Cell::new("a");
        a.set_fg(Color::Red).set_bg(Color::Blue);
        let mut b = Cell::new("b");
        b.set_fg(fg).set_bg(bg);

        let output = draw_to_string(&[(0, 0, &a), (1, 0, &b)]);

        let (_, after_a) = output.split_once('a').unwrap();
        let (between, _) = after_a.split_once('b').unwrap();
        assert_eq!(between, expected);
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
        expected.extend(reset_output().bytes());
        queue!(expected, MoveTo(1, 0), Print("a")).unwrap();
        expected.extend(reset_output().bytes());
        assert_eq!(out, expected);
    }

    #[cfg(feature = "underline-color")]
    #[test]
    fn draw_sends_underline_color_when_it_changes() {
        let mut cell = Cell::new("a");
        cell.set_style(Style::new().underline_color(Color::Green));

        let actual = draw_to_string(&[(0, 0, &cell), (1, 0, &cell)]);

        let mut expected = Vec::new();
        queue!(
            expected,
            MoveTo(0, 0),
            SetUnderlineColor(CrosstermColor::DarkGreen),
            Print("a"),
            Print("a")
        )
        .unwrap();
        expected.extend(reset_output().bytes());
        assert_eq!(actual, String::from_utf8(expected).unwrap());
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
        expected.extend(reset_output().bytes());
        assert_eq!(backend.writer().bytes, expected);
    }
}
