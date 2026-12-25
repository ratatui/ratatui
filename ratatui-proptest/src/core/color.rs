use proptest::prelude::*;
use proptest::sample::select;
use ratatui_core::style::Color;

use crate::config;

fn color() -> impl Strategy<Value = Color> {
    let named = [
        Color::Reset,
        Color::Black,
        Color::Red,
        Color::Green,
        Color::Yellow,
        Color::Blue,
        Color::Magenta,
        Color::Cyan,
        Color::Gray,
        Color::DarkGray,
        Color::LightRed,
        Color::LightGreen,
        Color::LightYellow,
        Color::LightBlue,
        Color::LightMagenta,
        Color::LightCyan,
        Color::White,
    ];
    prop_oneof![
        select(named.to_vec()),
        any::<u8>().prop_map(Color::Indexed),
        any::<(u8, u8, u8)>().prop_map(|(r, g, b)| Color::Rgb(r, g, b)),
    ]
}

/// Up to eight characters that are either valid in a hex or indexed color, or nearly so.
fn color_like_string() -> impl Strategy<Value = String> {
    let symbols = ["#", "0", "9", "f", "F", "g", "+", "-", " ", "é", "界"];
    let symbols = proptest::collection::vec(select(symbols.to_vec()), 0..=8);
    symbols.prop_map(|symbols| symbols.concat())
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn parses_what_it_displays(color in color()) {
        prop_assert_eq!(color.to_string().parse(), Ok(color));
    }

    #[test]
    fn parsing_does_not_panic(input in prop_oneof![color_like_string(), any::<String>()]) {
        let _ = input.parse::<Color>();
    }
}
