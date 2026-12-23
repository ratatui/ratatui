//! The rules that drawing any widget must follow.

use ratatui_core::buffer::{Buffer, Cell};
use ratatui_core::layout::Rect;

use crate::strategies::Placement;

/// Draws a widget and checks that it doesn't panic, stays inside its area and looks the same
/// wherever that area is.
pub fn assert_draws_correctly(placement: Placement, draw: impl Fn(Rect, &mut Buffer)) {
    assert_stays_in_area(placement, &draw);
    assert_looks_the_same_at_origin(placement, &draw);
}

/// Draws a widget and checks that it only changes cells inside its area.
pub fn assert_stays_in_area(placement: Placement, draw: impl Fn(Rect, &mut Buffer)) {
    let Placement { area, buffer_area } = placement;
    let mut buffer = background(buffer_area);

    draw(area, &mut buffer);

    let mut outside = buffer_area.positions().filter(|p| !area.contains(*p));
    if let Some(position) = outside.find(|&position| buffer[position] != BACKGROUND) {
        panic!("must stay inside {area:?}, but changed {position:?}\n{buffer:?}");
    }
}

/// Draws a widget in its area and at the top left of the screen, and checks that both look the
/// same.
fn assert_looks_the_same_at_origin(placement: Placement, draw: impl Fn(Rect, &mut Buffer)) {
    let area = placement.area;
    let mut buffer = background(area);
    draw(area, &mut buffer);

    let origin = Rect::new(0, 0, area.width, area.height);
    let mut expected = background(origin);
    draw(origin, &mut expected);

    assert!(
        buffer.content == expected.content,
        "must look the same wherever it is on the screen\n\
        at {area:?}: {buffer:?}\n\
        at {origin:?}: {expected:?}"
    );
}

/// Fills cells that the widget hasn't drawn, to show where it has.
const BACKGROUND: Cell = Cell::new("x");

fn background(area: Rect) -> Buffer {
    Buffer::filled(area, BACKGROUND)
}
