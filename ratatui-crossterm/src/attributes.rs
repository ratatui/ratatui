//! The Crossterm attributes that turn each [`Modifier`] on and off.

use crossterm::style::{Attribute as CrosstermAttribute, Attributes as CrosstermAttributes};
use ratatui_core::style::Modifier;

use crate::{FromCrossterm, crossterm};

impl FromCrossterm<CrosstermAttribute> for Modifier {
    fn from_crossterm(value: CrosstermAttribute) -> Self {
        Self::from_crossterm(CrosstermAttributes::from(value))
    }
}

impl FromCrossterm<CrosstermAttributes> for Modifier {
    fn from_crossterm(value: CrosstermAttributes) -> Self {
        matching_modifiers(value, &ADD_ATTRIBUTES)
    }
}

/// The attributes from `table` whose modifiers overlap `modifier`, in table order.
pub fn matching_attributes(
    modifier: Modifier,
    table: &[(Modifier, CrosstermAttribute)],
) -> impl Iterator<Item = CrosstermAttribute> + '_ {
    table
        .iter()
        .filter(move |(key, _)| modifier.intersects(*key))
        .map(|(_, attribute)| *attribute)
}

/// The set of attributes from `table` whose modifiers overlap `modifier`.
pub fn attribute_set(
    modifier: Modifier,
    table: &[(Modifier, CrosstermAttribute)],
) -> CrosstermAttributes {
    matching_attributes(modifier, table)
        .fold(CrosstermAttributes::none(), CrosstermAttributes::with)
}

/// The modifiers from `table` whose attributes are set in `attributes`.
pub fn matching_modifiers(
    attributes: CrosstermAttributes,
    table: &[(Modifier, CrosstermAttribute)],
) -> Modifier {
    table
        .iter()
        .filter(|(_, attribute)| attributes.has(*attribute))
        .fold(Modifier::empty(), |modifier, (key, _)| modifier | *key)
}

/// The attribute that turns on each modifier, in the order they are written to the terminal.
pub const ADD_ATTRIBUTES: [(Modifier, CrosstermAttribute); 13] = [
    (Modifier::REVERSED, CrosstermAttribute::Reverse),
    (Modifier::BOLD, CrosstermAttribute::Bold),
    (Modifier::ITALIC, CrosstermAttribute::Italic),
    (Modifier::UNDERLINED, CrosstermAttribute::Underlined),
    (Modifier::UNDER_CURLED, CrosstermAttribute::Undercurled),
    (
        Modifier::DOUBLE_UNDERLINED,
        CrosstermAttribute::DoubleUnderlined,
    ),
    (Modifier::UNDER_DOTTED, CrosstermAttribute::Underdotted),
    (Modifier::UNDER_DASHED, CrosstermAttribute::Underdashed),
    (Modifier::DIM, CrosstermAttribute::Dim),
    (Modifier::CROSSED_OUT, CrosstermAttribute::CrossedOut),
    (Modifier::HIDDEN, CrosstermAttribute::Hidden),
    (Modifier::SLOW_BLINK, CrosstermAttribute::SlowBlink),
    (Modifier::RAPID_BLINK, CrosstermAttribute::RapidBlink),
];

