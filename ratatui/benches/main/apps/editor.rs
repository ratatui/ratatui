//! Highlighted code that scrolls by one line, with line numbers, a scrollbar and a status bar.
//!
//! ```text
//!    47         // If the selected index is out of bounds, set it to the last ite║
//!    48         if state.selected.is_some_and(|s| s >= self.items.len()) {       ║
//!    49             state.select(Some(self.items.len().saturating_sub(1)));      ║
//!    50         }                                                                ║
//!    51                                                                          ║
//!    52         let list_height = list_area.height as usize;                     ║
//!    53         let (first_visible_index, last_visible_index) =                  ║
//!    54             self.get_items_bounds(state.selected, state.offset, list_heig║
//!    55                                                                          ║
//!    56         // Important: this changes the state's offset to be the beginning▼
//!  NORMAL  src/list.rs  40:1
//! ```
//!
//! Highlighting splits each line into many short spans with their own RGB colors, as in editors and
//! diff viewers. It shows the cost per span, and of changing colors often in the output.
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState, StatefulWidget, Widget,
};

const CODE: &str = include_str!("editor.txt");

pub fn render(step: usize, area: Rect, buf: &mut Buffer) {
    let [code, status] = area.layout(&Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(1),
    ]));
    Paragraph::new(code_lines(step, code.height))
        .bg(Color::Rgb(30, 30, 46))
        .render(code, buf);
    // Mark the lines that were added and removed since the last commit, and the current line.
    for (number, row) in (step..).zip(code.rows()) {
        match number % 30 {
            8..12 => buf.set_style(row, Style::new().bg(Color::Rgb(38, 60, 48))),
            20..22 => buf.set_style(row, Style::new().bg(Color::Rgb(74, 40, 52))),
            _ if row.y == code.height / 2 => {
                buf.set_style(row, Style::new().bg(Color::Rgb(49, 50, 68)));
            }
            _ => {}
        }
    }
    let mut scrollbar_state = ScrollbarState::new(1000).position(step % 1000);
    Scrollbar::new(ScrollbarOrientation::VerticalRight).render(code, buf, &mut scrollbar_state);
    Line::from(format!(" NORMAL  src/list.rs  {step}:1"))
        .style(Style::new().fg(Color::Black).bg(Color::Blue))
        .render(status, buf);
}

/// Highlighted code, starting `step` lines into the file.
pub fn code_lines(step: usize, height: u16) -> Vec<Line<'static>> {
    let lines = CODE.lines().cycle().skip(step % CODE.lines().count());
    (step..)
        .zip(lines)
        .take(height.into())
        .map(|(number, line)| highlight(number, line))
        .collect()
}

/// Colors each word of a line, which gives about as many spans as a real highlighter.
fn highlight(number: usize, line: &str) -> Line<'_> {
    let number = Span::styled(format!("{number:>5} "), Color::Rgb(92, 99, 112));
    let words = line.split_inclusive([' ', '(', ')', '.', ',']);
    let words = words.map(|word| Span::styled(word, word_color(word)));
    std::iter::once(number).chain(words).collect()
}

fn word_color(word: &str) -> Color {
    match word.trim_end() {
        "fn" | "let" | "if" | "for" | "in" | "return;" | "mut" | "impl" => {
            Color::Rgb(203, 166, 247)
        }
        word if word.ends_with('(') => Color::Rgb(137, 180, 250),
        word if word.starts_with(char::is_uppercase) => Color::Rgb(249, 226, 175),
        _ => Color::Rgb(205, 214, 244),
    }
}
