#![warn(missing_docs)]
//! A module for the [`Buffer`] and [`Cell`] types.

mod buffer;
mod cell;
mod cell_width;
mod diff;

pub use buffer::Buffer;
pub(crate) use buffer::is_printable_ascii;
pub use cell::{Cell, CellDiffOption};
pub use cell_width::CellWidth;
pub use diff::BufferDiff;
