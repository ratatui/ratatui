use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;
use ratatui_core::buffer::{Buffer, Cell, CellWidth};
use ratatui_core::layout::Rect;
use ratatui_core::style::{Color, Style};

use crate::config;
use crate::rules::assert_stays_in_area;
use crate::strategies::{Placement, area, index, placement, size, string};

/// Two buffers of the same size, small enough that the strings in them often overlap.
fn buffers() -> impl Strategy<Value = (Buffer, Buffer)> {
    (1..=8_u16, 1..=2_u16).prop_flat_map(|(width, height)| {
        let area = Rect::new(0, 0, width, height);
        (buffer(area), buffer(area))
    })
}

/// Later strings are drawn over earlier ones, which can cut wide characters in half.
fn buffer(area: Rect) -> impl Strategy<Value = Buffer> {
    let background = select(vec![Color::Reset, Color::Red, Color::Blue]);
    let string = (0..area.width, 0..area.height, string(), background);
    vec(string, 0..=4).prop_map(move |strings| {
        let mut buffer = Buffer::empty(area);
        for (x, y, content, background) in strings {
            buffer.set_string(x, y, content, Style::new().bg(background));
        }
        buffer
    })
}

/// What a terminal shows, where the cells that a wide character covers hold an empty string.
struct Screen(Buffer);

impl Screen {
    /// Writes every cell that isn't covered by a wide character to its left.
    fn showing(buffer: &Buffer) -> Self {
        let mut screen = Self(Buffer::empty(buffer.area));
        for row in buffer.area.rows() {
            let mut x = row.x;
            while x < row.right() {
                let cell = &buffer[(x, row.y)];
                screen.write(x, row.y, cell);
                x += cell.cell_width().max(1);
            }
        }
        screen
    }

    fn write(&mut self, x: u16, y: u16, cell: &Cell) {
        let right = x + cell.cell_width().max(1);
        for x in x..right {
            self.blank_character(x, y);
            self.0[(x, y)] = cell.clone();
        }
        for x in x + 1..right {
            self.0[(x, y)].set_symbol("");
        }
    }

    /// Terminals blank the whole of a wide character when any part of it is overwritten.
    fn blank_character(&mut self, x: u16, y: u16) {
        let is_covered = |buffer: &Buffer, x| buffer[(x, y)].symbol().is_empty();
        let mut left = x;
        while is_covered(&self.0, left) {
            left -= 1;
        }
        self.0[(left, y)].set_symbol(" ");
        let mut right = left + 1;
        while right < self.0.area.right() && is_covered(&self.0, right) {
            self.0[(right, y)].set_symbol(" ");
            right += 1;
        }
    }
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn set_stringn_stays_on_its_row(
        content in string(),
        max_width in index(),
        placement in placement(),
    ) {
        assert_stays_in_area(placement, |area, buffer| {
            let max_width = max_width.min(area.width.into());
            if !area.is_empty() {
                buffer.set_stringn(area.x, area.y, &content, max_width, Style::new());
            }
        });
    }

    /// The other buffer's cells win where the two overlap, and any cells between them are blank.
    #[test]
    fn merge_keeps_every_cell(placement in placement()) {
        let Placement { area, buffer_area } = placement;
        let mut merged = Buffer::filled(area, Cell::new("a"));

        merged.merge(&Buffer::filled(buffer_area, Cell::new("b")));

        prop_assert_eq!(merged.area, area.union(buffer_area));
        for position in merged.area.positions() {
            let expected = if buffer_area.contains(position) {
                "b"
            } else if area.contains(position) {
                "a"
            } else {
                " "
            };
            prop_assert_eq!(merged[position].symbol(), expected);
        }
    }

    /// Every changed cell is inside the buffer.
    #[test]
    fn diff_stays_in_buffer(
        area in area().prop_filter("needs a cell to draw in", |area| !area.is_empty()),
        before in string(),
        after in string(),
        offset in size(),
    ) {
        let x = area.x + offset % area.width;
        let mut old = Buffer::empty(area);
        old.set_string(area.x, area.y, before, Style::new());
        let mut new = Buffer::empty(area);
        new.set_string(x, area.y, after, Style::new());

        for (x, y, _) in old.diff(&new) {
            prop_assert!(area.contains((x, y).into()));
        }
    }

    /// Writing only the changed cells must show the same thing as drawing the whole new buffer.
    #[test]
    fn diff_shows_new_buffer((old, new) in buffers()) {
        let mut screen = Screen::showing(&old);

        for (x, y, cell) in old.diff_iter(&new) {
            screen.write(x, y, cell);
        }

        prop_assert_eq!(screen.0, Screen::showing(&new).0);
    }
}
