use proptest::prelude::*;
use ratatui_core::buffer::{Buffer, Cell};
use ratatui_core::style::Style;

use crate::config;
use crate::rules::assert_stays_in_area;
use crate::strategies::{Placement, index, placement, size, string};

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
        placement in placement(),
        before in string(),
        after in string(),
        offset in size(),
    ) {
        let area = placement.area;
        prop_assume!(!area.is_empty());
        let x = area.x + offset % area.width;
        let mut old = Buffer::empty(area);
        old.set_string(area.x, area.y, before, Style::new());
        let mut new = Buffer::empty(area);
        new.set_string(x, area.y, after, Style::new());

        for (x, y, _) in old.diff(&new) {
            prop_assert!(area.contains((x, y).into()));
        }
    }
}
