//! Every cell gets a new color, as in gradients, images and games.
//!
//! ```text
//! ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀
//! ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀
//! ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀
//! ```
//!
//! This is the most that an update can change, with hardly any work in widgets. It shows the cost
//! of encoding cells and their RGB colors.
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;

pub fn render(step: usize, area: Rect, buf: &mut Buffer) {
    for position in area.positions() {
        let (x, y) = (usize::from(position.x), usize::from(position.y));
        let color = |offset: usize| ((x * 3 + y * 5 + step * 7 + offset) % 256) as u8;
        buf[position]
            .set_char('▀')
            .set_fg(Color::Rgb(color(0), color(85), color(170)))
            .set_bg(Color::Rgb(color(40), color(125), color(210)));
    }
}
