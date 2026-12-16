use std::sync::LazyLock;

use palette::{IntoColor, Okhsv, Srgb};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::widgets::Widget;

/// Whether the terminal is known to support RGB colors.
static TRUE_COLOR: LazyLock<bool> = LazyLock::new(|| {
    let terminal = detect_terminal::detect();
    terminal.color.support.is_true_color()
});

/// A widget that renders a color swatch of RGB colors.
///
/// The widget is rendered as a rectangle with the hue changing along the x-axis from 0.0 to 360.0
/// and the value changing along the y-axis (from 1.0 to 0.0). Each pixel is rendered as a block
/// character with the top half slightly lighter than the bottom half.
pub struct RgbSwatch;

impl Widget for RgbSwatch {
    #[expect(clippy::cast_precision_loss, clippy::similar_names)]
    fn render(self, area: Rect, buf: &mut Buffer) {
        for (yi, y) in (area.top()..area.bottom()).enumerate() {
            let value = f32::from(area.height) - yi as f32;
            let value_fg = value / f32::from(area.height);
            let value_bg = (value - 0.5) / f32::from(area.height);
            for (xi, x) in (area.left()..area.right()).enumerate() {
                let hue = xi as f32 * 360.0 / f32::from(area.width);
                let fg = color_from_oklab(hue, Okhsv::max_saturation(), value_fg);
                let bg = color_from_oklab(hue, Okhsv::max_saturation(), value_bg);
                buf[(x, y)].set_char('▀').set_fg(fg).set_bg(bg);
            }
        }
    }
}

/// Convert a hue and value into an RGB color via the Oklab color space.
///
/// See <https://bottosson.github.io/posts/oklab/> for more details.
pub fn color_from_oklab(hue: f32, saturation: f32, value: f32) -> Color {
    let color: Srgb = Okhsv::new(hue, saturation, value).into_color();
    let color = color.into_format();
    Color::Rgb(color.red, color.green, color.blue)
}

/// Replaces RGB colors with the nearest indexed colors, unless the terminal is known to support RGB
/// colors.
///
/// This runs on the finished frame, as the destroy effect blends the RGB colors in the buffer.
pub fn adapt_colors(buf: &mut Buffer) {
    if *TRUE_COLOR {
        return;
    }
    for cell in &mut buf.content {
        cell.fg = to_indexed(cell.fg);
        cell.bg = to_indexed(cell.bg);
    }
}

fn to_indexed(color: Color) -> Color {
    let Color::Rgb(red, green, blue) = color else {
        return color;
    };
    let nearest = anstyle_lossy::rgb_to_xterm((red, green, blue).into());
    Color::Indexed(nearest.index())
}
