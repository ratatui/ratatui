//! Conversion from a Ratatui [`ClearType`] to Crossterm's.
//!
//! The two crates name the clears that run from the cursor differently: Ratatui's `AfterCursor`
//! is Crossterm's `FromCursorDown`, and `BeforeCursor` is `FromCursorUp`.

use ratatui_core::backend::ClearType;

use crate::IntoCrossterm;
use crate::crossterm::terminal;

impl IntoCrossterm<terminal::ClearType> for ClearType {
    fn into_crossterm(self) -> terminal::ClearType {
        match self {
            Self::All => terminal::ClearType::All,
            Self::AfterCursor => terminal::ClearType::FromCursorDown,
            Self::BeforeCursor => terminal::ClearType::FromCursorUp,
            Self::CurrentLine => terminal::ClearType::CurrentLine,
            Self::UntilNewLine => terminal::ClearType::UntilNewLine,
        }
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case(ClearType::All, terminal::ClearType::All)]
    #[case(ClearType::AfterCursor, terminal::ClearType::FromCursorDown)]
    #[case(ClearType::BeforeCursor, terminal::ClearType::FromCursorUp)]
    #[case(ClearType::CurrentLine, terminal::ClearType::CurrentLine)]
    #[case(ClearType::UntilNewLine, terminal::ClearType::UntilNewLine)]
    fn into_crossterm_clear_type(
        #[case] clear_type: ClearType,
        #[case] expected: terminal::ClearType,
    ) {
        assert_eq!(clear_type.into_crossterm(), expected);
    }
}
