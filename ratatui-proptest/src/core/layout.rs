use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;
use ratatui_core::layout::{Direction, Layout, Spacing};

use crate::config;
use crate::strategies::{area, constraint, flex, size};

fn layout() -> impl Strategy<Value = Layout> {
    let direction = select(vec![Direction::Horizontal, Direction::Vertical]);
    let spacing = prop_oneof![
        size().prop_map(Spacing::Space),
        size().prop_map(Spacing::Overlap),
    ];
    let margins = (size(), size());
    (
        direction,
        vec(constraint(), 0..=6),
        flex(),
        spacing,
        margins,
    )
        .prop_map(
            |(direction, constraints, flex, spacing, (horizontal, vertical))| {
                Layout::new(direction, constraints)
                    .flex(flex)
                    .spacing(spacing)
                    .horizontal_margin(horizontal)
                    .vertical_margin(vertical)
            },
        )
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn segments_stay_in_area(layout in layout(), area in area()) {
        for segment in layout.split(area).iter() {
            prop_assert!(segment.is_empty() || area.intersection(*segment) == *segment);
        }
    }

    #[test]
    fn segments_are_in_order(layout in layout(), gap in size(), area in area()) {
        let segments = layout.spacing(gap).split(area);
        for pair in segments.windows(2) {
            let is_before = pair[0].right() <= pair[1].left() || pair[0].bottom() <= pair[1].top();
            prop_assert!(is_before, "{} overlaps {}", pair[0], pair[1]);
        }
    }
}
