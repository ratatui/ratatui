//! A question with a few answers in the middle of the screen, as in a setup wizard.
//!
//! ```text
//! ┌ New project ─────────────────────────────────────────┐
//! │                                                      │
//! │ Step 2 of 5                                          │
//! │                                                      │
//! │ Which database should the project use? It can be     │
//! │ changed later in the settings.                       │
//! │                                                      │
//! │ > PostgreSQL                                         │
//! │   MySQL                                              │
//! │   SQLite                                             │
//! │   None, I'll add one later                           │
//! │                                                      │
//! │                                                      │
//! └────────────── ↑↓ select   enter confirm   esc cancel ┘
//! ```
//!
//! This is the simplest app: hardly any text and one small change. Nearly all cells are blank, so
//! it shows the least that a frame can cost.
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Style, Stylize};
use ratatui::text::Line;
use ratatui::widgets::{Block, List, ListState, Padding, Paragraph, StatefulWidget, Widget, Wrap};

const DATABASES: [&str; 4] = ["PostgreSQL", "MySQL", "SQLite", "None, I'll add one later"];

pub fn render(step: usize, area: Rect, buf: &mut Buffer) {
    let form = area.centered(Constraint::Length(56), Constraint::Length(14));
    let block = Block::bordered()
        .title(" New project ".bold())
        .title_bottom(Line::from(" ↑↓ select   enter confirm   esc cancel ").right_aligned())
        .padding(Padding::uniform(1));
    let [progress, question, answers] = block.inner(form).layout(&Layout::vertical([
        Constraint::Length(2),
        Constraint::Length(3),
        Constraint::Fill(1),
    ]));
    block.render(form, buf);
    "Step 2 of 5".dark_gray().render(progress, buf);
    Paragraph::new(
        "Which database should the project use? It can be changed later in the settings.",
    )
    .wrap(Wrap { trim: true })
    .render(question, buf);
    let list = List::new(DATABASES)
        .highlight_symbol("> ")
        .highlight_style(Style::new().cyan().bold());
    let mut state = ListState::default().with_selected(Some(step % DATABASES.len()));
    StatefulWidget::render(list, answers, buf, &mut state);
}