/// The attribute that turns off each group of modifiers, in the order they are written to the
/// terminal.
///
/// Bold and dim are left out because a [`Style`] and a draw reset them differently.
///
/// [`Style`]: ratatui_core::style::Style
pub const REMOVE_ATTRIBUTES: [(Modifier, CrosstermAttribute); 6] = [
    (Modifier::REVERSED, CrosstermAttribute::NoReverse),
    (Modifier::ITALIC, CrosstermAttribute::NoItalic),
    (Modifier::ALL_UNDERLINES, CrosstermAttribute::NoUnderline),
    (Modifier::CROSSED_OUT, CrosstermAttribute::NotCrossedOut),
    (Modifier::HIDDEN, CrosstermAttribute::NoHidden),
    (
        Modifier::SLOW_BLINK.union(Modifier::RAPID_BLINK),
        CrosstermAttribute::NoBlink,
    ),
];

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case(CrosstermAttribute::Reset, Modifier::empty())]
    #[case(CrosstermAttribute::Bold, Modifier::BOLD)]
    #[case(CrosstermAttribute::NoBold, Modifier::empty())]
    #[case(CrosstermAttribute::Italic, Modifier::ITALIC)]
    #[case(CrosstermAttribute::NoItalic, Modifier::empty())]
    #[case(CrosstermAttribute::Underlined, Modifier::UNDERLINED)]
    #[case(CrosstermAttribute::NoUnderline, Modifier::empty())]
    #[case(CrosstermAttribute::OverLined, Modifier::empty())]
    #[case(CrosstermAttribute::NotOverLined, Modifier::empty())]
    #[case(CrosstermAttribute::DoubleUnderlined, Modifier::DOUBLE_UNDERLINED)]
    #[case(CrosstermAttribute::Undercurled, Modifier::UNDER_CURLED)]
    #[case(CrosstermAttribute::Underdotted, Modifier::UNDER_DOTTED)]
    #[case(CrosstermAttribute::Underdashed, Modifier::UNDER_DASHED)]
    #[case(CrosstermAttribute::Dim, Modifier::DIM)]
    #[case(CrosstermAttribute::NormalIntensity, Modifier::empty())]
    #[case(CrosstermAttribute::CrossedOut, Modifier::CROSSED_OUT)]
    #[case(CrosstermAttribute::NotCrossedOut, Modifier::empty())]
    #[case(CrosstermAttribute::NoUnderline, Modifier::empty())]
    #[case(CrosstermAttribute::SlowBlink, Modifier::SLOW_BLINK)]
    #[case(CrosstermAttribute::RapidBlink, Modifier::RAPID_BLINK)]
    #[case(CrosstermAttribute::Hidden, Modifier::HIDDEN)]
    #[case(CrosstermAttribute::NoHidden, Modifier::empty())]
    #[case(CrosstermAttribute::Reverse, Modifier::REVERSED)]
    #[case(CrosstermAttribute::NoReverse, Modifier::empty())]
    fn from_crossterm_attribute(
        #[case] crossterm_attribute: CrosstermAttribute,
        #[case] ratatui_modifier: Modifier,
    ) {
        assert_eq!(
            Modifier::from_crossterm(crossterm_attribute),
            ratatui_modifier
        );
    }

    #[rstest]
    #[case(&[CrosstermAttribute::Bold], Modifier::BOLD)]
    #[case(&[CrosstermAttribute::Bold, CrosstermAttribute::Italic], Modifier::BOLD | Modifier::ITALIC)]
    #[case(&[CrosstermAttribute::Bold, CrosstermAttribute::NotCrossedOut], Modifier::BOLD)]
    #[case(&[CrosstermAttribute::Dim, CrosstermAttribute::Underdotted], Modifier::DIM | Modifier::UNDER_DOTTED)]
    #[case(&[CrosstermAttribute::Dim, CrosstermAttribute::SlowBlink, CrosstermAttribute::Italic], Modifier::DIM | Modifier::SLOW_BLINK | Modifier::ITALIC)]
    #[case(&[CrosstermAttribute::Hidden, CrosstermAttribute::NoUnderline, CrosstermAttribute::NotCrossedOut], Modifier::HIDDEN)]
    #[case(&[CrosstermAttribute::Reverse], Modifier::REVERSED)]
    #[case(&[CrosstermAttribute::Reset], Modifier::empty())]
    #[case(&[CrosstermAttribute::RapidBlink, CrosstermAttribute::CrossedOut], Modifier::RAPID_BLINK | Modifier::CROSSED_OUT)]
    fn from_crossterm_attributes(
        #[case] crossterm_attributes: &[CrosstermAttribute],
        #[case] ratatui_modifier: Modifier,
    ) {
        assert_eq!(
            Modifier::from_crossterm(CrosstermAttributes::from(crossterm_attributes)),
            ratatui_modifier
        );
    }
}
