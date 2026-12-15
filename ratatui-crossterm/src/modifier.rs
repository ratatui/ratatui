use crossterm::style::{Attribute as CrosstermAttribute, Attributes as CrosstermAttributes};
use ratatui_core::style::Modifier;

use crate::attributes::{ADD_ATTRIBUTES, matching_modifiers};
use crate::{FromCrossterm, crossterm};

impl FromCrossterm<CrosstermAttribute> for Modifier {
    fn from_crossterm(value: CrosstermAttribute) -> Self {
        // `Attribute*s*` (note the *s*) contains multiple `Attribute` We convert `Attribute` to
        // `Attribute*s*` (containing only 1 value) to avoid implementing the conversion again
        Self::from_crossterm(CrosstermAttributes::from(value))
    }
}

impl FromCrossterm<CrosstermAttributes> for Modifier {
    fn from_crossterm(value: CrosstermAttributes) -> Self {
        matching_modifiers(value, &ADD_ATTRIBUTES)
    }
}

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
