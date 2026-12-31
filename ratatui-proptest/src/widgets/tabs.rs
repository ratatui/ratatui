use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use ratatui_core::widgets::Widget;
use ratatui_widgets::tabs::Tabs;

use crate::config;
use crate::rules::assert_draws_correctly;
use crate::strategies::{block, index, line, placement, string};

fn tabs() -> impl Strategy<Value = Tabs<'static>> {
    let titles = vec(line(), 0..=6);
    let padding = (line(), line());
    (titles, option::of(index()), string(), padding, block()).prop_map(
        |(titles, selected, divider, (left, right), block)| {
            Tabs::new(titles)
                .select(selected)
                .divider(divider)
                .padding(left, right)
                .block(block)
        },
    )
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn draws_correctly(tabs in tabs(), placement in placement()) {
        assert_draws_correctly(placement, |area, buffer| (&tabs).render(area, buffer));
    }
}
