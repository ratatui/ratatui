//! Conversions between Ratatui and Crossterm colors.
//!
//! The two crates name the 16 standard colors differently: Ratatui's `Red` is Crossterm's
//! `DarkRed`, and Ratatui's `LightRed` is Crossterm's `Red`.

use crossterm::style::Color as CrosstermColor;
use ratatui_core::style::Color;

use crate::{FromCrossterm, IntoCrossterm, crossterm};

impl IntoCrossterm<CrosstermColor> for Color {
    fn into_crossterm(self) -> CrosstermColor {
        match self {
            Self::Reset => CrosstermColor::Reset,
            Self::Black => CrosstermColor::Black,
            Self::Red => CrosstermColor::DarkRed,
            Self::Green => CrosstermColor::DarkGreen,
            Self::Yellow => CrosstermColor::DarkYellow,
            Self::Blue => CrosstermColor::DarkBlue,
            Self::Magenta => CrosstermColor::DarkMagenta,
            Self::Cyan => CrosstermColor::DarkCyan,
            Self::Gray => CrosstermColor::Grey,
            Self::DarkGray => CrosstermColor::DarkGrey,
            Self::LightRed => CrosstermColor::Red,
            Self::LightGreen => CrosstermColor::Green,
            Self::LightBlue => CrosstermColor::Blue,
            Self::LightYellow => CrosstermColor::Yellow,
            Self::LightMagenta => CrosstermColor::Magenta,
            Self::LightCyan => CrosstermColor::Cyan,
            Self::White => CrosstermColor::White,
            Self::Indexed(i) => CrosstermColor::AnsiValue(i),
            Self::Rgb(r, g, b) => CrosstermColor::Rgb { r, g, b },
        }
    }
}

impl FromCrossterm<CrosstermColor> for Color {
    fn from_crossterm(value: CrosstermColor) -> Self {
        match value {
            CrosstermColor::Reset => Self::Reset,
            CrosstermColor::Black => Self::Black,
            CrosstermColor::DarkRed => Self::Red,
            CrosstermColor::DarkGreen => Self::Green,
            CrosstermColor::DarkYellow => Self::Yellow,
            CrosstermColor::DarkBlue => Self::Blue,
            CrosstermColor::DarkMagenta => Self::Magenta,
            CrosstermColor::DarkCyan => Self::Cyan,
            CrosstermColor::Grey => Self::Gray,
            CrosstermColor::DarkGrey => Self::DarkGray,
            CrosstermColor::Red => Self::LightRed,
            CrosstermColor::Green => Self::LightGreen,
            CrosstermColor::Blue => Self::LightBlue,
            CrosstermColor::Yellow => Self::LightYellow,
            CrosstermColor::Magenta => Self::LightMagenta,
            CrosstermColor::Cyan => Self::LightCyan,
            CrosstermColor::White => Self::White,
            CrosstermColor::Rgb { r, g, b } => Self::Rgb(r, g, b),
            CrosstermColor::AnsiValue(v) => Self::Indexed(v),
        }
    }
}
#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case(CrosstermColor::Reset, Color::Reset)]
    #[case(CrosstermColor::Black, Color::Black)]
    #[case(CrosstermColor::DarkGrey, Color::DarkGray)]
    #[case(CrosstermColor::Red, Color::LightRed)]
    #[case(CrosstermColor::DarkRed, Color::Red)]
    #[case(CrosstermColor::Green, Color::LightGreen)]
    #[case(CrosstermColor::DarkGreen, Color::Green)]
    #[case(CrosstermColor::Yellow, Color::LightYellow)]
    #[case(CrosstermColor::DarkYellow, Color::Yellow)]
    #[case(CrosstermColor::Blue, Color::LightBlue)]
    #[case(CrosstermColor::DarkBlue, Color::Blue)]
    #[case(CrosstermColor::Magenta, Color::LightMagenta)]
    #[case(CrosstermColor::DarkMagenta, Color::Magenta)]
    #[case(CrosstermColor::Cyan, Color::LightCyan)]
    #[case(CrosstermColor::DarkCyan, Color::Cyan)]
    #[case(CrosstermColor::White, Color::White)]
    #[case(CrosstermColor::Grey, Color::Gray)]
    #[case(CrosstermColor::Rgb { r: 0, g: 0, b: 0 }, Color::Rgb(0, 0, 0) )]
    #[case(CrosstermColor::Rgb { r: 10, g: 20, b: 30 }, Color::Rgb(10, 20, 30) )]
    #[case(CrosstermColor::AnsiValue(32), Color::Indexed(32))]
    #[case(CrosstermColor::AnsiValue(37), Color::Indexed(37))]
    fn from_crossterm_color(#[case] crossterm_color: CrosstermColor, #[case] color: Color) {
        assert_eq!(Color::from_crossterm(crossterm_color), color);
    }

    #[rstest]
    #[case(Color::Reset, CrosstermColor::Reset)]
    #[case(Color::Black, CrosstermColor::Black)]
    #[case(Color::Red, CrosstermColor::DarkRed)]
    #[case(Color::Green, CrosstermColor::DarkGreen)]
    #[case(Color::Yellow, CrosstermColor::DarkYellow)]
    #[case(Color::Blue, CrosstermColor::DarkBlue)]
    #[case(Color::Magenta, CrosstermColor::DarkMagenta)]
    #[case(Color::Cyan, CrosstermColor::DarkCyan)]
    #[case(Color::Gray, CrosstermColor::Grey)]
    #[case(Color::DarkGray, CrosstermColor::DarkGrey)]
    #[case(Color::LightRed, CrosstermColor::Red)]
    #[case(Color::LightGreen, CrosstermColor::Green)]
    #[case(Color::LightBlue, CrosstermColor::Blue)]
    #[case(Color::LightYellow, CrosstermColor::Yellow)]
    #[case(Color::LightMagenta, CrosstermColor::Magenta)]
    #[case(Color::LightCyan, CrosstermColor::Cyan)]
    #[case(Color::White, CrosstermColor::White)]
    #[case(Color::Indexed(32), CrosstermColor::AnsiValue(32))]
    #[case(Color::Rgb(10, 20, 30), CrosstermColor::Rgb { r: 10, g: 20, b: 30 })]
    fn into_crossterm_color(#[case] color: Color, #[case] crossterm_color: CrosstermColor) {
        assert_eq!(color.into_crossterm(), crossterm_color);
    }
}
