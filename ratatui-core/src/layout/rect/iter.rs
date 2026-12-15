use crate::layout::{Position, Rect};

/// An iterator over rows within a `Rect`.
pub struct Rows {
    /// The `Rect` associated with the rows.
    rect: Rect,
    /// The y coordinate of the row within the `Rect` when iterating forwards.
    current_row_fwd: u16,
    /// The y coordinate of the row within the `Rect` when iterating backwards.
    current_row_back: u16,
}

impl Rows {
    /// Creates a new `Rows` iterator.
    pub const fn new(rect: Rect) -> Self {
        // Trim any part of the rect past `u16::MAX`, so `rect.height` is the number of rows
        // the iterator yields.
        let rect = rect.intersection(Rect::MAX);
        Self {
            rect,
            current_row_fwd: rect.y,
            current_row_back: rect.bottom(),
        }
    }
}

impl Iterator for Rows {
    type Item = Rect;

    /// Retrieves the next row within the `Rect`.
    ///
    /// Returns `None` when there are no more rows to iterate through.
    fn next(&mut self) -> Option<Self::Item> {
        if self.current_row_fwd >= self.current_row_back {
            return None;
        }
        let row = Rect::new(self.rect.x, self.current_row_fwd, self.rect.width, 1);
        self.current_row_fwd += 1;
        Some(row)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let start_count = self.current_row_fwd.saturating_sub(self.rect.top());
        let end_count = self.rect.bottom().saturating_sub(self.current_row_back);
        let count = self
            .rect
            .height
            .saturating_sub(start_count)
            .saturating_sub(end_count) as usize;
        (count, Some(count))
    }
}

impl DoubleEndedIterator for Rows {
    /// Retrieves the previous row within the `Rect`.
    ///
    /// Returns `None` when there are no more rows to iterate through.
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.current_row_back <= self.current_row_fwd {
            return None;
        }
        self.current_row_back -= 1;
        let row = Rect::new(self.rect.x, self.current_row_back, self.rect.width, 1);
        Some(row)
    }
}

/// An iterator over columns within a `Rect`.
pub struct Columns {
    /// The `Rect` associated with the columns.
    rect: Rect,
    /// The x coordinate of the column within the `Rect` when iterating forwards.
    current_column_fwd: u16,
    /// The x coordinate of the column within the `Rect` when iterating backwards.
    current_column_back: u16,
}

impl Columns {
    /// Creates a new `Columns` iterator.
    pub const fn new(rect: Rect) -> Self {
        // Trim any part of the rect past `u16::MAX`, so `rect.width` is the number of columns
        // the iterator yields.
        let rect = rect.intersection(Rect::MAX);
        Self {
            rect,
            current_column_fwd: rect.x,
            current_column_back: rect.right(),
        }
    }
}

impl Iterator for Columns {
    type Item = Rect;

    /// Retrieves the next column within the `Rect`.
    ///
    /// Returns `None` when there are no more columns to iterate through.
    fn next(&mut self) -> Option<Self::Item> {
        if self.current_column_fwd >= self.current_column_back {
            return None;
        }
        let column = Rect::new(self.current_column_fwd, self.rect.y, 1, self.rect.height);
        self.current_column_fwd += 1;
        Some(column)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let start_count = self.current_column_fwd.saturating_sub(self.rect.left());
        let end_count = self.rect.right().saturating_sub(self.current_column_back);
        let count = self
            .rect
            .width
            .saturating_sub(start_count)
            .saturating_sub(end_count) as usize;
        (count, Some(count))
    }
}

impl DoubleEndedIterator for Columns {
    /// Retrieves the previous column within the `Rect`.
    ///
    /// Returns `None` when there are no more columns to iterate through.
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.current_column_back <= self.current_column_fwd {
            return None;
        }
        self.current_column_back -= 1;
        let column = Rect::new(self.current_column_back, self.rect.y, 1, self.rect.height);
        Some(column)
    }
}

