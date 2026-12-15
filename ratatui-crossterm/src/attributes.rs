//! The Crossterm attributes that turn each [`Modifier`] on and off.

use crossterm::style::{Attribute as CrosstermAttribute, Attributes as CrosstermAttributes};
use ratatui_core::style::Modifier;

use crate::crossterm;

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
/// Bold and dim are left out because their reset differs between a [`Style`] and a
/// `ModifierDiff`.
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
