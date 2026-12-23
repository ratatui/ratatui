use proptest::prelude::*;
use proptest::sample::select;
use ratatui_core::widgets::StatefulWidget;
use ratatui_widgets::scrollbar::{Scrollbar, ScrollbarOrientation, ScrollbarState};

use crate::config;
use crate::rules::assert_draws_correctly;
use crate::strategies::{index, placement};

fn scrollbar() -> impl Strategy<Value = Scrollbar<'static>> {
    let orientation = select(vec![
        ScrollbarOrientation::VerticalRight,
        ScrollbarOrientation::VerticalLeft,
        ScrollbarOrientation::HorizontalBottom,
        ScrollbarOrientation::HorizontalTop,
    ]);
    // Scrollbars are one column wide, so a wider symbol would not fit.
    let symbol = select(vec![None, Some("↑")]);
    (orientation, symbol.clone(), symbol).prop_map(|(orientation, begin, end)| {
        Scrollbar::new(orientation)
            .begin_symbol(begin)
            .end_symbol(end)
    })
}

fn scrollbar_state() -> impl Strategy<Value = ScrollbarState> {
    (index(), index(), index()).prop_map(|(content_length, position, viewport_length)| {
        ScrollbarState::new(content_length)
            .position(position)
            .viewport_content_length(viewport_length)
    })
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn draws_correctly(
        scrollbar in scrollbar(),
        state in scrollbar_state(),
        placement in placement(),
    ) {
        assert_draws_correctly(placement, |area, buffer| {
            scrollbar.clone().render(area, buffer, &mut state.clone());
        });
    }
}
