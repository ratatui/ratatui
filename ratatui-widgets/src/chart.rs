//! The [`Chart`] widget is used to plot one or more [`Dataset`] in a cartesian coordinate system.
use alloc::vec::Vec;
use core::cmp::max;
use core::ops::Not;

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Alignment, Constraint, Flex, Layout, Position, Rect};
use ratatui_core::style::{Color, Style, Styled};
use ratatui_core::symbols;
use ratatui_core::text::Line;
use ratatui_core::widgets::Widget;
use strum::{Display, EnumString};

use crate::block::{Block, BlockExt};
use crate::canvas::{Canvas, FilledLine, Line as CanvasLine, Points, Polyline};

/// An X or Y axis for the [`Chart`] widget
///
/// An axis can have a [title](Axis::title) which will be displayed at the end of the axis. For an
/// X axis this is the right, for a Y axis, this is the top.
///
/// You can also set the bounds and labels on this axis using respectively [`Axis::bounds`] and
/// [`Axis::labels`].
///
/// See [`Chart::x_axis`] and [`Chart::y_axis`] to set an axis on a chart.
///
/// # Example
///
/// ```rust
/// use ratatui::style::{Style, Stylize};
/// use ratatui::widgets::Axis;
///
/// let axis = Axis::default()
///     .title("X Axis")
///     .style(Style::default().gray())
///     .bounds([0.0, 50.0])
///     .labels(["0".bold(), "25".into(), "50".bold()]);
/// ```
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Axis<'a> {
    /// Title displayed next to axis end
    title: Option<Line<'a>>,
    /// Bounds for the axis (all data points outside these limits will not be represented)
    bounds: [f64; 2],
    /// A list of labels to put to the left or below the axis
    labels: Vec<Line<'a>>,
    /// The style used to draw the axis itself
    style: Style,
    /// The alignment of the labels of the Axis
    labels_alignment: Alignment,
}

impl<'a> Axis<'a> {
    /// Sets the axis title
    ///
    /// It will be displayed at the end of the axis. For an X axis this is the right, for a Y axis,
    /// this is the top.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn title<T>(mut self, title: T) -> Self
    where
        T: Into<Line<'a>>,
    {
        self.title = Some(title.into());
        self
    }

    /// Sets the bounds of this axis
    ///
    /// In other words, sets the min and max value on this axis.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn bounds(mut self, bounds: [f64; 2]) -> Self {
        self.bounds = bounds;
        self
    }

    /// Sets the axis labels
    ///
    /// - For the X axis, the labels are displayed left to right.
    /// - For the Y axis, the labels are displayed bottom to top.
    ///
    /// Currently, you need to give at least two labels for them to be rendered. The first and last
    /// labels are drawn at the two ends of the axis, and any labels in between are spaced evenly
    /// along it.
    ///
    /// `labels` is a vector of any type that can be converted into a [`Line`] (e.g. `&str`,
    /// `String`, `&Line`, `Span`, ...). This allows you to style the labels using the methods
    /// provided by [`Line`]. Any alignment set on the labels will be ignored as the alignment is
    /// determined by the axis.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui::style::Stylize;
    /// use ratatui::widgets::Axis;
    ///
    /// let axis = Axis::default()
    ///     .bounds([0.0, 50.0])
    ///     .labels(["0".bold(), "25".into(), "50".bold()]);
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn labels<Labels>(mut self, labels: Labels) -> Self
    where
        Labels: IntoIterator,
        Labels::Item: Into<Line<'a>>,
    {
        self.labels = labels.into_iter().map(Into::into).collect();
        self
    }

    /// Sets the axis style
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// # Example
    ///
    /// [`Axis`] also implements [`Stylize`](ratatui_core::style::Stylize) which mean you can style
    /// it like so
    ///
    /// ```rust
    /// use ratatui::style::Stylize;
    /// use ratatui::widgets::Axis;
    ///
    /// let axis = Axis::default().red();
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn style<S: Into<Style>>(mut self, style: S) -> Self {
        self.style = style.into();
        self
    }

    /// Sets the labels alignment of the axis
    ///
    /// The alignment behaves differently based on the axis:
    /// - Y axis: The labels are aligned within the area on the left of the axis
    /// - X axis: The first X-axis label is aligned relative to the Y-axis
    ///
    /// On the X axis, this parameter only affects the first label.
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn labels_alignment(mut self, alignment: Alignment) -> Self {
        self.labels_alignment = alignment;
        self
    }
}

/// Used to determine which style of graphing to use
#[derive(Debug, Default, Display, EnumString, Clone, Copy, Eq, PartialEq, Hash)]
#[non_exhaustive]
pub enum GraphType {
    /// Draw each point. This is the default.
    #[default]
    Scatter,

    /// Draw a line between each following point.
    ///
    /// The order of the lines will be the same as the order of the points in the dataset, which
    /// allows this widget to draw lines both left-to-right and right-to-left
    Line,

    /// Draw a bar chart. This will draw a bar for each point in the dataset.
    Bar,

    /// Draw a line chart with the area filled. Like [`Line`](GraphType::Line), this draws a line
    /// between each following point, but also fills the area between the line and the y-coordinate
    /// specified by [`Dataset::fill_to_y`].
    Area,
}

/// Allow users to specify the position of a legend in a [`Chart`]
///
/// See [`Chart::legend_position`]
#[derive(Debug, Default, Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub enum LegendPosition {
    /// Legend is centered on top
    Top,
    /// Legend is in the top-right corner. This is the **default**.
    #[default]
    TopRight,
    /// Legend is in the top-left corner
    TopLeft,
    /// Legend is centered on the left
    Left,
    /// Legend is centered on the right
    Right,
    /// Legend is centered on the bottom
    Bottom,
    /// Legend is in the bottom-right corner
    BottomRight,
    /// Legend is in the bottom-left corner
    BottomLeft,
}

impl LegendPosition {
    fn layout(
        self,
        area: Rect,
        legend_width: u16,
        legend_height: u16,
        x_title_width: u16,
        y_title_width: u16,
    ) -> Option<Rect> {
        let mut height_margin = i32::from(area.height - legend_height);
        if x_title_width != 0 {
            height_margin -= 1;
        }
        if y_title_width != 0 {
            height_margin -= 1;
        }
        if height_margin < 0 {
            return None;
        }

        let (x, y) = match self {
            Self::TopRight => {
                if legend_width + y_title_width > area.width {
                    (area.right() - legend_width, area.top() + 1)
                } else {
                    (area.right() - legend_width, area.top())
                }
            }
            Self::TopLeft => {
                if y_title_width != 0 {
                    (area.left(), area.top() + 1)
                } else {
                    (area.left(), area.top())
                }
            }
            Self::Top => {
                let x = (area.width - legend_width) / 2;
                if y_title_width > x {
                    (area.left() + x, area.top() + 1)
                } else {
                    (area.left() + x, area.top())
                }
            }
            Self::Left => {
                let mut y = (area.height - legend_height) / 2;
                if y_title_width != 0 {
                    y += 1;
                }
                if x_title_width != 0 {
                    y = y.saturating_sub(1);
                }
                (area.left(), area.top() + y)
            }
            Self::Right => {
                let mut y = (area.height - legend_height) / 2;
                if y_title_width != 0 {
                    y += 1;
                }
                if x_title_width != 0 {
                    y = y.saturating_sub(1);
                }
                (area.right() - legend_width, area.top() + y)
            }
            Self::BottomLeft => {
                if x_title_width + legend_width > area.width {
                    (area.left(), area.bottom() - legend_height - 1)
                } else {
                    (area.left(), area.bottom() - legend_height)
                }
            }
            Self::BottomRight => {
                if x_title_width != 0 {
                    (
                        area.right() - legend_width,
                        area.bottom() - legend_height - 1,
                    )
                } else {
                    (area.right() - legend_width, area.bottom() - legend_height)
                }
            }
            Self::Bottom => {
                let x = area.left() + (area.width - legend_width) / 2;
                if x + legend_width > area.right() - x_title_width {
                    (x, area.bottom() - legend_height - 1)
                } else {
                    (x, area.bottom() - legend_height)
                }
            }
        };

        Some(Rect::new(x, y, legend_width, legend_height))
    }
}

/// A group of data points
///
/// This is the main element composing a [`Chart`].
///
/// A dataset can be [named](Dataset::name). Only named datasets will be rendered in the legend.
///
/// After that, you can pass it data with [`Dataset::data`]. Data is an array of `f64` tuples
/// (`(f64, f64)`), the first element being X and the second Y. It's also worth noting that, unlike
/// the [`Rect`], here the Y axis is bottom to top, as in math.
///
/// You can also customize the rendering by using [`Dataset::marker`] and [`Dataset::graph_type`].
///
/// # Example
///
/// This example draws a red line between two points.
///
/// ```rust
/// use ratatui::style::Stylize;
/// use ratatui::symbols::Marker;
/// use ratatui::widgets::{Dataset, GraphType};
///
/// let dataset = Dataset::default()
///     .name("dataset 1")
///     .data(&[(1., 1.), (5., 5.)])
///     .marker(Marker::Braille)
///     .graph_type(GraphType::Line)
///     .red();
/// ```
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Dataset<'a> {
    /// Name of the dataset (used in the legend if shown)
    name: Option<Line<'a>>,
    /// A reference to the actual data
    data: &'a [(f64, f64)],
    /// Symbol used for each points of this dataset
    marker: symbols::Marker,
    /// Determines graph type used for drawing points
    graph_type: GraphType,
    /// Style used to plot this dataset
    style: Style,
    /// The y-coordinate to fill area to when using [`GraphType::Area`]
    fill_to_y: f64,
}

