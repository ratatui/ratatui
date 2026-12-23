use proptest::prelude::*;
use proptest::sample::select;
use ratatui_core::text::{Masked, Span, Text};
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
    fn masked_draws_correctly(
        content in string(),
        mask in select(vec!['*', '界', '\n']),
        placement in placement(),
    ) {
        let text = Text::from(Masked::new(content, mask));
        assert_draws_correctly(placement, |area, buffer| (&text).render(area, buffer));
    }

    #[test]
    fn text_draws_correctly(text in text(), placement in placement()) {
        assert_draws_correctly(placement, |area, buffer| (&text).render(area, buffer));
    }
}
