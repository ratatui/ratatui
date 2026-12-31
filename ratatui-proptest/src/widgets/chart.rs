use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;
use ratatui_core::symbols::Marker;
use ratatui_core::text::Line;
use ratatui_core::widgets::Widget;
use ratatui_widgets::chart::{Axis, Chart, Dataset, GraphType, LegendPosition};

use crate::config;
use crate::rules::assert_draws_correctly;
use crate::strategies::{
    alignment, block, bounds, constraint, coordinate, line, marker, placement, point,
};

/// The parts of a [`Dataset`], which can only borrow its points.
#[derive(Debug, Clone)]
struct Series {
    name: Option<Line<'static>>,
    points: Vec<(f64, f64)>,
    marker: Marker,
    graph_type: GraphType,
    fill_to_y: f64,
}

impl Series {
    fn dataset(&self) -> Dataset<'_> {
        let dataset = Dataset::default()
            .data(&self.points)
            .marker(self.marker)
            .graph_type(self.graph_type)
            .fill_to_y(self.fill_to_y);
        match &self.name {
            Some(name) => dataset.name(name.clone()),
            None => dataset,
        }
    }
}

fn series() -> impl Strategy<Value = Series> {
    let name = option::of(line());
    let points = vec(point(), 0..=8);
    let graph_type = select(vec![
        GraphType::Scatter,
        GraphType::Line,
        GraphType::Bar,
        GraphType::Area,
    ]);
    (name, points, marker(), graph_type, coordinate()).prop_map(
        |(name, points, marker, graph_type, fill_to_y)| Series {
            name,
            points,
            marker,
            graph_type,
            fill_to_y,
        },
    )
}

fn axis() -> impl Strategy<Value = Axis<'static>> {
    let title = option::of(line());
    let labels = vec(line(), 0..=4);
    (title, bounds(), labels, alignment()).prop_map(|(title, bounds, labels, alignment)| {
        let axis = Axis::default()
            .bounds(bounds)
            .labels(labels)
            .labels_alignment(alignment);
        match title {
            Some(title) => axis.title(title),
            None => axis,
        }
    })
}

fn legend_position() -> impl Strategy<Value = LegendPosition> {
    select(vec![
        LegendPosition::Top,
        LegendPosition::TopRight,
        LegendPosition::TopLeft,
        LegendPosition::Left,
        LegendPosition::Right,
        LegendPosition::Bottom,
        LegendPosition::BottomRight,
        LegendPosition::BottomLeft,
    ])
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn draws_correctly(
        series in vec(series(), 0..=3),
        axes in (axis(), axis()),
        legend_position in option::of(legend_position()),
        hidden_legend_constraints in (constraint(), constraint()),
        block in block(),
        placement in placement(),
    ) {
        let datasets = series.iter().map(Series::dataset).collect();
        let (x_axis, y_axis) = axes;
        let chart = Chart::new(datasets)
            .x_axis(x_axis)
            .y_axis(y_axis)
            .legend_position(legend_position)
            .hidden_legend_constraints(hidden_legend_constraints)
            .block(block);
        assert_draws_correctly(placement, |area, buffer| (&chart).render(area, buffer));
    }
}
