//! A Crossterm command for scrolling part of the screen.

use std::fmt;
#[cfg(windows)]
use std::io;
use std::ops::Range;

use crate::crossterm::{Command, csi};

/// A command that scrolls the rows in `region` up or down by `amount`, leaving the rest of the
/// screen in place.
///
/// This will hopefully be replaced by a command in crossterm proper. There are two outstanding
/// crossterm PRs that will address this:
///   - [918](https://github.com/crossterm-rs/crossterm/pull/918)
///   - [923](https://github.com/crossterm-rs/crossterm/pull/923)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScrollInRegion {
    /// The rows to scroll, as zero-based row indices.
    region: Range<u16>,

    /// The number of lines to scroll by.
    amount: u16,

    /// Which way the rows move.
    direction: ScrollDirection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Which way [`ScrollInRegion`] moves the rows in its region.
enum ScrollDirection {
    /// Rows move up, and blank rows appear at the bottom of the region.
    Up,

    /// Rows move down, and blank rows appear at the top of the region.
    Down,
}

impl ScrollInRegion {
    /// Creates a command that moves the rows in `region` up by `amount`, leaving blank rows at the
    /// bottom of the region.
    pub const fn up(region: Range<u16>, amount: u16) -> Self {
        Self {
            region,
            amount,
            direction: ScrollDirection::Up,
        }
    }

    /// Creates a command that moves the rows in `region` down by `amount`, leaving blank rows at
    /// the top of the region.
    pub const fn down(region: Range<u16>, amount: u16) -> Self {
        Self {
            region,
            amount,
            direction: ScrollDirection::Down,
        }
    }
}

impl Command for ScrollInRegion {
    fn write_ansi(&self, f: &mut impl fmt::Write) -> fmt::Result {
        if self.amount == 0 {
            return Ok(());
        }
        // The terminal's scrolling region is one-based and includes its last row.
        let first_row = self.region.start.saturating_add(1);
        let last_row = self.region.end.saturating_sub(1).saturating_add(1);
        let scroll = match self.direction {
            ScrollDirection::Up => 'S',
            ScrollDirection::Down => 'T',
        };
        // Limit scrolling to the region, scroll it, then restore the whole screen as the region.
        write!(f, csi!("{};{}r"), first_row, last_row)?;
        write!(f, csi!("{}{}"), self.amount, scroll)?;
        write!(f, csi!("r"))
    }

    #[cfg(windows)]
    fn execute_winapi(&self) -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "ScrollInRegion command not supported for winapi",
        ))
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::up(ScrollInRegion::up(2..5, 2), "\x1b[3;5r\x1b[2S\x1b[r")]
    #[case::down(ScrollInRegion::down(2..5, 2), "\x1b[3;5r\x1b[2T\x1b[r")]
    fn write_ansi_scrolls_only_the_region(#[case] command: ScrollInRegion, #[case] expected: &str) {
        let mut ansi = String::new();
        command.write_ansi(&mut ansi).unwrap();
        assert_eq!(ansi, expected);
    }

    #[test]
    fn write_ansi_writes_nothing_for_zero_amount() {
        let command = ScrollInRegion::up(2..5, 0);
        let mut ansi = String::new();
        command.write_ansi(&mut ansi).unwrap();
        assert_eq!(ansi, "");
    }
}
