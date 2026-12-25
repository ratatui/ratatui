use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;
use ratatui_core::buffer::{Buffer, Cell};
use ratatui_core::layout::Rect;
use ratatui_core::text::{Line, Span, Text};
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

/// Text to wrap, with spans that can start and end in the middle of a word.
///
/// Leaves out characters that a paragraph doesn't draw, such as control characters.
fn words() -> impl Strategy<Value = Text<'static>> {
    let symbols = vec!["a", "b", "c", " ", " ", "\u{a0}", "é", "界"];
    let span = vec(select(symbols), 0..=8).prop_map(|symbols| Span::raw(symbols.concat()));
    let line = vec(span, 0..=4).prop_map(Line::from);
    vec(line, 0..=3).prop_map(Text::from)
}

fn without_spaces(text: &str) -> String {
    text.split_whitespace().collect()
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn draws_correctly(paragraph in paragraph(), placement in placement()) {
        assert_draws_correctly(placement, |area, buffer| (&paragraph).render(area, buffer));
    }

    /// Starts at two columns wide, because a wide character can't be drawn in one.
    #[test]
    fn wrapping_keeps_every_word(text in words(), trim in any::<bool>(), width in 2..=12_u16) {
        let expected = without_spaces(&text.to_string());

        // Enough rows for one character on each.
        let mut buffer = Buffer::empty(Rect::new(0, 0, width, 100));
        Paragraph::new(text).wrap(Wrap { trim }).render(buffer.area, &mut buffer);

        let drawn: String = buffer.content.iter().map(Cell::symbol).collect();
        prop_assert_eq!(without_spaces(&drawn), expected);
    }
}
