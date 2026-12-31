use proptest::option;
use proptest::prelude::*;
use ratatui_core::widgets::Widget;
use ratatui_widgets::gauge::{Gauge, LineGauge};

use crate::config;
use crate::rules::assert_draws_correctly;
use crate::strategies::{block, line, placement, string};

fn gauge() -> impl Strategy<Value = Gauge<'static>> {
    (0.0..=1.0, option::of(string()), any::<bool>(), block()).prop_map(
        |(ratio, label, use_unicode, block)| {
            let gauge = Gauge::default()
                .ratio(ratio)
                .use_unicode(use_unicode)
                .block(block);
            match label {
                Some(label) => gauge.label(label),
                None => gauge,
            }
        },
    )
}

fn line_gauge() -> impl Strategy<Value = LineGauge<'static>> {
    (0.0..=1.0, option::of(line()), block()).prop_map(|(ratio, label, block)| {
        let gauge = LineGauge::default().ratio(ratio).block(block);
        match label {
            Some(label) => gauge.label(label),
            None => gauge,
        }
    })
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn gauge_draws_correctly(gauge in gauge(), placement in placement()) {
        assert_draws_correctly(placement, |area, buffer| (&gauge).render(area, buffer));
    }

    #[test]
    fn line_gauge_draws_correctly(gauge in line_gauge(), placement in placement()) {
        assert_draws_correctly(placement, |area, buffer| (&gauge).render(area, buffer));
    }
}