impl<'a> Dataset<'a> {
    /// Sets the name of the dataset
    ///
    /// The dataset's name is used when displaying the chart legend. Datasets don't require a name
    /// and can be created without specifying one. Once assigned, a name can't be removed, only
    /// changed
    ///
    /// The name can be styled (see [`Line`] for that), but the dataset's style will always have
    /// precedence.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn name<S>(mut self, name: S) -> Self
    where
        S: Into<Line<'a>>,
    {
        self.name = Some(name.into());
        self
    }

    /// Sets the data points of this dataset
    ///
    /// Points will then either be rendered as scattered points or with lines between them
    /// depending on [`Dataset::graph_type`].
    ///
    /// Data consist in an array of `f64` tuples (`(f64, f64)`), the first element being X and the
    /// second Y. It's also worth noting that, unlike the [`Rect`], here the Y axis is bottom to
    /// top, as in math.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn data(mut self, data: &'a [(f64, f64)]) -> Self {
        self.data = data;
        self
    }

    /// Sets the kind of character to use to display this dataset
    ///
    /// You can use dots (`•`), blocks (`█`), bars (`▄`), braille (`⠓`, `⣇`, `⣿`), half-blocks
    /// (`█`, `▄`, and `▀`) or if you need custom chars use
    /// [`Marker::Custom`](symbols::Marker::Custom). See [`symbols::Marker`] for more details.
    ///
    /// Note [`Marker::Braille`](symbols::Marker::Braille) requires a font that supports Unicode
    /// Braille Patterns.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn marker(mut self, marker: symbols::Marker) -> Self {
        self.marker = marker;
        self
    }

    /// Sets how the dataset should be drawn
    ///
    /// [`Chart`] can draw [scatter](GraphType::Scatter), [line](GraphType::Line) or
    /// [bar](GraphType::Bar) charts. A scatter chart draws only the points in the dataset, a line
    /// char draws a line between each point, and a bar chart draws a line from the x axis to the
    /// point.  See [`GraphType`] for more details
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn graph_type(mut self, graph_type: GraphType) -> Self {
        self.graph_type = graph_type;
        self
    }

    /// Sets the style of this dataset
    ///
    /// The given style will be used to draw the legend and the data points. Currently the legend
    /// will use the entire style whereas the data points will only use the foreground.
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Example
    ///
    /// [`Dataset`] also implements [`Stylize`](ratatui_core::style::Stylize) which mean you can
    /// style it like so
    ///
    /// ```rust
    /// use ratatui::style::Stylize;
    /// use ratatui::widgets::Dataset;
    ///
    /// let dataset = Dataset::default().red();
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn style<S: Into<Style>>(mut self, style: S) -> Self {
        self.style = style.into();
        self
    }

    /// Sets the y-coordinate to fill the area to when using [`GraphType::Area`]
    ///
    /// When the graph type is set to [`GraphType::Area`], the area between the data points and the
    /// specified y-coordinate will be filled with the dataset's style. The default is `0.0`.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn fill_to_y(mut self, fill_to_y: f64) -> Self {
        self.fill_to_y = fill_to_y;
        self
    }
}

/// A container that holds all the infos about where to display each elements of the chart (axis,
/// labels, legend, ...).
struct ChartLayout {
    /// Location of the title of the x axis
    title_x: Option<Position>,
    /// Location of the title of the y axis
    title_y: Option<Position>,
    /// Location of the first label of the x axis
    label_x: Option<u16>,
    /// Location of the first label of the y axis
    label_y: Option<u16>,
    /// Y coordinate of the horizontal axis
    axis_x: Option<u16>,
    /// X coordinate of the vertical axis
    axis_y: Option<u16>,
    /// Area of the legend
    legend_area: Option<Rect>,
    /// Area of the graph
    graph_area: Rect,
}

/// A widget to plot one or more [`Dataset`] in a cartesian coordinate system
///
/// To use this widget, start by creating one or more [`Dataset`]. With it, you can set the
/// [data points](Dataset::data), the [name](Dataset::name) or the
/// [chart type](Dataset::graph_type). See [`Dataset`] for a complete documentation of what is
/// possible.
///
/// Then, you'll usually want to configure the [`Axis`]. Axis [titles](Axis::title),
/// [bounds](Axis::bounds) and [labels](Axis::labels) can be configured on both axis. See [`Axis`]
/// for a complete documentation of what is possible.
///
/// Finally, you can pass all of that to the `Chart` via [`Chart::new`], [`Chart::x_axis`] and
/// [`Chart::y_axis`].
///
/// Additionally, `Chart` allows configuring the legend [position](Chart::legend_position) and
/// [hiding constraints](Chart::hidden_legend_constraints).
///
/// # Examples
///
/// ```
/// use ratatui::style::{Style, Stylize};
/// use ratatui::symbols;
/// use ratatui::widgets::{Axis, Block, Chart, Dataset, GraphType};
///
/// // Create the datasets to fill the chart with
/// let datasets = vec![
///     // Scatter chart
///     Dataset::default()
///         .name("data1")
///         .marker(symbols::Marker::Dot)
///         .graph_type(GraphType::Scatter)
///         .style(Style::default().cyan())
///         .data(&[(0.0, 5.0), (1.0, 6.0), (1.5, 6.434)]),
///     // Line chart
///     Dataset::default()
///         .name("data2")
///         .marker(symbols::Marker::Braille)
///         .graph_type(GraphType::Line)
///         .style(Style::default().magenta())
///         .data(&[(4.0, 5.0), (5.0, 8.0), (7.66, 13.5)]),
/// ];
///
/// // Create the X axis and define its properties
/// let x_axis = Axis::default()
///     .title("X Axis".red())
///     .style(Style::default().white())
///     .bounds([0.0, 10.0])
///     .labels(["0.0", "5.0", "10.0"]);
///
/// // Create the Y axis and define its properties
/// let y_axis = Axis::default()
///     .title("Y Axis".red())
///     .style(Style::default().white())
///     .bounds([0.0, 10.0])
///     .labels(["0.0", "5.0", "10.0"]);
///
/// // Create the chart and link all the parts together
/// let chart = Chart::new(datasets)
///     .block(Block::new().title("Chart"))
///     .x_axis(x_axis)
///     .y_axis(y_axis);
/// ```
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Chart<'a> {
    /// A block to display around the widget eventually
    block: Option<Block<'a>>,
    /// The horizontal axis
    x_axis: Axis<'a>,
    /// The vertical axis
    y_axis: Axis<'a>,
    /// A reference to the datasets
    datasets: Vec<Dataset<'a>>,
    /// The widget base style
    style: Style,
    /// Constraints used to determine whether the legend should be shown or not
    hidden_legend_constraints: (Constraint, Constraint),
    /// The position determine where the length is shown or hide regardless of
    /// `hidden_legend_constraints`
    legend_position: Option<LegendPosition>,
}

impl<'a> Chart<'a> {
    /// Creates a chart with the given [datasets](Dataset)
    ///
    /// A chart can render multiple datasets.
    ///
    /// # Example
    ///
    /// This creates a simple chart with one [`Dataset`]
    ///
    /// ```rust
    /// use ratatui::widgets::{Chart, Dataset};
    ///
    /// let data_points = vec![];
    /// let chart = Chart::new(vec![Dataset::default().data(&data_points)]);
    /// ```
    ///
    /// This creates a chart with multiple [`Dataset`]s
    ///
    /// ```rust
    /// use ratatui::widgets::{Chart, Dataset};
    ///
    /// let data_points = vec![];
    /// let data_points2 = vec![];
    /// let chart = Chart::new(vec![
    ///     Dataset::default().data(&data_points),
    ///     Dataset::default().data(&data_points2),
    /// ]);
    /// ```
    pub fn new(datasets: Vec<Dataset<'a>>) -> Self {
        Self {
            block: None,
            x_axis: Axis::default(),
            y_axis: Axis::default(),
            style: Style::default(),
            datasets,
            hidden_legend_constraints: (Constraint::Ratio(1, 4), Constraint::Ratio(1, 4)),
            legend_position: Some(LegendPosition::default()),
        }
    }

