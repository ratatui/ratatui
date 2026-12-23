use proptest::prelude::*;
use ratatui_core::widgets::Widget;

use crate::config;
use crate::rules::assert_draws_correctly;
use crate::strategies::{area, block, placement};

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
}
