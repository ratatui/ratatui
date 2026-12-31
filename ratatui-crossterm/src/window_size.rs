//! Conversion from a Crossterm window size to Ratatui's [`WindowSize`].
//!
//! Crossterm reports the size in cells and pixels as four flat fields; Ratatui groups them into
//! two [`Size`]s.

use ratatui_core::backend::WindowSize;
use ratatui_core::layout::Size;

use crate::FromCrossterm;
use crate::crossterm::terminal;

impl FromCrossterm<terminal::WindowSize> for WindowSize {
    fn from_crossterm(value: terminal::WindowSize) -> Self {
        Self {
            columns_rows: Size::new(value.columns, value.rows),
            pixels: Size::new(value.width, value.height),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_crossterm_window_size() {
        let size = terminal::WindowSize {
            columns: 80,
            rows: 24,
            width: 640,
            height: 480,
        };
        let expected = WindowSize {
            columns_rows: Size::new(80, 24),
            pixels: Size::new(640, 480),
        };
        assert_eq!(WindowSize::from_crossterm(size), expected);
    }
}
