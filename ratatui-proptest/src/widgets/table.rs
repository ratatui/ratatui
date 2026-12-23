use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use ratatui_core::widgets::StatefulWidget;
use ratatui_widgets::table::{Cell, Row, Table, TableState};

use crate::config;
use crate::rules::assert_stays_in_area;
use crate::strategies::{block, constraint, flex, index, placement, size, text};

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
}
