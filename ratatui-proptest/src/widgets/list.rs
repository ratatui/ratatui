use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;
use ratatui_core::widgets::StatefulWidget;
use ratatui_widgets::list::{List, ListDirection, ListState};

use crate::config;
use crate::rules::assert_draws_correctly;
use crate::strategies::{block, index, line, placement, text};

fn list() -> impl Strategy<Value = List<'static>> {
    let items = vec(text(), 0..=8);
    let direction = select(vec![ListDirection::TopToBottom, ListDirection::BottomToTop]);
    (items, direction, line(), any::<bool>(), index(), block()).prop_map(
        |(items, direction, highlight_symbol, repeat, scroll_padding, block)| {
            List::new(items)
                .direction(direction)
                .highlight_symbol(highlight_symbol)
                .repeat_highlight_symbol(repeat)
                .scroll_padding(scroll_padding)
                .block(block)
        },
    )
}

fn list_state() -> impl Strategy<Value = ListState> {
    (index(), option::of(index())).prop_map(|(offset, selected)| {
        ListState::default()
            .with_offset(offset)
            .with_selected(selected)
    })
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn draws_correctly(list in list(), state in list_state(), placement in placement()) {
        assert_draws_correctly(placement, |area, buffer| {
            (&list).render(area, buffer, &mut state.clone());
        });
    }
}
