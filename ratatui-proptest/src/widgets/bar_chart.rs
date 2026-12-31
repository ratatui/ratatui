use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;
use ratatui_core::layout::Direction;
use ratatui_core::widgets::Widget;
use ratatui_widgets::barchart::{Bar, BarChart, BarGroup};

use crate::config;
use crate::rules::assert_draws_correctly;
use crate::strategies::{block, line, placement, size, string, value};

fn bar() -> impl Strategy<Value = Bar<'static>> {
    let label = option::of(line());
    let text_value = option::of(string());
    (value(), label, text_value).prop_map(|(value, label, text_value)| {
        let mut bar = Bar::new(value);
        if let Some(label) = label {
            bar = bar.label(label);
        }
        if let Some(text_value) = text_value {
            bar = bar.text_value(text_value);
        }
        bar
    })
}

fn bar_group() -> impl Strategy<Value = BarGroup<'static>> {
    (vec(bar(), 0..=6), option::of(line())).prop_map(|(bars, label)| {
        let group = BarGroup::new(bars);
        match label {
            Some(label) => group.label(label),
            None => group,
        }
    })
}

fn bar_chart() -> impl Strategy<Value = BarChart<'static>> {
    let groups = vec(bar_group(), 0..=4);
    let sizes = (size(), size(), size());
    let direction = select(vec![Direction::Horizontal, Direction::Vertical]);
    (groups, sizes, direction, option::of(value()), block()).prop_map(
        |(groups, (bar_width, bar_gap, group_gap), direction, max, block)| {
            let chart = BarChart::grouped(groups)
                .bar_width(bar_width)
                .bar_gap(bar_gap)
                .group_gap(group_gap)
                .direction(direction)
                .block(block);
            match max {
                Some(max) => chart.max(max),
                None => chart,
            }
        },
    )
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn draws_correctly(chart in bar_chart(), placement in placement()) {
        assert_draws_correctly(placement, |area, buffer| (&chart).render(area, buffer));
    }
}
