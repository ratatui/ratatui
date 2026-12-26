//! A table of 10,000 rows whose selection moves down, as in a database or CSV viewer.
//!
//! ```text
//! id       customer                     city           status     items  total   ▲
//! 105035   Grace Hopper                 Zürich         refunded   5      895.45  ║
//! 105036   Alan Turing                  São Paulo      paid       6      32.52   ║
//! 105037   Ada Lovelace                 Wellington     shipped    7      69.59   ║
//! 105038   Grace Hopper                 東京           pending    8      106.66  ║
//! 105039   Alan Turing                  Toronto        refunded   9      143.73  ║
//! 105040   Ada Lovelace                 Zürich         paid       1      180.80  ║
//! 105041   Grace Hopper                 São Paulo      shipped    2      217.87  ║
//! ```
//!
//! Like the file picker it has mostly rows that are off screen, but each has several cells to build
//! and columns to lay out. It shows what a large [`Table`] costs.
use std::sync::LazyLock;

use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style, Stylize};
use ratatui::widgets::{
    Row, Scrollbar, ScrollbarOrientation, ScrollbarState, StatefulWidget, Table, TableState,
};

const COLUMNS: [&str; 6] = ["id", "customer", "city", "status", "items", "total"];

static ORDERS: LazyLock<Vec<[String; COLUMNS.len()]>> = LazyLock::new(|| {
    let customers = ["Ada Lovelace", "Grace Hopper", "Alan Turing"];
    let cities = ["Zürich", "São Paulo", "Wellington", "東京", "Toronto"];
    let statuses = ["paid", "shipped", "pending", "refunded"];
    let order = |i: usize| {
        [
            format!("{}", 100_000 + i),
            customers[i % customers.len()].into(),
            cities[i % cities.len()].into(),
            statuses[i % statuses.len()].into(),
            format!("{}", 1 + i % 9),
            format!("{}.{:02}", i * 37 % 900, i * 7 % 100),
        ]
    };
    (0..10_000).map(order).collect()
});

pub fn render(step: usize, area: Rect, buf: &mut Buffer) {
    let [table_area, scrollbar_area] = area.layout(&Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(1),
    ]));
    let selected = 5000 + step % 1000;

    let rows = ORDERS.iter().enumerate().map(|(i, order)| {
        let background = if i % 2 == 0 {
            Color::Reset
        } else {
            Color::Indexed(235)
        };
        Row::new(order.iter().map(String::as_str)).bg(background)
    });
    let widths = [
        Constraint::Length(8),
        Constraint::Fill(2),
        Constraint::Fill(1),
        Constraint::Length(10),
        Constraint::Length(6),
        Constraint::Length(8),
    ];
    let table = Table::new(rows, widths)
        .header(Row::new(COLUMNS).bold().underlined())
        .row_highlight_style(Style::new().black().on_cyan());
    let mut state = TableState::default()
        .with_offset(selected - 5)
        .with_selected(Some(selected));
    StatefulWidget::render(table, table_area, buf, &mut state);

    let mut scrollbar_state = ScrollbarState::new(ORDERS.len()).position(selected);
    Scrollbar::new(ScrollbarOrientation::VerticalRight).render(
        scrollbar_area,
        buf,
        &mut scrollbar_state,
    );
}
