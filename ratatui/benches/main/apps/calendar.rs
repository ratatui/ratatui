//! A week of appointments while the window is being resized.
//!
//! ```text
//!           Mon       Tue        Wed       Thu        Fri       Sat        Sun
//! 08:00                      Standup
//! 09:00 Planning
//!
//! 10:00                                           Demo
//! 11:00            Workshop
//!
//! 12:00                                 Interview
//! 13:00
//!
//! ```
//!
//! Layouts are cached, so the other apps only solve theirs once. Here the size is different in each
//! frame, and the hours and days share the space evenly, which takes the solver a lot of work.
//! It shows the cost of layouts that aren't in the cache.
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Stylize};
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Widget};

const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const COLORS: [Color; 3] = [Color::Blue, Color::Green, Color::Magenta];
/// The day, first hour and length of each appointment.
const EVENTS: [(usize, usize, usize, &str); 7] = [
    (0, 1, 2, "Planning"),
    (0, 6, 1, "Review"),
    (1, 3, 3, "Workshop"),
    (2, 0, 1, "Standup"),
    (3, 4, 2, "Interview"),
    (4, 2, 1, "Demo"),
    (4, 7, 3, "Release"),
];

pub fn render(step: usize, area: Rect, buf: &mut Buffer) {
    // 180 sizes with three layouts each, which is more than the layout cache holds.
    let area = Rect {
        width: area.width - (step % 20) as u16,
        height: area.height - (step % 9) as u16,
        ..area
    };
    let [header, body] = area.layout(&Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
    ]));
    let mut columns = [Constraint::Fill(1); 8];
    columns[0] = Constraint::Length(6);
    let [times, days @ ..]: [Rect; 8] = body.layout(&Layout::horizontal(columns));
    let hours: [Rect; 12] = body.layout(&Layout::vertical([Constraint::Fill(1); 12]));

    for (day, name) in days.iter().zip(DAYS) {
        Line::from(name).bold().centered().render(
            Rect {
                x: day.x,
                width: day.width,
                ..header
            },
            buf,
        );
    }
    for (i, hour) in hours.iter().enumerate() {
        Line::from(format!("{:02}:00", i + 8))
            .dark_gray()
            .render(hour.intersection(times), buf);
    }
    for (i, (day, start, length, title)) in EVENTS.into_iter().enumerate() {
        let time = hours[start].union(hours[start + length - 1]);
        Paragraph::new(title)
            .bg(COLORS[i % COLORS.len()])
            .render(days[day].intersection(time), buf);
    }
}
