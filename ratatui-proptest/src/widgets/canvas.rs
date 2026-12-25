use proptest::collection::vec;
use proptest::prelude::*;
use ratatui_core::style::Color;
use ratatui_core::text::Line as TextLine;
use ratatui_core::widgets::Widget;
use ratatui_widgets::canvas::{Canvas, Circle, Context, Line, Painter, Points, Rectangle, Shape};

use crate::config;
use crate::rules::assert_draws_correctly;
use crate::strategies::{block, bounds, coordinate, index, line, marker, placement, point};

/// Something to draw on a canvas.
#[derive(Debug, Clone)]
enum Drawing {
    Circle(Circle),
    Label(f64, f64, TextLine<'static>),
    Line(Line),
    Points(Vec<(f64, f64)>),
    Rectangle(Rectangle),
    /// Painted directly on the grid, as a custom shape might do.
    GridPoint(GridPoint),
}

impl Drawing {
    fn draw(&self, context: &mut Context) {
        match self {
            Self::Circle(circle) => context.draw(circle),
            Self::Label(x, y, line) => context.print(*x, *y, line.clone()),
            Self::Line(line) => context.draw(line),
            Self::Points(coords) => context.draw(&Points::new(coords, Color::Red)),
            Self::Rectangle(rectangle) => context.draw(rectangle),
            Self::GridPoint(point) => context.draw(point),
        }
    }
}

#[derive(Debug, Clone)]
struct GridPoint {
    x: usize,
    y: usize,
}

impl Shape for GridPoint {
    fn draw(&self, painter: &mut Painter) {
        painter.paint(self.x, self.y, Color::Red);
    }
}

fn drawing() -> impl Strategy<Value = Drawing> {
    let color = Color::Red;
    prop_oneof![
        (point(), coordinate())
            .prop_map(move |((x, y), radius)| Circle::new(x, y, radius, color))
            .prop_map(Drawing::Circle),
        (point(), line()).prop_map(|((x, y), line)| Drawing::Label(x, y, line)),
        (point(), point())
            .prop_map(move |((x1, y1), (x2, y2))| Line::new(x1, y1, x2, y2, color))
            .prop_map(Drawing::Line),
        vec(point(), 0..=8).prop_map(Drawing::Points),
        (point(), point())
            .prop_map(move |((x, y), (width, height))| Rectangle::new(x, y, width, height, color))
            .prop_map(Drawing::Rectangle),
        (index(), index()).prop_map(|(x, y)| Drawing::GridPoint(GridPoint { x, y })),
    ]
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn draws_correctly(
        drawings in vec(drawing(), 0..=4),
        x_bounds in bounds(),
        y_bounds in bounds(),
        marker in marker(),
        block in block(),
        placement in placement(),
    ) {
        let canvas = Canvas::default()
            .x_bounds(x_bounds)
            .y_bounds(y_bounds)
            .marker(marker)
            .block(block)
            .paint(|context| drawings.iter().for_each(|drawing| drawing.draw(context)));
        assert_draws_correctly(placement, |area, buffer| (&canvas).render(area, buffer));
    }
}