    /// Wraps the chart with the given [`Block`]
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self
    }

    /// Sets the style of the entire chart
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// Styles of [`Axis`] and [`Dataset`] will have priority over this style.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn style<S: Into<Style>>(mut self, style: S) -> Self {
        self.style = style.into();
        self
    }

    /// Sets the X [`Axis`]
    ///
    /// The default is an empty [`Axis`], which draws no axis line: the line is only drawn once
    /// the axis has labels.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Example
    ///
    /// ```rust
    /// use ratatui::widgets::{Axis, Chart};
    ///
    /// let chart = Chart::new(vec![]).x_axis(
    ///     Axis::default()
    ///         .title("X Axis")
    ///         .bounds([0.0, 20.0])
    ///         .labels(["0", "20"]),
    /// );
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn x_axis(mut self, axis: Axis<'a>) -> Self {
        self.x_axis = axis;
        self
    }

    /// Sets the Y [`Axis`]
    ///
    /// The default is an empty [`Axis`], which draws no axis line: the line is only drawn once
    /// the axis has labels.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Example
    ///
    /// ```rust
    /// use ratatui::widgets::{Axis, Chart};
    ///
    /// let chart = Chart::new(vec![]).y_axis(
    ///     Axis::default()
    ///         .title("Y Axis")
    ///         .bounds([0.0, 20.0])
    ///         .labels(["0", "20"]),
    /// );
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn y_axis(mut self, axis: Axis<'a>) -> Self {
        self.y_axis = axis;
        self
    }

    /// Sets the constraints used to determine whether the legend should be shown or not.
    ///
    /// The tuple's first constraint is used for the width and the second for the height. If the
    /// legend takes more space than what is allowed by any constraint, the legend is hidden.
    ///
    /// Both constraints are applied to the graph area: the chart inside its block, without the axis
    /// lines and labels.
    ///
    /// If this is not set, the default behavior is to hide the legend if it is greater than 25% of
    /// the graph area, either horizontally or vertically.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Examples
    ///
    /// Hide the legend when either its width is greater than 33% of the graph area width or if its
    /// height is greater than 25% of the graph area height.
    ///
    /// ```
    /// use ratatui::layout::Constraint;
    /// use ratatui::widgets::Chart;
    ///
    /// let constraints = (Constraint::Ratio(1, 3), Constraint::Ratio(1, 4));
    /// let chart = Chart::new(vec![]).hidden_legend_constraints(constraints);
    /// ```
    ///
    /// Show the legend whenever it fits in the graph area. It is still hidden if it does not fit,
    /// counting one row for each axis title that is displayed.
    ///
    /// ```
    /// use ratatui::layout::Constraint;
    /// use ratatui::widgets::Chart;
    ///
    /// let constraints = (Constraint::Fill(1), Constraint::Fill(1));
    /// let chart = Chart::new(vec![]).hidden_legend_constraints(constraints);
    /// ```
    ///
    /// Always hide the legend. Note this can be accomplished more explicitly by passing `None` to
    /// [`Chart::legend_position`].
    ///
    /// ```
    /// use ratatui::layout::Constraint;
    /// use ratatui::widgets::Chart;
    ///
    /// let constraints = (Constraint::Length(0), Constraint::Ratio(1, 4));
    /// let chart = Chart::new(vec![]).hidden_legend_constraints(constraints);
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn hidden_legend_constraints(
        mut self,
        constraints: (Constraint, Constraint),
    ) -> Self {
        self.hidden_legend_constraints = constraints;
        self
    }

    /// Sets the position of a legend or hide it
    ///
    /// The default is [`LegendPosition::TopRight`].
    ///
    /// If [`None`] is given, hide the legend even if [`hidden_legend_constraints`] determines it
    /// should be shown. In contrast, if `Some(...)` is given, [`hidden_legend_constraints`] might
    /// still decide whether to show the legend or not.
    ///
    /// See [`LegendPosition`] for all available positions.
    ///
    /// [`hidden_legend_constraints`]: Self::hidden_legend_constraints
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Examples
    ///
    /// Show the legend on the top left corner.
    ///
    /// ```
    /// use ratatui::widgets::{Chart, LegendPosition};
    ///
    /// let chart: Chart = Chart::new(vec![]).legend_position(Some(LegendPosition::TopLeft));
    /// ```
    ///
    /// Hide the legend altogether
    ///
    /// ```
    /// use ratatui::widgets::{Chart, LegendPosition};
    ///
    /// let chart = Chart::new(vec![]).legend_position(None);
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn legend_position(mut self, position: Option<LegendPosition>) -> Self {
        self.legend_position = position;
        self
    }

    /// Compute the internal layout of the chart given the area. If the area is too small some
    /// elements may be automatically hidden
    fn layout(&self, area: Rect) -> Option<ChartLayout> {
        if area.height == 0 || area.width == 0 {
            return None;
        }
        let mut x = area.left();
        let mut y = area.bottom() - 1;

        let mut label_x = None;
        if !self.x_axis.labels.is_empty() && y > area.top() {
            label_x = Some(y);
            y -= 1;
        }

        let label_y = self.y_axis.labels.is_empty().not().then_some(x);
        x += self.max_width_of_labels_left_of_y_axis(area, !self.y_axis.labels.is_empty());

        let mut axis_x = None;
        if !self.x_axis.labels.is_empty() && y > area.top() {
            axis_x = Some(y);
            y -= 1;
        }

        let mut axis_y = None;
        if !self.y_axis.labels.is_empty() && x + 1 < area.right() {
            axis_y = Some(x);
            x += 1;
        }

        let graph_width = area.right().saturating_sub(x);
        let graph_height = y.saturating_sub(area.top()).saturating_add(1);
        debug_assert_ne!(
            graph_width, 0,
            "Axis and labels should have been hidden due to the small area"
        );
        debug_assert_ne!(
            graph_height, 0,
            "Axis and labels should have been hidden due to the small area"
        );
        let graph_area = Rect::new(x, area.top(), graph_width, graph_height);

        let mut title_x = None;
        if let Some(ref title) = self.x_axis.title {
            let w = title.width() as u16;
            if w < graph_area.width && graph_area.height > 2 {
                title_x = Some(Position::new(x + graph_area.width - w, y));
            }
        }

        let mut title_y = None;
        if let Some(ref title) = self.y_axis.title {
            let w = title.width() as u16;
            if w.saturating_add(1) < graph_area.width && graph_area.height > 2 {
                title_y = Some(Position::new(x, area.top()));
            }
        }

        let mut legend_area = None;
        if let Some(legend_position) = self.legend_position {
            let legends = self
                .datasets
                .iter()
                .filter_map(|d| Some(d.name.as_ref()?.width() as u16));

            if let Some(inner_width) = legends.clone().max() {
                let legend_width = inner_width.saturating_add(2);
                let legend_count = u16::try_from(legends.count()).unwrap_or(u16::MAX);
                let legend_height = legend_count.saturating_add(2);

                let [max_legend_width] = Layout::horizontal([self.hidden_legend_constraints.0])
                    .flex(Flex::Start)
                    .areas(graph_area);

                let [max_legend_height] = Layout::vertical([self.hidden_legend_constraints.1])
                    .flex(Flex::Start)
                    .areas(graph_area);

                if inner_width > 0
                    && legend_width <= max_legend_width.width
                    && legend_height <= max_legend_height.height
                {
                    legend_area = legend_position.layout(
                        graph_area,
                        legend_width,
                        legend_height,
                        title_x
                            .and(self.x_axis.title.as_ref())
                            .map(|t| t.width() as u16)
                            .unwrap_or_default(),
                        title_y
                            .and(self.y_axis.title.as_ref())
                            .map(|t| t.width() as u16)
                            .unwrap_or_default(),
                    );
                }
            }
        }
        Some(ChartLayout {
            title_x,
            title_y,
            label_x,
            label_y,
            axis_x,
            axis_y,
            legend_area,
            graph_area,
        })
    }

    fn max_width_of_labels_left_of_y_axis(&self, area: Rect, has_y_axis: bool) -> u16 {
        let mut max_width = self
            .y_axis
            .labels
            .iter()
            .map(Line::width)
            .max()
            .unwrap_or_default() as u16;

        if let Some(first_x_label) = self.x_axis.labels.first() {
            let first_label_width = first_x_label.width() as u16;
            let width_left_of_y_axis = match self.x_axis.labels_alignment {
                Alignment::Left => {
                    // The last character of the label should be below the Y-Axis when it exists,
                    // not on its left
                    let y_axis_offset = u16::from(has_y_axis);
                    first_label_width.saturating_sub(y_axis_offset)
                }
                Alignment::Center => first_label_width / 2,
                Alignment::Right => 0,
            };
            max_width = max(max_width, width_left_of_y_axis);
        }
        // labels of y axis and first label of x axis can take at most 1/3rd of the total width
        max_width.min(area.width / 3)
    }

    fn render_x_labels(
        &self,
        buf: &mut Buffer,
        layout: &ChartLayout,
        chart_area: Rect,
        graph_area: Rect,
    ) {
        let Some(y) = layout.label_x else { return };
        let labels = &self.x_axis.labels;
        let labels_len = u16::try_from(labels.len()).unwrap_or(u16::MAX);
        if labels_len < 2 {
            return;
        }

        let width_between_ticks = graph_area.width / labels_len;

        let first_label_area = self.first_x_label_area(
            y,
            labels.first().unwrap().width() as u16,
            width_between_ticks,
            chart_area,
            graph_area,
        );

        let label_alignment = match self.x_axis.labels_alignment {
            Alignment::Left => Alignment::Right,
            Alignment::Center => Alignment::Center,
            Alignment::Right => Alignment::Left,
        };

        Self::render_label(
            buf,
            labels.first().unwrap(),
            first_label_area,
            label_alignment,
        );

        // The last label is aligned Right to sit at the edge of the graph area.
        let last_label_area = Rect::new(
            graph_area.right() - width_between_ticks,
            y,
            width_between_ticks,
            1,
        );

        // Leave a blank column against each endpoint label.
        let min_x = first_label_area.right().saturating_add(1);
        let max_x = last_label_area.x.saturating_sub(2);

        let middle_labels = &labels[1..labels.len() - 1];
        for (index, label) in (1..labels_len - 1).zip(middle_labels) {
            let tick = Self::x_label_tick(graph_area, index, labels_len);
            if tick < min_x || tick > max_x {
                continue;
            }
            // Two labels that each stay `(distance - 2) / 2` short of a shared tick distance
            // cannot meet, which keeps a blank column between neighbours too when space permits.
            // Growing symmetrically keeps the label centered on its tick, and one wider than the
            // room available is truncated rather than drawn over a neighbour.
            let previous = Self::x_label_tick(graph_area, index - 1, labels_len);
            let next = Self::x_label_tick(graph_area, index + 1, labels_len);
            let half_width = (tick - min_x)
                .min(max_x - tick)
                .min(tick.saturating_sub(previous).saturating_sub(2) / 2)
                .min(next.saturating_sub(tick).saturating_sub(2) / 2);
            let label_area = Rect::new(tick - half_width, y, half_width * 2 + 1, 1);

            Self::render_label(buf, label, label_area, Alignment::Center);
        }

        Self::render_label(
            buf,
            labels.last().unwrap(),
            last_label_area,
            Alignment::Right,
        );
    }

    /// The column of the tick marked by the x axis label at `index`.
    ///
    /// The axis is endpoint-inclusive, so `label_count` labels divide it into `label_count - 1`
    /// intervals. Tick positions round to the nearest column, with ties rounded up, to match the
    /// plotted data. Each is derived from `index` rather than accumulated so the rounding error
    /// does not compound along the axis.
    fn x_label_tick(graph_area: Rect, index: u16, label_count: u16) -> u16 {
        let interval_count = u32::from(label_count.saturating_sub(1)).max(1);
        let axis_width = u32::from(graph_area.width.saturating_sub(1));
        // All operands originate from `u16` values, so the numerator fits in `u32`.
        let offset = ((axis_width * u32::from(index) + interval_count / 2) / interval_count) as u16;
        graph_area.left().saturating_add(offset)
    }

    fn first_x_label_area(
        &self,
        y: u16,
        label_width: u16,
        max_width_after_y_axis: u16,
        chart_area: Rect,
        graph_area: Rect,
    ) -> Rect {
        let (min_x, max_x) = match self.x_axis.labels_alignment {
            Alignment::Left => (chart_area.left(), graph_area.left()),
            Alignment::Center => (
                chart_area.left(),
                graph_area.left() + max_width_after_y_axis.min(label_width),
            ),
            Alignment::Right => (
                graph_area.left().saturating_sub(1).max(chart_area.left()),
                graph_area.left() + max_width_after_y_axis,
            ),
        };

        Rect::new(min_x, y, max_x - min_x, 1)
    }

    fn render_label(buf: &mut Buffer, label: &Line, label_area: Rect, alignment: Alignment) {
        let label = match alignment {
            Alignment::Left => label.clone().left_aligned(),
            Alignment::Center => label.clone().centered(),
            Alignment::Right => label.clone().right_aligned(),
        };
        label.render(label_area, buf);
    }

    fn render_y_labels(
        &self,
        buf: &mut Buffer,
        layout: &ChartLayout,
        chart_area: Rect,
        graph_area: Rect,
    ) {
        let Some(x) = layout.label_y else { return };
        let labels = &self.y_axis.labels;
        let labels_len = u16::try_from(labels.len()).unwrap_or(u16::MAX);
        if labels_len < 2 {
            return;
        }

        let last_row = u32::from(graph_area.height.saturating_sub(1));
        let interval_count = u32::from(labels_len - 1);
        for (index, label) in (0..labels_len).zip(labels) {
            // `index * last_row` can exceed `u16::MAX` (1800 labels on a 40-row chart), so the
            // spacing is computed in `u32`. The result is at most `last_row`, so it fits a `u16`.
            let dy = u32::from(index) * last_row / interval_count;
            let dy = u16::try_from(dy).unwrap_or(u16::MAX);
            if dy < graph_area.bottom() {
                let label_area = Rect::new(
                    x,
                    graph_area.bottom().saturating_sub(1) - dy,
                    (graph_area.left() - chart_area.left()).saturating_sub(1),
                    1,
                );
                Self::render_label(buf, label, label_area, self.y_axis.labels_alignment);
            }
        }
    }
}

