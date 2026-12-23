use jiff::civil::{Date, Weekday};
use proptest::prelude::*;
use proptest::sample::select;
use ratatui_calendar::{CalendarEventStore, Monthly};
use ratatui_core::style::Style;
use ratatui_core::widgets::Widget;

use crate::config;
use crate::rules::assert_draws_correctly;
use crate::strategies::{block, placement};

/// Any date, but often one in the first or last month that jiff supports.
fn date() -> impl Strategy<Value = Date> {
    let year = prop_oneof![Just(-9999_i16), Just(9999), -9999..=9999_i16];
    let month = prop_oneof![Just(1_i8), Just(12), 1..=12_i8];
    (year, month, 1..=28_i8).prop_map(|(year, month, day)| jiff::civil::date(year, month, day))
}

fn calendar() -> impl Strategy<Value = Monthly<'static, CalendarEventStore>> {
    let first_day_of_week = select(Weekday::Sunday.cycle_forward().take(7).collect::<Vec<_>>());
    let shown = any::<[bool; 4]>();
    (date(), first_day_of_week, shown, block()).prop_map(
        |(date, first_day_of_week, [surrounding, weekdays, month, week_numbers], block)| {
            let mut calendar = Monthly::new(date, CalendarEventStore::default())
                .first_day_of_week(first_day_of_week)
                .block(block);
            if surrounding {
                calendar = calendar.show_surrounding(Style::new());
            }
            if weekdays {
                calendar = calendar.show_weekdays_header(Style::new());
            }
            if month {
                calendar = calendar.show_month_header(Style::new());
            }
            if week_numbers {
                calendar = calendar.show_week_numbers(Style::new());
            }
            calendar
        },
    )
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn draws_correctly(calendar in calendar(), placement in placement()) {
        assert_draws_correctly(placement, |area, buffer| (&calendar).render(area, buffer));
    }

    #[test]
    fn size_does_not_panic(calendar in calendar()) {
        let _ = (calendar.width(), calendar.height());
    }
}
