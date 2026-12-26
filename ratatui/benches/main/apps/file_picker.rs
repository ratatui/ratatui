//! A picker over 10,000 files, with a preview of the selected one and a popup on top.
//!
//! ```text
//! ┌Find file─────────────────────────────────────────────────────────────────────┐
//! │> component                                                                   │
//! └──────────────────────────────────────────────────────────────────────────────┘
//! ┌10000 files───────────────────────────┐┌component_05040.rs────────────────────┐
//! │macros/src/module_251/component_05035.││ 5040 impl StatefulWidget for &List<'_│
//! │macros/src/module_251┌Keys──────────────────────────────┐ate = ListState;     │
//! │macros/src/module_251│enter    open                     │                     │
//! │macros/src/module_251│ctrl-v   open in a split          │er(self, area: Rect, │
//! │macros/src/module_251│ctrl-y   copy the path            │.set_style(area, self│
//! │macros/src/module_252│ctrl-h   show hidden files        │f.block.as_ref().rend│
//! │macros/src/module_252│tab      select several           │ list_area = self.blo│
//! │macros/src/module_252│esc      close                    │                     │
//! │macros/src/module_252└──────────────────────────────────┘list_area.is_empty() │
//! │macros/src/module_252/component_05044.││ 5049             return;             │
//! └──────────────────────────────────────┘└──────────────────────────────────────┘
//! ```
//!
//! Only a screenful of files is visible, but the app gives them all to [`List`], as many do. It
//! shows the cost of items that are off screen, and of drawing over widgets that are already there.
use std::sync::LazyLock;

use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Clear, List, ListState, Paragraph, Row, StatefulWidget, Table, Widget,
};

use super::editor;

/// The directory and name of each file.
static FILES: LazyLock<Vec<[String; 2]>> = LazyLock::new(|| {
    let crates = ["core", "widgets", "macros", "crossterm"];
    let file = |i: usize| {
        let directory = format!("{}/src/module_{:03}/", crates[i / 100 % 4], i / 20);
        [directory, format!("component_{i:05}.rs")]
    };
    (0..10_000).map(file).collect()
});

pub fn render(step: usize, area: Rect, buf: &mut Buffer) {
    let [query, body] = area.layout(&Layout::vertical([
        Constraint::Length(3),
        Constraint::Fill(1),
    ]));
    let [files, preview] = body.layout(&Layout::horizontal([Constraint::Fill(1); 2]));
    let selected = 5000 + step % 1000;

    Paragraph::new("> component")
        .block(Block::bordered().title("Find file"))
        .render(query, buf);

    let items = FILES.iter().map(|[directory, name]| {
        Line::from(vec![Span::raw(directory).dark_gray(), Span::raw(name)])
    });
    let list = List::new(items)
        .block(Block::bordered().title("10000 files"))
        .highlight_style(Style::new().bg(Color::Blue).bold());
    let mut state = ListState::default()
        .with_offset(selected - 5)
        .with_selected(Some(selected));
    StatefulWidget::render(list, files, buf, &mut state);

    Paragraph::new(editor::code_lines(selected, preview.height))
        .block(Block::bordered().title(FILES[selected][1].as_str()))
        .render(preview, buf);

    render_help(area, buf);
}

fn render_help(area: Rect, buf: &mut Buffer) {
    let popup = area.centered(Constraint::Length(36), Constraint::Length(8));
    let keys = [
        ["enter", "open"],
        ["ctrl-v", "open in a split"],
        ["ctrl-y", "copy the path"],
        ["ctrl-h", "show hidden files"],
        ["tab", "select several"],
        ["esc", "close"],
    ];
    let rows = keys.map(|[key, action]| Row::new([key.cyan(), action.into()]));
    Clear.render(popup, buf);
    let table = Table::new(rows, [Constraint::Length(8), Constraint::Fill(1)])
        .block(Block::bordered().title("Keys"))
        .on_black();
    Widget::render(table, popup, buf);
}
