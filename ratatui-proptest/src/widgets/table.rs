use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Constraint, Rect};
use ratatui_core::widgets::StatefulWidget;
use ratatui_widgets::table::{Cell, Row, Table, TableState};

use crate::config;
use crate::rules::assert_stays_in_area;
use crate::strategies::{
    Navigation, block, constraint, flex, index, navigation, placement, row_heights, size, text,
};

fn row() -> impl Strategy<Value = Row<'static>> {
    let cell = (text(), 0..=4_u16).prop_map(|(text, span)| Cell::new(text).column_span(span));
    let margins = (size(), size());
    (vec(cell, 0..=4), size(), margins).prop_map(|(cells, height, (top_margin, bottom_margin))| {
        Row::new(cells)
            .height(height)
            .top_margin(top_margin)
            .bottom_margin(bottom_margin)
    })
}

fn table() -> impl Strategy<Value = Table<'static>> {
    let rows = vec(row(), 0..=6);
    let columns = (vec(constraint(), 0..=5), size(), flex());
    let header_and_footer = (option::of(row()), option::of(row()));
    (rows, columns, header_and_footer, text(), block()).prop_map(
        |(rows, (widths, column_spacing, flex), (header, footer), highlight_symbol, block)| {
            let mut table = Table::new(rows, widths)
                .column_spacing(column_spacing)
                .flex(flex)
                .highlight_symbol(highlight_symbol)
                .block(block);
            if let Some(header) = header {
                table = table.header(header);
            }
            if let Some(footer) = footer {
                table = table.footer(footer);
            }
            table
        },
    )
}

fn table_state() -> impl Strategy<Value = TableState> {
    let selected = (option::of(index()), option::of(index()));
    (index(), selected).prop_map(|(offset, (row, column))| {
        TableState::new()
            .with_offset(offset)
            .with_selected(row)
            .with_selected_column(column)
    })
}

fn navigate(state: &mut TableState, navigation: Navigation) {
    match navigation {
        Navigation::Select(index) => state.select(index),
        Navigation::Next => state.select_next(),
        Navigation::Previous => state.select_previous(),
        Navigation::First => state.select_first(),
        Navigation::Last => state.select_last(),
        Navigation::ScrollDown(amount) => state.scroll_down_by(amount),
        Navigation::ScrollUp(amount) => state.scroll_up_by(amount),
    }
}

proptest! {
    #![proptest_config(config())]

    /// Doesn't compare tables at different positions. When the column constraints conflict, layout
    /// can choose different widths each time it runs.
    #[test]
    fn stays_in_area(table in table(), state in table_state(), placement in placement()) {
        assert_stays_in_area(placement, |area, buffer| {
            (&table).render(area, buffer, &mut state.clone());
        });
    }

    /// The selected row exists and is on screen, however it was selected and however tall the
    /// table is each time it's drawn. The table is always tall enough for the tallest row.
    #[test]
    fn selection_is_visible(
        heights in row_heights(),
        steps in vec((navigation(), 3..=10_u16), 1..=4),
    ) {
        let rows = heights.iter().map(|&height| Row::new(["row"]).height(height));
        let table = Table::new(rows, [Constraint::Fill(1)]).highlight_symbol(">");
        let mut state = TableState::new();
        for (navigation, height) in steps {
            navigate(&mut state, navigation);

            let mut buffer = Buffer::empty(Rect::new(0, 0, 5, height));
            (&table).render(buffer.area, &mut buffer, &mut state);

            if let Some(selected) = state.selected() {
                prop_assert!(selected < heights.len());
                let is_visible = buffer.content.iter().any(|cell| cell.symbol() == ">");
                prop_assert!(is_visible, "{:?} is not visible\n{:?}", state, buffer);
            }
        }
    }
}
