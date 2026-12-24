use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::widgets::StatefulWidget;
use ratatui_widgets::list::{List, ListDirection, ListState, SelectionMode};

use crate::config;
use crate::rules::assert_draws_correctly;
use crate::strategies::{Navigation, block, index, line, navigation, placement, row_heights, text};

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

fn navigate(state: &mut ListState, navigation: Navigation) {
    match navigation {
        Navigation::Select(index) => state.select(index),
        Navigation::Next => state.select_next(),
        Navigation::Previous => state.select_previous(),
        Navigation::First => state.select_first(),
        Navigation::Last => state.select_last(),
        Navigation::ScrollDown(amount) => state.scroll_down_by(amount),
        Navigation::ScrollUp(amount) => state.scroll_up_by(amount),
    }
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn draws_correctly(list in list(), state in list_state(), placement in placement()) {
        assert_draws_correctly(placement, |area, buffer| {
            (&list).render(area, buffer, &mut state.clone());
        });
    }

    /// The selected item exists and is on screen, however it was selected and however tall the
    /// list is each time it's drawn. The list is always tall enough for the tallest item.
    #[test]
    fn selection_is_visible(
        heights in row_heights(),
        scroll_padding in index(),
        mode in select(vec![SelectionMode::Clamp, SelectionMode::Wrap]),
        steps in vec((navigation(), 3..=10_u16), 1..=4),
    ) {
        let items = heights.iter().map(|&height| "item\n".repeat(height.into()));
        let list = List::new(items).highlight_symbol(">").scroll_padding(scroll_padding);
        let mut state = ListState::default().with_selection_mode(mode);
        for (navigation, height) in steps {
            navigate(&mut state, navigation);

            let mut buffer = Buffer::empty(Rect::new(0, 0, 5, height));
            (&list).render(buffer.area, &mut buffer, &mut state);

            if let Some(selected) = state.selected() {
                prop_assert!(selected < heights.len());
                let is_visible = buffer.content.iter().any(|cell| cell.symbol() == ">");
                prop_assert!(is_visible, "{:?} is not visible\n{:?}", state, buffer);
            }
        }
    }
}
