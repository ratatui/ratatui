use criterion::{Criterion, criterion_group};
use jiff::civil::{Weekday, date};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::calendar::{CalendarEventStore, Monthly};
use ratatui::widgets::{Block, Widget};

fn calendar(c: &mut Criterion) {
    let mut group = c.benchmark_group("calendar");

    // February 2026 fits in four rows, while August 2026 needs six.
    for (name, month) in [
        ("four_weeks", date(2026, 2, 1)),
        ("six_weeks", date(2026, 8, 1)),
    ] {
        group.bench_function(format!("render/{name}"), |b| {
            let calendar = Monthly::new(month, CalendarEventStore::default());
            let area = Rect::new(0, 0, calendar.width(), calendar.height());
            let mut buffer = Buffer::empty(area);
            b.iter(|| (&calendar).render(area, &mut buffer));
        });
    }

    let month = date(2026, 8, 1);
    let mut events = CalendarEventStore::default();
    events.add(month, Style::new().yellow().bold());
    events.add(date(2026, 8, 15), Style::new().red());

    group.bench_function("render_styled_with_headers", |b| {
        let calendar = Monthly::new(month, &events)
            .show_month_header(Style::new().bold())
            .show_weekdays_header(Style::new().cyan())
            .show_week_numbers(Style::new().dark_gray())
            .show_surrounding(Style::new().dark_gray())
            .first_day_of_week(Weekday::Monday)
            .block(Block::bordered().title("Calendar"));
        let area = Rect::new(0, 0, calendar.width(), calendar.height());
        let mut buffer = Buffer::empty(area);
        b.iter(|| (&calendar).render(area, &mut buffer));
    });

    group.finish();
}

criterion_group!(benches, calendar);