/// An iterator over positions within a `Rect`.
///
/// The iterator will yield all positions within the `Rect` in a row-major order.
pub struct Positions {
    /// The `Rect` associated with the positions.
    rect: Rect,
    /// The current position within the `Rect`.
    current_position: Position,
}

impl Positions {
    /// Creates a new `Positions` iterator.
    pub const fn new(rect: Rect) -> Self {
        // Trim any part of the rect past `u16::MAX`, so `rect.width` is the number of columns
        // `next` visits in each row.
        let rect = rect.intersection(Rect::MAX);
        Self {
            rect,
            current_position: Position::new(rect.x, rect.y),
        }
    }
}

impl Iterator for Positions {
    type Item = Position;

    /// Retrieves the next position within the `Rect`.
    ///
    /// Returns `None` when there are no more positions to iterate through.
    fn next(&mut self) -> Option<Self::Item> {
        if !self.rect.contains(self.current_position) {
            return None;
        }
        let position = self.current_position;
        self.current_position.x += 1;
        if self.current_position.x >= self.rect.right() {
            self.current_position.x = self.rect.x;
            self.current_position.y += 1;
        }
        Some(position)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let row_count = self.rect.bottom().saturating_sub(self.current_position.y);
        if row_count == 0 {
            return (0, Some(0));
        }
        // Count in usize: the product of two u16 values always fits, so nothing saturates.
        let full_rows = usize::from(row_count - 1);
        let width = usize::from(self.rect.width);
        let current_row = usize::from(self.rect.right() - self.current_position.x);
        let count = full_rows * width + current_row;
        (count, Some(count))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows() {
        let rect = Rect::new(0, 0, 2, 3);
        let mut rows = Rows::new(rect);
        assert_eq!(rows.size_hint(), (3, Some(3)));
        assert_eq!(rows.next(), Some(Rect::new(0, 0, 2, 1)));
        assert_eq!(rows.size_hint(), (2, Some(2)));
        assert_eq!(rows.next(), Some(Rect::new(0, 1, 2, 1)));
        assert_eq!(rows.size_hint(), (1, Some(1)));
        assert_eq!(rows.next(), Some(Rect::new(0, 2, 2, 1)));
        assert_eq!(rows.size_hint(), (0, Some(0)));
        assert_eq!(rows.next(), None);
        assert_eq!(rows.size_hint(), (0, Some(0)));
        assert_eq!(rows.next_back(), None);
        assert_eq!(rows.size_hint(), (0, Some(0)));
    }

    #[test]
    fn rows_back() {
        let rect = Rect::new(0, 0, 2, 3);
        let mut rows = Rows::new(rect);
        assert_eq!(rows.size_hint(), (3, Some(3)));
        assert_eq!(rows.next_back(), Some(Rect::new(0, 2, 2, 1)));
        assert_eq!(rows.size_hint(), (2, Some(2)));
        assert_eq!(rows.next_back(), Some(Rect::new(0, 1, 2, 1)));
        assert_eq!(rows.size_hint(), (1, Some(1)));
        assert_eq!(rows.next_back(), Some(Rect::new(0, 0, 2, 1)));
        assert_eq!(rows.size_hint(), (0, Some(0)));
        assert_eq!(rows.next_back(), None);
        assert_eq!(rows.size_hint(), (0, Some(0)));
        assert_eq!(rows.next(), None);
        assert_eq!(rows.size_hint(), (0, Some(0)));
    }

    #[test]
    fn rows_meet_in_the_middle() {
        let rect = Rect::new(0, 0, 2, 4);
        let mut rows = Rows::new(rect);
        assert_eq!(rows.size_hint(), (4, Some(4)));
        assert_eq!(rows.next(), Some(Rect::new(0, 0, 2, 1)));
        assert_eq!(rows.size_hint(), (3, Some(3)));
        assert_eq!(rows.next_back(), Some(Rect::new(0, 3, 2, 1)));
        assert_eq!(rows.size_hint(), (2, Some(2)));
        assert_eq!(rows.next(), Some(Rect::new(0, 1, 2, 1)));
        assert_eq!(rows.size_hint(), (1, Some(1)));
        assert_eq!(rows.next_back(), Some(Rect::new(0, 2, 2, 1)));
        assert_eq!(rows.size_hint(), (0, Some(0)));
        assert_eq!(rows.next(), None);
        assert_eq!(rows.size_hint(), (0, Some(0)));
        assert_eq!(rows.next_back(), None);
        assert_eq!(rows.size_hint(), (0, Some(0)));
    }

    #[test]
    fn columns() {
        let rect = Rect::new(0, 0, 3, 2);
        let mut columns = Columns::new(rect);
        assert_eq!(columns.size_hint(), (3, Some(3)));
        assert_eq!(columns.next(), Some(Rect::new(0, 0, 1, 2)));
        assert_eq!(columns.size_hint(), (2, Some(2)));
        assert_eq!(columns.next(), Some(Rect::new(1, 0, 1, 2)));
        assert_eq!(columns.size_hint(), (1, Some(1)));
        assert_eq!(columns.next(), Some(Rect::new(2, 0, 1, 2)));
        assert_eq!(columns.size_hint(), (0, Some(0)));
        assert_eq!(columns.next(), None);
        assert_eq!(columns.size_hint(), (0, Some(0)));
        assert_eq!(columns.next_back(), None);
        assert_eq!(columns.size_hint(), (0, Some(0)));
    }

    #[test]
    fn columns_back() {
        let rect = Rect::new(0, 0, 3, 2);
        let mut columns = Columns::new(rect);
        assert_eq!(columns.size_hint(), (3, Some(3)));
        assert_eq!(columns.next_back(), Some(Rect::new(2, 0, 1, 2)));
        assert_eq!(columns.size_hint(), (2, Some(2)));
        assert_eq!(columns.next_back(), Some(Rect::new(1, 0, 1, 2)));
        assert_eq!(columns.size_hint(), (1, Some(1)));
        assert_eq!(columns.next_back(), Some(Rect::new(0, 0, 1, 2)));
        assert_eq!(columns.size_hint(), (0, Some(0)));
        assert_eq!(columns.next_back(), None);
        assert_eq!(columns.size_hint(), (0, Some(0)));
        assert_eq!(columns.next(), None);
        assert_eq!(columns.size_hint(), (0, Some(0)));
    }

    #[test]
    fn columns_meet_in_the_middle() {
        let rect = Rect::new(0, 0, 4, 2);
        let mut columns = Columns::new(rect);
        assert_eq!(columns.size_hint(), (4, Some(4)));
        assert_eq!(columns.next(), Some(Rect::new(0, 0, 1, 2)));
        assert_eq!(columns.size_hint(), (3, Some(3)));
        assert_eq!(columns.next_back(), Some(Rect::new(3, 0, 1, 2)));
        assert_eq!(columns.size_hint(), (2, Some(2)));
        assert_eq!(columns.next(), Some(Rect::new(1, 0, 1, 2)));
        assert_eq!(columns.size_hint(), (1, Some(1)));
        assert_eq!(columns.next_back(), Some(Rect::new(2, 0, 1, 2)));
        assert_eq!(columns.size_hint(), (0, Some(0)));
        assert_eq!(columns.next(), None);
        assert_eq!(columns.size_hint(), (0, Some(0)));
        assert_eq!(columns.next_back(), None);
        assert_eq!(columns.size_hint(), (0, Some(0)));
    }

    /// `right()` is the first column after the rect and is a `u16`, so the widest rect,
    /// `Rect::new(0, 0, u16::MAX, 1)`, covers columns `0..u16::MAX`. Column `u16::MAX` itself
    /// can never be inside a rect. This test skips forward to the last column, `u16::MAX - 1`, and
    /// then expects `None`.
    #[test]
    fn columns_max() {
        let rect = Rect::new(0, 0, u16::MAX, 1);
        let mut columns = Columns::new(rect).skip(usize::from(u16::MAX - 1));
        assert_eq!(columns.next(), Some(Rect::new(u16::MAX - 1, 0, 1, 1)));
        assert_eq!(columns.next(), None);
    }

    /// `right()` is the first column after the rect and is a `u16`, so the widest rect,
    /// `Rect::new(0, 0, u16::MAX, 1)`, covers columns `0..u16::MAX`. Column `u16::MAX` itself
    /// can never be inside a rect. This test skips backward to column `0`, and then expects
    /// `None`.
    #[test]
    fn columns_min() {
        let rect = Rect::new(0, 0, u16::MAX, 1);
        let mut columns = Columns::new(rect).rev().skip(usize::from(u16::MAX - 1));
        assert_eq!(columns.next(), Some(Rect::new(0, 0, 1, 1)));
        assert_eq!(columns.next(), None);
        assert_eq!(columns.next(), None);
    }

    /// A struct literal can describe a rect that runs past `u16::MAX` on both axes. Only the rows
    /// before `u16::MAX` exist, each row is trimmed to the columns before `u16::MAX`, and the
    /// hint must agree from both ends.
    #[test]
    fn rows_past_u16_max() {
        let rect = Rect {
            x: u16::MAX - 1,
            y: u16::MAX - 2,
            width: 10,
            height: 10,
        };
        let mut rows = Rows::new(rect);
        assert_eq!(rows.size_hint(), (2, Some(2)));
        assert_eq!(
            rows.next(),
            Some(Rect::new(u16::MAX - 1, u16::MAX - 2, 1, 1))
        );
        assert_eq!(rows.size_hint(), (1, Some(1)));
        assert_eq!(
            rows.next_back(),
            Some(Rect::new(u16::MAX - 1, u16::MAX - 1, 1, 1))
        );
        assert_eq!(rows.size_hint(), (0, Some(0)));
        assert_eq!(rows.next(), None);
    }

    /// A struct literal can describe a rect that runs past `u16::MAX` on both axes. Only the
    /// columns before `u16::MAX` exist, each column is trimmed to the rows before `u16::MAX`, and
    /// the hint must agree from both ends.
    #[test]
    fn columns_past_u16_max() {
        let rect = Rect {
            x: u16::MAX - 2,
            y: u16::MAX - 1,
            width: 10,
            height: 10,
        };
        let mut columns = Columns::new(rect);
        assert_eq!(columns.size_hint(), (2, Some(2)));
        assert_eq!(
            columns.next(),
            Some(Rect::new(u16::MAX - 2, u16::MAX - 1, 1, 1))
        );
        assert_eq!(columns.size_hint(), (1, Some(1)));
        assert_eq!(
            columns.next_back(),
            Some(Rect::new(u16::MAX - 1, u16::MAX - 1, 1, 1))
        );
        assert_eq!(columns.size_hint(), (0, Some(0)));
        assert_eq!(columns.next(), None);
    }

    #[test]
    fn positions() {
        let rect = Rect::new(0, 0, 2, 2);
        let mut positions = Positions::new(rect);
        assert_eq!(positions.size_hint(), (4, Some(4)));
        assert_eq!(positions.next(), Some(Position::new(0, 0)));
        assert_eq!(positions.size_hint(), (3, Some(3)));
        assert_eq!(positions.next(), Some(Position::new(1, 0)));
        assert_eq!(positions.size_hint(), (2, Some(2)));
        assert_eq!(positions.next(), Some(Position::new(0, 1)));
        assert_eq!(positions.size_hint(), (1, Some(1)));
        assert_eq!(positions.next(), Some(Position::new(1, 1)));
        assert_eq!(positions.size_hint(), (0, Some(0)));
        assert_eq!(positions.next(), None);
        assert_eq!(positions.size_hint(), (0, Some(0)));
    }

    #[test]
    fn positions_size_hint_exceeds_u16() {
        let mut positions = Rect::new(1, 2, 300, 300).positions();
        assert_eq!(positions.size_hint(), (90_000, Some(90_000)));
        assert_eq!(positions.next(), Some(Position::new(1, 2)));
        assert_eq!(positions.size_hint(), (89_999, Some(89_999)));
        assert_eq!(positions.count(), 89_999);
    }

    /// The largest possible rect has `u16::MAX * u16::MAX` positions, which needs 32 bits.
    #[test]
    fn positions_size_hint_max_rect() {
        let positions = Rect::new(0, 0, u16::MAX, u16::MAX).positions();
        let count = usize::from(u16::MAX) * usize::from(u16::MAX);
        assert_eq!(positions.size_hint(), (count, Some(count)));
    }

    /// A rect whose right and bottom edges are exactly `u16::MAX` loses nothing to clamping.
    #[test]
    fn positions_rect_ending_at_u16_max() {
        let mut positions = Rect::new(u16::MAX - 2, u16::MAX - 2, 2, 2).positions();
        assert_eq!(positions.size_hint(), (4, Some(4)));
        assert_eq!(
            positions.next(),
            Some(Position::new(u16::MAX - 2, u16::MAX - 2))
        );
        assert_eq!(
            positions.next(),
            Some(Position::new(u16::MAX - 1, u16::MAX - 2))
        );
        assert_eq!(positions.size_hint(), (2, Some(2)));
        assert_eq!(
            positions.next(),
            Some(Position::new(u16::MAX - 2, u16::MAX - 1))
        );
        assert_eq!(
            positions.next(),
            Some(Position::new(u16::MAX - 1, u16::MAX - 1))
        );
        assert_eq!(positions.size_hint(), (0, Some(0)));
        assert_eq!(positions.next(), None);
    }

    /// A struct literal can describe a rect that runs past `u16::MAX` horizontally. The hint must
    /// count only the columns `next` visits, on every step including across row wraps.
    #[test]
    fn positions_size_hint_width_past_u16_max() {
        let rect = Rect {
            x: u16::MAX - 2,
            y: 0,
            width: 10,
            height: 3,
        };
        let mut positions = rect.positions();
        for remaining in (0..=6).rev() {
            assert_eq!(positions.size_hint(), (remaining, Some(remaining)));
            assert_eq!(positions.next().is_some(), remaining > 0);
        }
    }

    /// The same for a rect that runs past `u16::MAX` vertically.
    #[test]
    fn positions_size_hint_height_past_u16_max() {
        let rect = Rect {
            x: 0,
            y: u16::MAX - 2,
            width: 3,
            height: 10,
        };
        let mut positions = rect.positions();
        for remaining in (0..=6).rev() {
            assert_eq!(positions.size_hint(), (remaining, Some(remaining)));
            assert_eq!(positions.next().is_some(), remaining > 0);
        }
    }

    /// The same for a rect that runs past `u16::MAX` on both axes, leaving a 2x2 corner.
    #[test]
    fn positions_size_hint_both_axes_past_u16_max() {
        let rect = Rect {
            x: u16::MAX - 2,
            y: u16::MAX - 2,
            width: 10,
            height: 10,
        };
        let mut positions = rect.positions();
        for remaining in (0..=4).rev() {
            assert_eq!(positions.size_hint(), (remaining, Some(remaining)));
            assert_eq!(positions.next().is_some(), remaining > 0);
        }
    }

    #[test]
    fn positions_zero_width() {
        let rect = Rect::new(0, 0, 0, 1);
        let mut positions = Positions::new(rect);
        assert_eq!(positions.size_hint(), (0, Some(0)));
        assert_eq!(positions.next(), None);
        assert_eq!(positions.size_hint(), (0, Some(0)));
    }

    #[test]
    fn positions_zero_height() {
        let rect = Rect::new(0, 0, 1, 0);
        let mut positions = Positions::new(rect);
        assert_eq!(positions.size_hint(), (0, Some(0)));
        assert_eq!(positions.next(), None);
        assert_eq!(positions.size_hint(), (0, Some(0)));
    }

    #[test]
    fn positions_zero_by_zero() {
        let rect = Rect::new(0, 0, 0, 0);
        let mut positions = Positions::new(rect);
        assert_eq!(positions.size_hint(), (0, Some(0)));
        assert_eq!(positions.next(), None);
        assert_eq!(positions.size_hint(), (0, Some(0)));
    }
}
