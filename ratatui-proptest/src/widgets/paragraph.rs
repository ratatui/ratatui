use proptest::option;
use proptest::prelude::*;
use ratatui_core::widgets::Widget;
use ratatui_widgets::paragraph::{Paragraph, Wrap};

use crate::config;
use crate::rules::assert_draws_correctly;
use crate::strategies::{alignment, block, index, placement, text};

fn paragraph() -> impl Strategy<Value = Paragraph<'static>> {
    let wrap = option::of(any::<bool>().prop_map(|trim| Wrap { trim }));
    let scroll = (index(), index());
    (text(), wrap, scroll, alignment(), block()).prop_map(
        |(text, wrap, scroll, alignment, block)| {
            let paragraph = Paragraph::new(text)
                .scroll(scroll)
                .alignment(alignment)
                .block(block);
            match wrap {
                Some(wrap) => paragraph.wrap(wrap),
                None => paragraph,
            }
        },
    )
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn draws_correctly(paragraph in paragraph(), placement in placement()) {
        assert_draws_correctly(placement, |area, buffer| (&paragraph).render(area, buffer));
    }
}
