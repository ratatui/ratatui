//! The traits that convert between Ratatui and Crossterm types.

/// Converts a Ratatui type into its Crossterm equivalent.
///
/// Neither type belongs to this crate, so the orphan rule rules out `From`/`Into` impls between
/// them; this trait stands in for `Into`. It is implemented for colors, styles and clear types.
///
/// # Example
///
/// ```
/// use ratatui_core::style::Color;
/// use ratatui_crossterm::IntoCrossterm;
/// use ratatui_crossterm::crossterm::style::Color as CrosstermColor;
///
/// assert_eq!(Color::Red.into_crossterm(), CrosstermColor::DarkRed);
/// ```
pub trait IntoCrossterm<C> {
    /// Converts this Ratatui value into the Crossterm type `C`.
    fn into_crossterm(self) -> C;
}

/// Converts a Crossterm type into its Ratatui equivalent.
///
/// Neither type belongs to this crate, so the orphan rule rules out `From`/`Into` impls between
/// them; this trait stands in for `From`. It is implemented for colors, attributes, styles and
/// window sizes.
///
/// # Example
///
/// ```
/// use ratatui_core::style::Color;
/// use ratatui_crossterm::FromCrossterm;
/// use ratatui_crossterm::crossterm::style::Color as CrosstermColor;
///
/// assert_eq!(Color::from_crossterm(CrosstermColor::DarkRed), Color::Red);
/// ```
pub trait FromCrossterm<C> {
    /// Converts the Crossterm value `value` into this Ratatui type.
    fn from_crossterm(value: C) -> Self;
}
