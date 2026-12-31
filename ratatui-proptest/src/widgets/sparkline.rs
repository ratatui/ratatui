use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;
use ratatui_core::widgets::Widget;
use ratatui_widgets::sparkline::{RenderDirection, Sparkline};

use crate::config;
use crate::rules::assert_draws_correctly;
use crate::strategies::{block, placement, value};

fn sparkline() -> impl Strategy<Value = Sparkline<'static>> {
    let data = vec(option::of(value()), 0..=48);
    let direction = select(vec![
        RenderDirection::LeftToRight,
        RenderDirection::RightToLeft,
    ]);
    (data, option::of(value()), direction, block()).prop_map(|(data, max, direction, block)| {
        let sparkline = Sparkline::default()
            .data(data)
            .direction(direction)
            .block(block);
        match max {
            Some(max) => sparkline.max(max),
            None => sparkline,
        }
    })
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn draws_correctly(sparkline in sparkline(), placement in placement()) {
        assert_draws_correctly(placement, |area, buffer| (&sparkline).render(area, buffer));
    }
}
