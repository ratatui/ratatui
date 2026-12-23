use proptest::prelude::*;
use ratatui_core::text::Span;
use ratatui_core::widgets::Widget;

use crate::config;
use crate::rules::assert_draws_correctly;
use crate::strategies::{line, placement, string, text};

proptest! {
    #![proptest_config(config())]

    #[test]
    fn span_draws_correctly(content in string(), placement in placement()) {
        let span = Span::raw(content);
        assert_draws_correctly(placement, |area, buffer| (&span).render(area, buffer));
    }

    #[test]
    fn line_draws_correctly(line in line(), placement in placement()) {
        assert_draws_correctly(placement, |area, buffer| (&line).render(area, buffer));
    }

    #[test]
    fn text_draws_correctly(text in text(), placement in placement()) {
        assert_draws_correctly(placement, |area, buffer| (&text).render(area, buffer));
    }
}
