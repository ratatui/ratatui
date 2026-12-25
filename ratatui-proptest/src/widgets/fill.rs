use proptest::prelude::*;
use proptest::sample::select;
use ratatui_core::widgets::Widget;
use ratatui_widgets::fill::Fill;

use crate::config;
use crate::rules::assert_draws_correctly;
use crate::strategies::placement;

proptest! {
    #![proptest_config(config())]

    #[test]
    fn draws_correctly(symbol in select(vec!["a", "界"]), placement in placement()) {
        let fill = Fill::new(symbol);
        assert_draws_correctly(placement, |area, buffer| (&fill).render(area, buffer));
    }
}
