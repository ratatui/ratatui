//! The Crossterm attributes that turn each [`Modifier`] on and off.

use ratatui_core::style::Modifier;

use crate::FromCrossterm;
use crate::crossterm::style::{Attribute as CrosstermAttribute, Attributes as CrosstermAttributes};

impl FromCrossterm<CrosstermAttribute> for Modifier {
    fn from_crossterm(value: CrosstermAttribute) -> Self {
        Self::from_crossterm(CrosstermAttributes::from(value))
    }
}

impl FromCrossterm<CrosstermAttributes> for Modifier {
    fn from_crossterm(value: CrosstermAttributes) -> Self {
        ADD_ATTRIBUTES.modifiers_in(value)
    }
}

/// The attributes that change the terminal's modifiers from `from` to `to`, in the order they
/// are written.
///
/// Crossterm has no attribute that turns off only bold or only dim: `NormalIntensity` turns off
/// both. So when either is removed, this turns back on whichever of the two `to` keeps.
#[inline]
pub fn changes(from: Modifier, to: Modifier) -> impl Iterator<Item = CrosstermAttribute> {
    let removed = from - to;
    let mut added = to - from;
    if removed.intersects(INTENSITY) {
        added |= to & INTENSITY;
    }
    REMOVE_ATTRIBUTES
        .matching(removed)
        .chain(ADD_ATTRIBUTES.matching(added))
}

/// The attributes that turn on the modifiers in `modifier`.
pub fn turn_on(modifier: Modifier) -> CrosstermAttributes {
    ADD_ATTRIBUTES.set_matching(modifier)
}

/// The attributes that turn off the modifiers in `modifier`.
///
/// Unlike [`changes`], this describes a style rather than a sequence of commands, so bold has
/// its own `NoBold` and only dim uses `NormalIntensity`.
pub fn turn_off(modifier: Modifier) -> CrosstermAttributes {
    let mut attributes = REMOVE_ATTRIBUTES.set_matching(modifier - INTENSITY);
    if modifier.contains(Modifier::BOLD) {
        attributes.set(CrosstermAttribute::NoBold);
    }
    if modifier.contains(Modifier::DIM) {
        attributes.set(CrosstermAttribute::NormalIntensity);
    }
    attributes
}

/// The modifiers that the attributes in `attributes` turn off, the reverse of [`turn_off`].
pub fn turned_off_by(attributes: CrosstermAttributes) -> Modifier {
    let mut modifier = REMOVE_ATTRIBUTES.modifiers_in(attributes);
    if attributes.has(CrosstermAttribute::NoBold) {
        modifier |= Modifier::BOLD;
    }
    modifier
}

/// The modifiers that Crossterm's `NormalIntensity` attribute turns off together.
pub const INTENSITY: Modifier = Modifier::BOLD.union(Modifier::DIM);

/// Pairs each modifier, or group of modifiers, with the Crossterm attribute for it, in the order
/// the attributes are written to the terminal.
struct AttributeTable(&'static [(Modifier, CrosstermAttribute)]);

impl AttributeTable {
    /// The attributes whose modifiers overlap `modifier`, in table order.
    fn matching(&self, modifier: Modifier) -> impl Iterator<Item = CrosstermAttribute> + use<> {
        self.0
            .iter()
            .filter(move |(key, _)| modifier.intersects(*key))
            .map(|(_, attribute)| *attribute)
    }

    /// The attributes whose modifiers overlap `modifier`, as a set.
    fn set_matching(&self, modifier: Modifier) -> CrosstermAttributes {
        self.matching(modifier)
            .fold(CrosstermAttributes::none(), CrosstermAttributes::with)
    }

    /// The modifiers whose attributes are set in `attributes`.
    fn modifiers_in(&self, attributes: CrosstermAttributes) -> Modifier {
        self.0
            .iter()
            .filter(|(_, attribute)| attributes.has(*attribute))
            .fold(Modifier::empty(), |modifier, (key, _)| modifier | *key)
    }
}

/// The attribute that turns on each modifier, in the order they are written to the terminal.
const ADD_ATTRIBUTES: AttributeTable = AttributeTable(&[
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
]);

/// The attribute that turns off each group of modifiers, in the order they are written to the
/// terminal.
///
/// `NormalIntensity` turns off both bold and dim, so [`changes`] turns back on whichever one is
/// kept, and [`turn_off`] skips this row, using `NoBold` for bold and `NormalIntensity` for dim.
const REMOVE_ATTRIBUTES: AttributeTable = AttributeTable(&[
    (Modifier::REVERSED, CrosstermAttribute::NoReverse),
    (INTENSITY, CrosstermAttribute::NormalIntensity),
    (Modifier::ITALIC, CrosstermAttribute::NoItalic),
    (Modifier::ALL_UNDERLINES, CrosstermAttribute::NoUnderline),
    (Modifier::CROSSED_OUT, CrosstermAttribute::NotCrossedOut),
    (Modifier::HIDDEN, CrosstermAttribute::NoHidden),
    (
        Modifier::SLOW_BLINK.union(Modifier::RAPID_BLINK),
        CrosstermAttribute::NoBlink,
    ),
]);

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
