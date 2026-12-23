use proptest::prelude::*;
use proptest::sample::select;
use ratatui_core::buffer::{Buffer, Cell};
use ratatui_core::layout::Offset;
use ratatui_core::style::Color;
use ratatui_core::symbols::merge::MergeStrategy;
use ratatui_core::widgets::Widget;
use ratatui_widgets::block::{Block, Shadow, dimmed};
use ratatui_widgets::borders::{BorderType, Borders};

use crate::config;
use crate::rules::assert_draws_correctly;
use crate::strategies::{Placement, area, block, placement};

/// A shadow and its offset.
fn shadow() -> impl Strategy<Value = (Shadow, Offset)> {
    let shadows = [
        Shadow::overlay().style(Color::Red),
        Shadow::block(),
        Shadow::custom(dimmed()),
    ];
    let distance = || prop_oneof![4 => -3..=3_i32, 1 => any::<i32>()];
    (select(shadows.to_vec()), distance(), distance()).prop_map(|(shadow, x, y)| {
        let offset = Offset::new(x, y);
        (shadow.offset(offset), offset)
    })
}

fn border_type() -> impl Strategy<Value = BorderType> {
    select(vec![
        BorderType::Plain,
        BorderType::Rounded,
        BorderType::Double,
        BorderType::Thick,
        BorderType::LightDoubleDashed,
        BorderType::QuadrantInside,
    ])
}

fn merge_strategy() -> impl Strategy<Value = MergeStrategy> {
    select(vec![
        MergeStrategy::Replace,
        MergeStrategy::Exact,
        MergeStrategy::Fuzzy,
    ])
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn draws_correctly(block in block(), placement in placement()) {
        assert_draws_correctly(placement, |area, buffer| (&block).render(area, buffer));
    }

    #[test]
    fn inner_area_is_inside_block(block in block(), area in area()) {
        let inner = block.inner(area);
        prop_assert!(inner.is_empty() || area.intersection(inner) == inner);
    }

    /// The shadow only changes cells beside the block, and only where it falls.
    #[test]
    fn shadow_stays_beside_block(
        block in block(),
        (shadow, offset) in shadow(),
        Placement { area, buffer_area } in placement(),
    ) {
        let mut expected = Buffer::filled(buffer_area, Cell::new("x"));
        (&block).render(area, &mut expected);
        let mut buffer = Buffer::filled(buffer_area, Cell::new("x"));

        block.shadow(shadow).render(area, &mut buffer);

        let shadow_area = area.offset(offset);
        for position in buffer_area.positions() {
            if area.contains(position) || !shadow_area.contains(position) {
                prop_assert_eq!(&buffer[position], &expected[position], "at {}", position);
            }
        }
    }

    /// Drawing the same borders again joins each line to itself, which changes nothing.
    #[test]
    fn merging_the_same_borders_changes_nothing(
        borders in any::<u8>().prop_map(Borders::from_bits_truncate),
        border_type in border_type(),
        strategy in merge_strategy(),
        area in area(),
    ) {
        let block = Block::new()
            .borders(borders)
            .border_type(border_type)
            .merge_borders(strategy);
        let mut buffer = Buffer::empty(area);
        (&block).render(area, &mut buffer);
        let once = buffer.clone();

        (&block).render(area, &mut buffer);

        prop_assert_eq!(buffer, once);
    }
}