impl Widget for Chart<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Widget::render(&self, area, buf);
    }
}

impl Widget for &Chart<'_> {
    #[expect(clippy::too_many_lines)]
    fn render(self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        if area.is_empty() {
            return;
        }

        buf.set_style(area, self.style);

        self.block.as_ref().render(area, buf);
        let chart_area = self.block.inner_if_some(area);
        let Some(layout) = self.layout(chart_area) else {
            return;
        };
        let graph_area = layout.graph_area;

        // Sample the style of the entire widget. This sample will be used to reset the style of
        // the cells that are part of the components put on top of the grah area (i.e legend and
        // axis names).
        let original_style = buf[(area.left(), area.top())].style();

        self.render_x_labels(buf, &layout, chart_area, graph_area);
        self.render_y_labels(buf, &layout, chart_area, graph_area);

        if let Some(y) = layout.axis_x {
            for x in graph_area.left()..graph_area.right() {
                buf[(x, y)]
                    .set_symbol(symbols::line::HORIZONTAL)
                    .set_style(self.x_axis.style);
            }
        }

        if let Some(x) = layout.axis_y {
            for y in graph_area.top()..graph_area.bottom() {
                buf[(x, y)]
                    .set_symbol(symbols::line::VERTICAL)
                    .set_style(self.y_axis.style);
            }
        }

        if let Some(y) = layout.axis_x
            && let Some(x) = layout.axis_y
        {
            buf[(x, y)]
                .set_symbol(symbols::line::BOTTOM_LEFT)
                .set_style(self.x_axis.style);
        }

        Canvas::default()
            .background_color(self.style.bg.unwrap_or(Color::Reset))
            .x_bounds(self.x_axis.bounds)
            .y_bounds(self.y_axis.bounds)
            .paint(|ctx| {
                for dataset in &self.datasets {
                    ctx.marker(dataset.marker);

                    let color = dataset.style.fg.unwrap_or(Color::Reset);
                    if dataset.graph_type == GraphType::Line {
                        // Draws the points and the segments between them, mapping each point once.
                        ctx.draw(&Polyline {
                            coords: dataset.data,
                            color,
                        });
                    } else {
                        ctx.draw(&Points {
                            coords: dataset.data,
                            color,
                        });
                    }
                    match dataset.graph_type {
                        GraphType::Bar => {
                            for (x, y) in dataset.data {
                                ctx.draw(&CanvasLine {
                                    x1: *x,
                                    y1: 0.0,
                                    x2: *x,
                                    y2: *y,
                                    color,
                                });
                            }
                        }
                        GraphType::Area => {
                            for data in dataset.data.windows(2) {
                                ctx.draw(&FilledLine {
                                    x1: data[0].0,
                                    y1: data[0].1,
                                    x2: data[1].0,
                                    y2: data[1].1,
                                    fill_to_y: dataset.fill_to_y,
                                    color,
                                });
                            }
                        }

                        GraphType::Line | GraphType::Scatter => {}
                    }
                }
            })
            .render(graph_area, buf);

        if let Some(Position { x, y }) = layout.title_x {
            let title = self.x_axis.title.as_ref().unwrap();
            let width = graph_area
                .right()
                .saturating_sub(x)
                .min(title.width() as u16);
            buf.set_style(
                Rect {
                    x,
                    y,
                    width,
                    height: 1,
                },
                original_style,
            );
            buf.set_line(x, y, title, width);
        }

        if let Some(Position { x, y }) = layout.title_y {
            let title = self.y_axis.title.as_ref().unwrap();
            let width = graph_area
                .right()
                .saturating_sub(x)
                .min(title.width() as u16);
            buf.set_style(
                Rect {
                    x,
                    y,
                    width,
                    height: 1,
                },
                original_style,
            );
            buf.set_line(x, y, title, width);
        }

        if let Some(legend_area) = layout.legend_area {
            buf.set_style(legend_area, original_style);
            Block::bordered().render(legend_area, buf);

            for (i, (dataset_name, dataset_style)) in self
                .datasets
                .iter()
                .filter_map(|ds| Some((ds.name.as_ref()?, ds.style())))
                .enumerate()
            {
                let name = dataset_name.clone().patch_style(dataset_style);
                name.render(
                    Rect {
                        x: legend_area.x + 1,
                        y: legend_area.y + 1 + i as u16,
                        width: legend_area.width - 2,
                        height: 1,
                    },
                    buf,
                );
            }
        }
    }
}

impl Styled for Axis<'_> {
    type Item = Self;

    fn style(&self) -> Style {
        self.style
    }

    fn set_style<S: Into<Style>>(self, style: S) -> Self::Item {
        self.style(style)
    }
}

