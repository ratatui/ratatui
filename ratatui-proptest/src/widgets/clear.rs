use proptest::prelude::*;
use ratatui_core::widgets::Widget;
use ratatui_widgets::clear::Clear;

use crate::config;
use crate::rules::assert_draws_correctly;
use crate::strategies::placement;

proptest! {
    #![proptest_config(config())]

    #[test]
    fn draws_correctly(placement in placement()) {
        assert_draws_correctly(placement, |area, buffer| Clear.render(area, buffer));
    }
}