impl Styled for Dataset<'_> {
    type Item = Self;

    fn style(&self) -> Style {
        self.style
    }

    fn set_style<S: Into<Style>>(self, style: S) -> Self::Item {
        self.style(style)
    }
}

impl Styled for Chart<'_> {
    type Item = Self;

    fn style(&self) -> Style {
        self.style
    }

    fn set_style<S: Into<Style>>(self, style: S) -> Self::Item {
        self.style(style)
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::{String, ToString};
    use alloc::{format, vec};

    use ratatui_core::style::{Modifier, Stylize};
    use rstest::rstest;
    use strum::ParseError;

    use super::*;

    struct LegendTestCase {
        chart_area: Rect,
        hidden_legend_constraints: (Constraint, Constraint),
        legend_area: Option<Rect>,
    }

    #[test]
    fn it_should_hide_the_legend() {
        let data = [(0.0, 5.0), (1.0, 6.0), (3.0, 7.0)];
        let cases = [
            LegendTestCase {
                chart_area: Rect::new(0, 0, 100, 100),
                hidden_legend_constraints: (Constraint::Ratio(1, 4), Constraint::Ratio(1, 4)),
                legend_area: Some(Rect::new(88, 0, 12, 12)),
            },
            LegendTestCase {
                chart_area: Rect::new(0, 0, 100, 100),
                hidden_legend_constraints: (Constraint::Ratio(1, 10), Constraint::Ratio(1, 4)),
                legend_area: None,
            },
        ];
        for case in &cases {
            let datasets = (0..10)
                .map(|i| {
                    let name = format!("Dataset #{i}");
                    Dataset::default().name(name).data(&data)
                })
                .collect::<Vec<_>>();
            let chart = Chart::new(datasets)
                .x_axis(Axis::default().title("X axis"))
                .y_axis(Axis::default().title("Y axis"))
                .hidden_legend_constraints(case.hidden_legend_constraints);
            let layout = chart.layout(case.chart_area).unwrap();
            assert_eq!(layout.legend_area, case.legend_area);
        }
    }

    #[test]
    fn axis_can_be_stylized() {
        assert_eq!(
            Axis::default().black().on_white().bold().not_dim().style,
            Style::default()
                .fg(Color::Black)
                .bg(Color::White)
                .add_modifier(Modifier::BOLD)
                .remove_modifier(Modifier::DIM)
        );
    }

    #[test]
    fn dataset_can_be_stylized() {
        assert_eq!(
            Dataset::default().black().on_white().bold().not_dim().style,
            Style::default()
                .fg(Color::Black)
                .bg(Color::White)
                .add_modifier(Modifier::BOLD)
                .remove_modifier(Modifier::DIM)
        );
    }

    #[test]
    fn chart_can_be_stylized() {
        assert_eq!(
            Chart::new(vec![]).black().on_white().bold().not_dim().style,
            Style::default()
                .fg(Color::Black)
                .bg(Color::White)
                .add_modifier(Modifier::BOLD)
                .remove_modifier(Modifier::DIM)
        );
    }

    #[test]
    fn graph_type_to_string() {
        assert_eq!(GraphType::Scatter.to_string(), "Scatter");
        assert_eq!(GraphType::Line.to_string(), "Line");
        assert_eq!(GraphType::Bar.to_string(), "Bar");
    }

    #[test]
    fn graph_type_from_str() {
        assert_eq!("Scatter".parse::<GraphType>(), Ok(GraphType::Scatter));
        assert_eq!("Line".parse::<GraphType>(), Ok(GraphType::Line));
        assert_eq!("Bar".parse::<GraphType>(), Ok(GraphType::Bar));
        assert_eq!("".parse::<GraphType>(), Err(ParseError::VariantNotFound));
    }

    #[test]
    fn it_does_not_panic_if_title_is_wider_than_buffer() {
        let widget = Chart::default()
            .y_axis(Axis::default().title("xxxxxxxxxxxxxxxx"))
            .x_axis(Axis::default().title("xxxxxxxxxxxxxxxx"));
        let mut buffer = Buffer::empty(Rect::new(0, 0, 8, 4));
        widget.render(buffer.area, &mut buffer);
        assert_eq!(buffer, Buffer::with_lines(vec![" ".repeat(8); 4]));
    }

    #[test]
    fn it_does_not_panic_if_y_axis_has_one_label() {
        let widget = Chart::new(vec![]).y_axis(Axis::default().bounds([0.0, 1.0]).labels(["only"]));
        let mut buffer = Buffer::empty(Rect::new(0, 0, 20, 5));

        widget.render(buffer.area, &mut buffer);
    }

    #[test]
    fn datasets_without_name_dont_contribute_to_legend_height() {
        let data_named_1 = Dataset::default().name("data1"); // must occupy a row in legend
        let data_named_2 = Dataset::default().name(""); // must occupy a row in legend, even if name is empty
        let data_unnamed = Dataset::default(); // must not occupy a row in legend
        let widget = Chart::new(vec![data_named_1, data_unnamed, data_named_2]);
        let buffer = Buffer::empty(Rect::new(0, 0, 50, 25));
        let layout = widget.layout(buffer.area).unwrap();

        assert!(layout.legend_area.is_some());
        assert_eq!(layout.legend_area.unwrap().height, 4); // 2 for borders, 2 for rows
    }

    #[test]
    fn no_legend_if_no_named_datasets() {
        let dataset = Dataset::default();
        let widget = Chart::new(vec![dataset; 3]);
        let buffer = Buffer::empty(Rect::new(0, 0, 50, 25));
        let layout = widget.layout(buffer.area).unwrap();

        assert!(layout.legend_area.is_none());
    }

    #[test]
    fn dataset_legend_style_is_patched() {
        let long_dataset_name = Dataset::default().name("Very long name");
        let short_dataset =
            Dataset::default().name(Line::from("Short name").alignment(Alignment::Right));
        let widget = Chart::new(vec![long_dataset_name, short_dataset])
            .hidden_legend_constraints((100.into(), 100.into()));
        let mut buffer = Buffer::empty(Rect::new(0, 0, 20, 5));
        widget.render(buffer.area, &mut buffer);
        let expected = Buffer::with_lines([
            "    ┌──────────────┐",
            "    │Very long name│",
            "    │    Short name│",
            "    └──────────────┘",
            "                    ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn test_chart_have_a_topleft_legend() {
        let chart = Chart::new(vec![Dataset::default().name("Ds1")])
            .legend_position(Some(LegendPosition::TopLeft));
        let area = Rect::new(0, 0, 30, 20);
        let mut buffer = Buffer::empty(area);
        chart.render(buffer.area, &mut buffer);
        let expected = Buffer::with_lines([
            "┌───┐                         ",
            "│Ds1│                         ",
            "└───┘                         ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn test_chart_have_a_long_y_axis_title_overlapping_legend() {
        let chart = Chart::new(vec![Dataset::default().name("Ds1")])
            .y_axis(Axis::default().title("The title overlap a legend."));
        let area = Rect::new(0, 0, 30, 20);
        let mut buffer = Buffer::empty(area);
        chart.render(buffer.area, &mut buffer);
        let expected = Buffer::with_lines([
            "The title overlap a legend.   ",
            "                         ┌───┐",
            "                         │Ds1│",
            "                         └───┘",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
            "                              ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn test_chart_have_overflowed_y_axis() {
        let chart = Chart::new(vec![Dataset::default().name("Ds1")])
            .y_axis(Axis::default().title("The title overlap a legend."));
        let area = Rect::new(0, 0, 10, 10);
        let mut buffer = Buffer::empty(area);
        chart.render(buffer.area, &mut buffer);
        let expected = Buffer::with_lines([
            "          ",
            "          ",
            "          ",
            "          ",
            "          ",
            "          ",
            "          ",
            "          ",
            "          ",
            "          ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn test_legend_area_can_fit_same_chart_area() {
        let name = "Data";
        let chart = Chart::new(vec![Dataset::default().name(name)])
            .hidden_legend_constraints((Constraint::Percentage(100), Constraint::Percentage(100)));
        let area = Rect::new(0, 0, name.len() as u16 + 2, 3);
        let mut buffer = Buffer::empty(area);
        for position in [
            LegendPosition::TopLeft,
            LegendPosition::Top,
            LegendPosition::TopRight,
            LegendPosition::Left,
            LegendPosition::Right,
            LegendPosition::Bottom,
            LegendPosition::BottomLeft,
            LegendPosition::BottomRight,
        ] {
            let chart = chart.clone().legend_position(Some(position));
            buffer.reset();
            chart.render(buffer.area, &mut buffer);
            #[rustfmt::skip]
            let expected = Buffer::with_lines([
                "┌────┐",
                "│Data│",
                "└────┘",
            ]);
            assert_eq!(buffer, expected);
        }
    }

    const DIAGONAL: &[(f64, f64)] = &[(0.0, 0.0), (5.0, 5.0), (10.0, 10.0)];

    fn axis() -> Axis<'static> {
        Axis::default().bounds([0.0, 10.0])
    }

    /// A chart with a 5 row high legend in the top right corner.
    fn chart_with_three_named_datasets() -> Chart<'static> {
        let datasets = ["aaa", "bbb", "ccc"]
            .map(|name| Dataset::default().name(name).data(DIAGONAL))
            .to_vec();
        Chart::new(datasets)
            .legend_position(Some(LegendPosition::TopRight))
            .x_axis(axis())
            .y_axis(axis())
    }

    #[test]
    fn default_axis_draws_no_line() {
        let chart = Chart::new(vec![Dataset::default().data(DIAGONAL)])
            .x_axis(axis())
            .y_axis(axis());
        let mut buffer = Buffer::empty(Rect::new(0, 0, 12, 6));
        chart.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "           •",
            "            ",
            "            ",
            "      •     ",
            "            ",
            "•           ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn axis_with_labels_draws_line() {
        let chart = Chart::new(vec![Dataset::default().data(DIAGONAL)])
            .x_axis(axis().labels(["0", "10"]))
            .y_axis(axis().labels(["0", "10"]));
        let mut buffer = Buffer::empty(Rect::new(0, 0, 12, 6));
        chart.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "10│        •",
            "  │         ",
            "  │    •    ",
            "0 │•        ",
            "  └─────────",
            "  0       10",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn min_width_constraint_does_not_force_legend_to_show() {
        let chart = chart_with_three_named_datasets()
            .hidden_legend_constraints((Constraint::Min(0), Constraint::Ratio(1, 4)));
        let mut buffer = Buffer::empty(Rect::new(0, 0, 20, 10));
        chart.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "                   •",
            "                    ",
            "                    ",
            "                    ",
            "                    ",
            "          •         ",
            "                    ",
            "                    ",
            "                    ",
            "•                   ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn fill_constraints_show_legend_when_it_fits() {
        let chart = chart_with_three_named_datasets()
            .hidden_legend_constraints((Constraint::Fill(1), Constraint::Fill(1)));
        let mut buffer = Buffer::empty(Rect::new(0, 0, 20, 10));
        chart.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "               ┌───┐",
            "               │aaa│",
            "               │bbb│",
            "               │ccc│",
            "               └───┘",
            "          •         ",
            "                    ",
            "                    ",
            "                    ",
            "•                   ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn fill_constraints_hide_legend_when_it_does_not_fit() {
        let chart = chart_with_three_named_datasets()
            .hidden_legend_constraints((Constraint::Fill(1), Constraint::Fill(1)));
        let mut buffer = Buffer::empty(Rect::new(0, 0, 20, 4));
        chart.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "                   •",
            "                    ",
            "          •         ",
            "•                   ",
        ]);
        assert_eq!(buffer, expected);
    }

    /// A 3 row legend fits a 3 row graph area on its own (see
    /// `test_legend_area_can_fit_same_chart_area`), but the x axis title needs a row of its own,
    /// so the legend is hidden.
    #[test]
    fn legend_hidden_when_x_axis_title_leaves_no_room() {
        let chart = Chart::new(vec![Dataset::default().name("Data").data(DIAGONAL)])
            .legend_position(Some(LegendPosition::TopRight))
            .hidden_legend_constraints((Constraint::Fill(1), Constraint::Fill(1)))
            .x_axis(axis().title("X"))
            .y_axis(axis());
        let mut buffer = Buffer::empty(Rect::new(0, 0, 6, 3));
        chart.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "     •",
            "   •  ",
            "•    X",
        ]);
        assert_eq!(buffer, expected);
    }

    /// The legend moves down a row only when the y axis title needs the space, wherever the chart
    /// is on the screen.
    #[rstest]
    #[case::left_of_screen(0)]
    #[case::right_of_screen(50)]
    fn top_legend_is_on_first_row(#[case] x: u16) {
        let chart = Chart::new(vec![Dataset::default().name("Data")])
            .legend_position(Some(LegendPosition::Top))
            .hidden_legend_constraints((Constraint::Fill(1), Constraint::Fill(1)));
        let mut buffer = Buffer::empty(Rect::new(x, 0, 20, 4));
        chart.render(buffer.area, &mut buffer);
        let mut expected = Buffer::with_lines([
            "       ┌────┐       ",
            "       │Data│       ",
            "       └────┘       ",
            "                    ",
        ]);
        expected.area.x = x;
        assert_eq!(buffer, expected);
    }

    #[test]
    fn legend_constraints_measure_graph_area_without_axis_labels() {
        let chart = Chart::new(vec![Dataset::default().name("1234567").data(DIAGONAL)])
            .legend_position(Some(LegendPosition::TopRight))
            .hidden_legend_constraints((Constraint::Ratio(1, 2), Constraint::Fill(1)))
            .x_axis(axis());

        let mut buffer = Buffer::empty(Rect::new(0, 0, 20, 8));
        chart
            .clone()
            .y_axis(axis())
            .render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "           ┌───────┐",
            "           │1234567│",
            "           └───────┘",
            "                    ",
            "          •         ",
            "                    ",
            "                    ",
            "•                   ",
        ]);
        assert_eq!(buffer, expected);

        // The labels and axis line leave a 15 column graph area, half of which is too narrow.
        buffer.reset();
        chart
            .y_axis(axis().labels(["0", "1000"]))
            .render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "1000│              •",
            "    │               ",
            "    │               ",
            "    │               ",
            "    │       •       ",
            "    │               ",
            "    │               ",
            "0   │•              ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[rstest]
    #[case(Some(LegendPosition::TopLeft), [
        "┌────┐   ",
        "│Data│   ",
        "└────┘   ",
        "         ",
        "         ",
        "         ",
    ])]
    #[case(Some(LegendPosition::Top), [
        " ┌────┐  ",
        " │Data│  ",
        " └────┘  ",
        "         ",
        "         ",
        "         ",
    ])]
    #[case(Some(LegendPosition::TopRight), [
        "   ┌────┐",
        "   │Data│",
        "   └────┘",
        "         ",
        "         ",
        "         ",
    ])]
    #[case(Some(LegendPosition::Left), [
        "         ",
        "┌────┐   ",
        "│Data│   ",
        "└────┘   ",
        "         ",
        "         ",
    ])]
    #[case(Some(LegendPosition::Right), [
        "         ",
        "   ┌────┐",
        "   │Data│",
        "   └────┘",
        "         ",
        "         ",
    ])]
    #[case(Some(LegendPosition::BottomLeft), [
        "         ",
        "         ",
        "         ",
        "┌────┐   ",
        "│Data│   ",
        "└────┘   ",
    ])]
    #[case(Some(LegendPosition::Bottom), [
        "         ",
        "         ",
        "         ",
        " ┌────┐  ",
        " │Data│  ",
        " └────┘  ",
    ])]
    #[case(Some(LegendPosition::BottomRight), [
        "         ",
        "         ",
        "         ",
        "   ┌────┐",
        "   │Data│",
        "   └────┘",
    ])]
    #[case(None, [
        "         ",
        "         ",
        "         ",
        "         ",
        "         ",
        "         ",
    ])]
    fn test_legend_of_chart_have_odd_margin_size<'line, Lines>(
        #[case] legend_position: Option<LegendPosition>,
        #[case] expected: Lines,
    ) where
        Lines: IntoIterator,
        Lines::Item: Into<Line<'line>>,
    {
        let name = "Data";
        let area = Rect::new(0, 0, name.len() as u16 + 2 + 3, 3 + 3);
        let mut buffer = Buffer::empty(area);
        let chart = Chart::new(vec![Dataset::default().name(name)])
            .legend_position(legend_position)
            .hidden_legend_constraints((Constraint::Percentage(100), Constraint::Percentage(100)));
        chart.render(buffer.area, &mut buffer);
        assert_eq!(buffer, Buffer::with_lines(expected));
    }

    #[test]
    fn bar_chart() {
        let data = [
            (0.0, 0.0),
            (2.0, 1.0),
            (4.0, 4.0),
            (6.0, 8.0),
            (8.0, 9.0),
            (10.0, 10.0),
        ];
        let chart = Chart::new(vec![
            Dataset::default()
                .data(&data)
                .marker(symbols::Marker::Dot)
                .graph_type(GraphType::Bar),
        ])
        .x_axis(Axis::default().bounds([0.0, 10.0]))
        .y_axis(Axis::default().bounds([0.0, 10.0]));
        let area = Rect::new(0, 0, 11, 11);
        let mut buffer = Buffer::empty(area);
        chart.render(buffer.area, &mut buffer);
        let expected = Buffer::with_lines([
            "          •",
            "        • •",
            "      • • •",
            "      • • •",
            "      • • •",
            "      • • •",
            "    • • • •",
            "    • • • •",
            "    • • • •",
            "  • • • • •",
            "• • • • • •",
        ]);
        assert_eq!(buffer, expected);
    }

    #[rstest]
    #[case::line(GraphType::Line)]
    #[case::bar(GraphType::Bar)]
    fn nan_data_point_with_reversed_bounds(#[case] graph_type: GraphType) {
        let data = [(0.0, 0.0), (1.0, f64::NAN)];
        let chart = Chart::new(vec![Dataset::default().data(&data).graph_type(graph_type)])
            .x_axis(Axis::default().bounds([0.0, 1.0]))
            .y_axis(Axis::default().bounds([1.0, 0.0]));
        let area = Rect::new(0, 0, 3, 3);
        let mut buffer = Buffer::empty(area);
        chart.render(area, &mut buffer);
    }

    #[rstest]
    #[case::dot(symbols::Marker::Dot, '•')]
    #[case::dot(symbols::Marker::Braille, '⢣')]
    fn overlapping_lines(#[case] marker: symbols::Marker, #[case] symbol: char) {
        let data_diagonal_up = [(0.0, 0.0), (5.0, 5.0)];
        let data_diagonal_down = [(0.0, 5.0), (5.0, 0.0)];
        let lines = vec![
            Dataset::default()
                .data(&data_diagonal_up)
                .marker(symbols::Marker::Block)
                .graph_type(GraphType::Line)
                .blue(),
            Dataset::default()
                .data(&data_diagonal_down)
                .marker(marker)
                .graph_type(GraphType::Line)
                .red(),
        ];
        let chart = Chart::new(lines)
            .x_axis(Axis::default().bounds([0.0, 5.0]))
            .y_axis(Axis::default().bounds([0.0, 5.0]));
        let area = Rect::new(0, 0, 5, 5);
        let mut buffer = Buffer::empty(area);
        chart.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let mut expected = Buffer::with_lines([
            format!("{symbol}   █"),
            format!(" {symbol} █ "),
            format!("  {symbol}  "),
            format!(" █ {symbol} "),
            format!("█   {symbol}"),
        ]);
        for i in 0..5 {
            // The Marker::Dot and Marker::Braille tiles have the
            // foreground set to Red.
            expected.set_style(Rect::new(i, i, 1, 1), Style::new().fg(Color::Red));
            // The Marker::Block tiles have both the foreground and
            // background set to Blue.
            expected.set_style(
                Rect::new(i, 4 - i, 1, 1),
                Style::new().fg(Color::Blue).bg(Color::Blue),
            );
        }
        // Where the Marker::Dot/Braille overlaps with Marker::Block,
        // the background is set to blue from the Block, but the
        // foreground is set to red from the Dot/Braille.  This allows
        // two line plots to overlap, so long as one of them is a
        // Block.
        expected.set_style(
            Rect::new(2, 2, 1, 1),
            Style::new().fg(Color::Red).bg(Color::Blue),
        );

        assert_eq!(buffer, expected);
    }

    #[test]
    fn filled_line() {
        let data = [(0.0, 0.0), (5.0, 5.0), (10.0, 5.0)];
        let chart = Chart::new(vec![
            Dataset::default()
                .data(&data)
                .marker(symbols::Marker::Dot)
                .fill_to_y(0.0)
                .graph_type(GraphType::Area),
        ])
        .x_axis(Axis::default().bounds([0.0, 10.0]))
        .y_axis(Axis::default().bounds([0.0, 10.0]));
        let area = Rect::new(0, 0, 11, 11);
        let mut buffer = Buffer::empty(area);
        chart.render(buffer.area, &mut buffer);
        let expected = Buffer::with_lines([
            "           ",
            "           ",
            "           ",
            "           ",
            "           ",
            "     ••••••",
            "    •••••••",
            "   ••••••••",
            "  •••••••••",
            " ••••••••••",
            "•••••••••••",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn render_in_minimal_buffer() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 1, 1));
        let chart = Chart::new(vec![Dataset::default().data(&[(0.0, 0.0), (1.0, 1.0)])])
            .x_axis(Axis::default().bounds([0.0, 1.0]))
            .y_axis(Axis::default().bounds([0.0, 1.0]));
        // This should not panic, even if the buffer is too small to render the chart.
        chart.render(buffer.area, &mut buffer);
        assert_eq!(buffer, Buffer::with_lines(["•"]));
    }

    #[test]
    fn render_in_zero_size_buffer() {
        let mut buffer = Buffer::empty(Rect::ZERO);
        let chart = Chart::new(vec![Dataset::default().data(&[(0.0, 0.0), (1.0, 1.0)])])
            .x_axis(Axis::default().bounds([0.0, 1.0]))
            .y_axis(Axis::default().bounds([0.0, 1.0]));
        // This should not panic, even if the buffer has zero size.
        chart.render(buffer.area, &mut buffer);
    }

    /// Builds a chart whose only visible content is the row of x axis labels.
    fn x_label_chart(labels: &[&str]) -> Chart<'static> {
        let labels: Vec<Line<'static>> = labels
            .iter()
            .map(|label| Line::from(label.to_string()))
            .collect();
        Chart::new(vec![])
            .x_axis(Axis::default().bounds([0.0, 1.0]).labels(labels))
            .y_axis(Axis::default().bounds([0.0, 1.0]))
    }

    /// The x label row, rendered 30 columns wide to match the expectations below.
    fn x_label_row(labels: &[&str]) -> String {
        let area = Rect::new(0, 0, 30, 2);
        let mut buffer = Buffer::empty(area);
        x_label_chart(labels).render(area, &mut buffer);
        (0..area.width).map(|x| buffer[(x, 1)].symbol()).collect()
    }

    /// The columns spanned by the label whose characters all start with `symbol`.
    fn rendered_span(buffer: &Buffer, row: u16, symbol: char) -> Option<(u16, u16)> {
        let columns: Vec<u16> = (0..buffer.area.width)
            .filter(|&x| buffer[(x, row)].symbol().starts_with(symbol))
            .collect();
        Some((*columns.first()?, *columns.last()?))
    }

    /// Expected columns are worked out by hand from the documented formula rather than taken from
    /// the implementation: for a graph area at column 1, 29 wide, that is
    /// `1 + round(28 * index / gaps)`.
    #[rstest]
    #[case::two(2, &[1, 29])]
    #[case::four(4, &[1, 10, 20, 29])]
    #[case::six(6, &[1, 7, 12, 18, 23, 29])]
    fn x_label_ticks_divide_the_axis_evenly(#[case] label_count: u16, #[case] expected: &[u16]) {
        let graph_area = Rect::new(1, 0, 29, 1);
        let ticks: Vec<u16> = (0..label_count)
            .map(|index| Chart::x_label_tick(graph_area, index, label_count))
            .collect();
        assert_eq!(ticks, expected);
    }

    /// Expected rows are written out by hand rather than derived from [`Chart::x_label_tick`], so
    /// a matching pair of mistakes in the helper and the renderer still fails here.
    ///
    /// Labels used to bunch towards the left, leaving a wide gap before the last one. See
    /// <https://github.com/ratatui/ratatui/issues/334>.
    #[rstest]
    #[case::two_unchanged(&["0", "1"], "0                            1")]
    #[case::three(&["0", "1", "2"], "0              1             2")]
    #[case::four(&["0", "1", "2", "3"], "0         1         2        3")]
    #[case::six(&["0", "1", "2", "3", "4", "5"], "0      1    2     3    4     5")]
    fn x_labels_are_evenly_spaced(#[case] labels: &[&str], #[case] expected: &str) {
        assert_eq!(x_label_row(labels), expected);
    }

    /// Multi-character labels are centered on their tick, not aligned to one side of it.
    #[test]
    fn x_labels_are_centered_on_their_ticks() {
        let labels = ["000", "111", "222", "333"];
        let area = Rect::new(0, 0, 30, 2);
        let chart = x_label_chart(&labels);
        let graph_area = chart.layout(area).unwrap().graph_area;
        let mut buffer = Buffer::empty(area);
        chart.render(area, &mut buffer);

        for index in 1..labels.len() as u16 - 1 {
            let symbol = labels[index as usize].chars().next().expect("empty label");
            let (first, last) = rendered_span(&buffer, 1, symbol)
                .unwrap_or_else(|| panic!("label {index} was not rendered"));
            let tick = Chart::x_label_tick(graph_area, index, labels.len() as u16);
            assert_eq!(
                first.midpoint(last),
                tick,
                "label {index} spans {first}..={last}, which is not centered on tick {tick}"
            );
        }
    }

    /// Intermediate labels align with their plotted points, including when their positions round
    /// up or fall exactly halfway between columns (three labels in a 31-column chart).
    #[rstest]
    fn x_labels_align_with_plotted_data(
        #[values(3, 4, 6)] label_count: u16,
        #[values(30, 31, 32)] width: u16,
    ) {
        let data: Vec<_> = (0..label_count)
            .map(|index| (f64::from(index), 0.0))
            .collect();
        let labels: Vec<_> = (0..label_count).map(|index| index.to_string()).collect();
        let chart = Chart::new(vec![
            Dataset::default()
                .data(&data)
                .marker(symbols::Marker::Block),
        ])
        .x_axis(
            Axis::default()
                .bounds([0.0, f64::from(label_count - 1)])
                .labels(labels),
        )
        .y_axis(Axis::default().bounds([0.0, 1.0]));
        let area = Rect::new(0, 0, width, 3);
        let mut buffer = Buffer::empty(area);
        chart.render(area, &mut buffer);

        let data_columns: Vec<u16> = (0..area.width)
            .filter(|&x| buffer[(x, 0)].symbol() == symbols::block::FULL)
            .collect();
        assert_eq!(data_columns.len(), usize::from(label_count));
        for (index, &column) in data_columns.iter().enumerate().skip(1).take(data.len() - 2) {
            assert_eq!(
                buffer[(column, 2)].symbol(),
                index.to_string(),
                "label {index} should align with its data point in column {column}"
            );
        }

        // Endpoint labels retain their existing alignment at the edges of the chart.
        assert_eq!(buffer[(0, 2)].symbol(), "0");
        assert_eq!(
            buffer[(width - 1, 2)].symbol(),
            (label_count - 1).to_string()
        );
    }

    #[rstest]
    #[case::four(4)]
    fn x_labels_in_narrow_areas(#[case] width: u16) {
        let area = Rect::new(0, 0, width, 2);
        let mut buffer = Buffer::empty(area);
        // This should not panic, however little room there is for the labels.
        x_label_chart(&["0", "1", "2", "3", "4", "5"]).render(area, &mut buffer);
    }

    /// A label wider than the room between its neighbours is truncated, not drawn over them.
    ///
    /// The middle label is centered on column 15 and truncated to the nine columns that fit
    /// between the endpoint labels, leaving a blank column against each.
    #[rstest]
    #[case::wide_middle(
        &["0", "BBBBBBBBBBBBB", "CCCCCCCCC"],
        "0          BBBBBBBBB CCCCCCCCC"
    )]
    #[case::wide_first(
        &["AAAAAAAAA", "BBBBBBBBBBBBB", "2"],
        "AAAAAAAAA        BBBBB       2"
    )]
    fn wide_x_labels_do_not_overwrite_their_neighbours(
        #[case] labels: &[&str],
        #[case] expected: &str,
    ) {
        assert_eq!(x_label_row(labels), expected);
    }

    /// Neighbouring labels keep a blank column between them, and neither text nor style bleeds
    /// across.
    ///
    /// The intermediate labels are longer than the room available, so each fills its area exactly.
    /// The rendered spans are therefore the areas themselves, and a gap between spans is the
    /// `left_area.right() < right_area.x` the endpoint bounds alone do not guarantee.
    #[test]
    fn adjacent_x_labels_do_not_touch() {
        let labels = vec![
            Line::from("0"),
            Line::from("AAAAAAAAAAAA").red(),
            Line::from("BBBBBBBBBBBB").green(),
            Line::from("CCCCCCCCCCCC").blue(),
            Line::from("DDDDDDDDDDDD").magenta(),
            Line::from("5"),
        ];
        let label_count = labels.len() as u16;
        let area = Rect::new(0, 0, 40, 2);
        let chart = Chart::new(vec![])
            .x_axis(Axis::default().bounds([0.0, 1.0]).labels(labels))
            .y_axis(Axis::default().bounds([0.0, 1.0]));
        let graph_area = chart.layout(area).unwrap().graph_area;
        let mut buffer = Buffer::empty(area);
        chart.render(area, &mut buffer);

        let expected = [
            ('A', Color::Red),
            ('B', Color::Green),
            ('C', Color::Blue),
            ('D', Color::Magenta),
        ];
        let mut spans = Vec::new();
        for (i, (symbol, color)) in expected.iter().enumerate() {
            let index = i as u16 + 1;
            let (first, last) = rendered_span(&buffer, 1, *symbol)
                .unwrap_or_else(|| panic!("label {index} was not rendered"));
            let tick = Chart::x_label_tick(graph_area, index, label_count);
            assert_eq!(
                first.midpoint(last),
                tick,
                "label {index} spans {first}..={last}, which is not centered on tick {tick}"
            );
            for x in first..=last {
                assert_eq!(
                    buffer[(x, 1)].fg,
                    *color,
                    "column {x} of label {index} carries a neighbour's style"
                );
            }
            spans.push((first, last));
        }

        for pair in spans.windows(2) {
            let left_end = pair[0].1;
            let right_start = pair[1].0;
            assert!(
                left_end + 1 < right_start,
                "labels touch: one ends at {left_end}, the next starts at {right_start}"
            );
            assert_eq!(buffer[(left_end + 1, 1)].symbol(), " ");
        }

        // The endpoint labels are untouched, and are separated from the intermediates too.
        assert_eq!(buffer[(0, 1)].symbol(), "0");
        assert_eq!(buffer[(area.width - 1, 1)].symbol(), "5");
        assert_eq!(buffer[(spans[0].0 - 1, 1)].symbol(), " ");
        assert_eq!(buffer[(spans[3].1 + 1, 1)].symbol(), " ");
    }

    #[rstest]
    fn render_chart_outside_buffer_is_noop(
        #[values(
            Rect::new(0, 10, 10, 8),
            Rect::new(40, 10, 10, 8),
            Rect::new(10, 0, 30, 10),
            Rect::new(10, 18, 30, 8),
            Rect::new(10, 10, 0, 8),
            Rect::new(10, 10, 30, 0)
        )]
        area: Rect,
    ) {
        let buffer_area = Rect::new(10, 10, 30, 8);
        let mut buf = Buffer::filled(buffer_area, ratatui_core::buffer::Cell::new("x"));
        let expected = buf.clone();
        Chart::new(vec![Dataset::default().name("one").data(&[(0.0, 1.0)])]).render(area, &mut buf);
        assert_eq!(buf, expected, "rendering into {area:?}");
    }

    #[test]
    fn render_chart_clips_to_offset_buffer() {
        let area = Rect::new(10, 10, 30, 8);
        let mut buf = Buffer::empty(area);
        let mut expected = Buffer::empty(area);
        let widget = Chart::new(vec![Dataset::default().name("one").data(&[(0.0, 1.0)])])
            .x_axis(Axis::default().bounds([0.0, 1.0]))
            .y_axis(Axis::default().bounds([0.0, 1.0]));
        (&widget).render(Rect::new(9, 9, 40, 10), &mut buf);
        (&widget).render(area, &mut expected);
        assert_eq!(buf, expected);
        assert_ne!(buf, Buffer::empty(area));
    }

    #[test]
    fn right_aligned_first_x_label_stays_inside_bordered_chart() {
        let area = Rect::new(0, 0, 12, 7);
        let mut buf = Buffer::empty(area);
        Chart::new(vec![])
            .block(Block::bordered())
            .x_axis(
                Axis::default()
                    .labels(["AAAA", "B", "C"])
                    .labels_alignment(Alignment::Right),
            )
            .render(area, &mut buf);

        assert_eq!(
            buf,
            Buffer::with_lines([
                "┌──────────┐",
                "│          │",
                "│          │",
                "│          │",
                "│──────────│",
                "│AAA  B   C│",
                "└──────────┘",
            ])
        );
    }

    #[test]
    fn right_aligned_first_x_label_does_not_write_left_of_area() {
        let mut buf = Buffer::with_lines(["##          "; 5]);
        Chart::new(vec![])
            .x_axis(
                Axis::default()
                    .labels(["AAAA", "B", "C"])
                    .labels_alignment(Alignment::Right),
            )
            .render(Rect::new(2, 0, 10, 5), &mut buf);

        assert_eq!(
            buf,
            Buffer::with_lines([
                "##          ",
                "##          ",
                "##          ",
                "##──────────",
                "##AAA  B   C",
            ])
        );
    }

    /// With 1800 labels on a 40-row chart, `index * last_row` exceeds `u16::MAX`.
    #[test]
    fn y_labels_do_not_overflow_wide_spacing() {
        let labels: Vec<String> = (0..1800).map(|i| i.to_string()).collect();
        let y_axis = Axis::default().labels(labels.iter().map(String::as_str));
        let chart = Chart::new(vec![]).y_axis(y_axis);
        let mut buffer = Buffer::empty(Rect::new(0, 0, 20, 40));

        chart.render(buffer.area, &mut buffer);

        // 1799 is the top label. It only reaches row 0 when the spacing product does not wrap.
        assert_eq!(buffer[(0, 0)].symbol(), "1");
    }

    /// A y title 65,535 columns wide used to overflow `width + 1`.
    #[test]
    fn y_title_u16_max_wide_does_not_panic() {
        let title = "x".repeat(usize::from(u16::MAX));
        let chart = Chart::new(vec![]).y_axis(Axis::default().title(title));
        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 5));
        chart.render(buffer.area, &mut buffer);
    }

    /// A legend wider than `u16::MAX` (name plus borders) used to overflow.
    #[test]
    fn legend_u16_max_wide_does_not_panic() {
        let name = "x".repeat(usize::from(u16::MAX - 1));
        let chart = Chart::new(vec![Dataset::default().name(name)]);
        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 5));
        chart.render(buffer.area, &mut buffer);
    }

    /// A legend taller than `u16::MAX` (one row per named dataset plus borders) used to overflow.
    #[test]
    fn legend_u16_max_tall_does_not_panic() {
        let datasets: Vec<Dataset> = (0..u16::MAX)
            .map(|_| Dataset::default().name("D"))
            .collect();
        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 5));
        Chart::new(datasets).render(buffer.area, &mut buffer);
    }

    /// More x labels than a `u16` can count used to wrap the label count and overflow the
    /// middle-label index.
    #[test]
    fn x_labels_more_than_u16_max_do_not_panic() {
        let labels: Vec<String> = (0..65_538).map(|i| i.to_string()).collect();
        let chart = Chart::new(vec![]).x_axis(Axis::default().labels(labels));
        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 5));
        chart.render(buffer.area, &mut buffer);
    }
}
