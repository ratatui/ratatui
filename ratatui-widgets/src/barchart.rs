//! The [`BarChart`] widget and its related types (e.g. [`Bar`], [`BarGroup`]).

use alloc::vec;
use alloc::vec::Vec;

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Direction, Rect};
use ratatui_core::style::{Style, Styled};
use ratatui_core::symbols;
use ratatui_core::text::Line;
use ratatui_core::widgets::Widget;

pub use self::bar::Bar;
pub use self::bar_group::BarGroup;
use crate::block::{Block, BlockExt};

mod bar;
mod bar_group;

/// A chart showing values as [bars](Bar).
///
/// Here is a possible `BarChart` output.
/// ```plain
/// ┌─────────────────────────────────┐
/// │                             ████│
/// │                        ▅▅▅▅ ████│
/// │            ▇▇▇▇        ████ ████│
/// │     ▄▄▄▄   ████ ████   ████ ████│
/// │▆10▆ █20█   █50█ █40█   █60█ █90█│
/// │ B1   B2     B1   B2     B1   B2 │
/// │ Group1      Group2      Group3  │
/// └─────────────────────────────────┘
/// ```
///
/// A `BarChart` is composed of a set of [`Bar`] which can be set via [`BarChart::data`].
/// Bars can be styled globally ([`BarChart::bar_style`]) or individually ([`Bar::style`]).
/// There are other methods available to style even more precisely. See [`Bar`] to find out about
/// each bar component.
///
/// The `BarChart` widget can also show groups of bars via [`BarGroup`].
/// A [`BarGroup`] is a set of [`Bar`], multiple can be added to a `BarChart` using
/// [`BarChart::data`] multiple time as demonstrated in the example below.
///
/// The chart can have a [`Direction`] (by default the bars are [`Vertical`](Direction::Vertical)).
/// This is set using [`BarChart::direction`].
///
/// Note: this is the only widget that doesn't implement `Widget` for `&T` because the current
/// implementation modifies the internal state of self. This will be fixed in the future.
///
/// # Examples
///
/// The following example creates a `BarChart` with two groups of bars.
/// The first group is added by an array slice (`&[(&str, u64)]`).
/// The second group is added by a [`BarGroup`] instance.
/// ```
/// use ratatui::style::{Style, Stylize};
/// use ratatui::widgets::{Bar, BarChart, BarGroup, Block};
///
/// BarChart::default()
///     .block(Block::bordered().title("BarChart"))
///     .bar_width(3)
///     .bar_gap(1)
///     .group_gap(3)
///     .bar_style(Style::new().yellow().on_red())
///     .value_style(Style::new().red().bold())
///     .label_style(Style::new().white())
///     .data(&[("A0", 0), ("A1", 2), ("A2", 4), ("A3", 3)])
///     .data(BarGroup::new([
///         Bar::with_label("B0", 10),
///         Bar::with_label("B2", 20),
///     ]))
///     .max(4);
/// ```
///
/// For simpler usages, you can also create a `BarChart` simply by
///
/// ```rust
/// use ratatui::widgets::{Bar, BarChart};
///
/// BarChart::new([Bar::with_label("A", 10), Bar::with_label("B", 20)]);
/// ```
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct BarChart<'a> {
    /// Block to wrap the widget in
    block: Option<Block<'a>>,
    /// The width of each bar
    bar_width: u16,
    /// The gap between each bar
    bar_gap: u16,
    /// The gap between each group
    group_gap: u16,
    /// Set of symbols used to display the data
    bar_set: symbols::bar::Set<'a>,
    /// Style of the bars
    bar_style: Style,
    /// Style of the values printed at the bottom of each bar
    value_style: Style,
    /// Style of the labels printed under each bar
    label_style: Style,
    /// Style for the widget
    style: Style,
    /// vector of groups containing bars
    data: Vec<BarGroup<'a>>,
    /// Value necessary for a bar to reach the maximum height (if no value is specified,
    /// the maximum value in the data is taken as reference)
    max: Option<u64>,
    /// direction of the bars
    direction: Direction,
}

impl Default for BarChart<'_> {
    fn default() -> Self {
        Self {
            block: None,
            max: None,
            data: Vec::new(),
            bar_style: Style::default(),
            bar_width: 1,
            bar_gap: 1,
            value_style: Style::default(),
            label_style: Style::default(),
            group_gap: 0,
            bar_set: symbols::bar::NINE_LEVELS,
            style: Style::default(),
            direction: Direction::Vertical,
        }
    }
}

impl<'a> BarChart<'a> {
    /// Creates a new vertical `BarChart` widget with the given bars.
    ///
    /// The `bars` parameter accepts any type that can be converted into a `Vec<Bar>`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui::layout::Direction;
    /// use ratatui::widgets::{Bar, BarChart};
    ///
    /// BarChart::new(vec![Bar::with_label("A", 10), Bar::with_label("B", 10)]);
    /// ```
    pub fn new<T: Into<Vec<Bar<'a>>>>(bars: T) -> Self {
        Self {
            data: Self::non_empty_groups(vec![BarGroup::new(bars.into())]),
            direction: Direction::Vertical,
            ..Default::default()
        }
    }

    /// Creates a new `BarChart` widget with a vertical direction.
    ///
    /// This function is equivalent to `BarChart::new()`.
    pub fn vertical(bars: impl Into<Vec<Bar<'a>>>) -> Self {
        Self::new(bars)
    }

    /// Creates a new `BarChart` widget with a horizontal direction.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui::widgets::{Bar, BarChart};
    ///
    /// BarChart::horizontal(vec![Bar::with_label("A", 10), Bar::with_label("B", 20)]);
    /// ```
    pub fn horizontal(bars: impl Into<Vec<Bar<'a>>>) -> Self {
        Self {
            data: Self::non_empty_groups(vec![BarGroup::new(bars.into())]),
            direction: Direction::Horizontal,
            ..Default::default()
        }
    }

    /// Creates a new `BarChart` widget with a group of bars.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui::widgets::{Bar, BarChart, BarGroup};
    ///
    /// BarChart::grouped(vec![
    ///     BarGroup::with_label(
    ///         "Group 1",
    ///         vec![Bar::with_label("A", 10), Bar::with_label("B", 20)],
    ///     ),
    ///     BarGroup::with_label(
    ///         "Group 2",
    ///         [Bar::with_label("C", 30), Bar::with_label("D", 40)],
    ///     ),
    /// ]);
    /// ```
    pub fn grouped<T: Into<Vec<BarGroup<'a>>>>(groups: T) -> Self {
        Self {
            data: Self::non_empty_groups(groups.into()),
            ..Default::default()
        }
    }

    /// Returns a new vector of groups without the empty ones.
    fn non_empty_groups(groups: Vec<BarGroup<'a>>) -> Vec<BarGroup<'a>> {
        groups
            .into_iter()
            .filter(|group| !group.bars.is_empty())
            .collect()
    }

    /// Add group of bars to the `BarChart`
    ///
    /// # Examples
    ///
    /// The following example creates a `BarChart` with two groups of bars.
    /// The first group is added by an array slice (`&[(&str, u64)]`).
    /// The second group is added by a [`BarGroup`] instance.
    /// ```
    /// use ratatui::widgets::{Bar, BarChart, BarGroup};
    ///
    /// BarChart::default()
    ///     .data(&[("B0", 0), ("B1", 2), ("B2", 4), ("B3", 3)])
    ///     .data(BarGroup::new([
    ///         Bar::with_label("A", 10),
    ///         Bar::with_label("B", 20),
    ///     ]));
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn data(mut self, data: impl Into<BarGroup<'a>>) -> Self {
        let group: BarGroup = data.into();
        if !group.bars.is_empty() {
            self.data.push(group);
        }
        self
    }

    /// Surround the [`BarChart`] with a [`Block`].
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self
    }

    /// Set the value necessary for a [`Bar`] to reach the maximum height.
    ///
    /// If not set, the maximum value in the data is taken as reference.
    ///
    /// # Examples
    ///
    /// This example shows the default behavior when `max` is not set.
    /// The maximum value in the dataset is taken (here, `100`).
    /// ```
    /// use ratatui::widgets::BarChart;
    /// BarChart::default().data(&[("foo", 1), ("bar", 2), ("baz", 100)]);
    /// // Renders
    /// //     █
    /// //     █
    /// // f b b
    /// ```
    ///
    /// This example shows a custom max value.
    /// The maximum height being `2`, `bar` & `baz` render as the max.
    /// ```
    /// use ratatui::widgets::BarChart;
    ///
    /// BarChart::default()
    ///     .data(&[("foo", 1), ("bar", 2), ("baz", 100)])
    ///     .max(2);
    /// // Renders
    /// //   █ █
    /// // █ █ █
    /// // f b b
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn max(mut self, max: u64) -> Self {
        self.max = Some(max);
        self
    }

    /// Set the default style of the bar.
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// It is also possible to set individually the style of each [`Bar`].
    /// In this case the default style will be patched by the individual style
    ///
    /// [`Color`]: ratatui_core::style::Color
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn bar_style<S: Into<Style>>(mut self, style: S) -> Self {
        self.bar_style = style.into();
        self
    }

    /// Set the width of the displayed bars.
    ///
    /// For [`Horizontal`](ratatui_core::layout::Direction::Horizontal) bars this becomes the height
    /// of the bar.
    ///
    /// If not set, this defaults to `1`.
    /// The bar label also uses this value as its width.
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn bar_width(mut self, width: u16) -> Self {
        self.bar_width = width;
        self
    }

    /// Set the gap between each bar.
    ///
    /// If not set, this defaults to `1`.
    /// The bar label will never be larger than the bar itself, even if the gap is sufficient.
    ///
    /// # Example
    ///
    /// This shows two bars with a gap of `3`. Notice the labels will always stay under the bar.
    /// ```
    /// use ratatui::widgets::BarChart;
    ///
    /// BarChart::default()
    ///     .data(&[("foo", 1), ("bar", 2)])
    ///     .bar_gap(3);
    /// // Renders
    /// //     █
    /// // █   █
    /// // f   b
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn bar_gap(mut self, gap: u16) -> Self {
        self.bar_gap = gap;
        self
    }

    /// The [`bar::Set`](ratatui_core::symbols::bar::Set) to use for displaying the bars.
    ///
    /// If not set, the default is [`bar::NINE_LEVELS`](ratatui_core::symbols::bar::NINE_LEVELS).
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn bar_set(mut self, bar_set: symbols::bar::Set<'a>) -> Self {
        self.bar_set = bar_set;
        self
    }

    /// Set the default value style of the bar.
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// It is also possible to set individually the value style of each [`Bar`].
    /// In this case the default value style will be patched by the individual value style
    ///
    /// # See also
    ///
    /// [`Bar::value_style`] to set the value style individually.
    ///
    /// [`Color`]: ratatui_core::style::Color
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn value_style<S: Into<Style>>(mut self, style: S) -> Self {
        self.value_style = style.into();
        self
    }

    /// Set the default label style of the groups and bars.
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// It is also possible to set individually the label style of each [`Bar`] or [`BarGroup`].
    /// In this case the default label style will be patched by the individual label style
    ///
    /// # See also
    ///
    /// [`Bar::label`] to set the label style individually.
    ///
    /// [`Color`]: ratatui_core::style::Color
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn label_style<S: Into<Style>>(mut self, style: S) -> Self {
        self.label_style = style.into();
        self
    }

    /// Set the gap between [`BarGroup`].
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn group_gap(mut self, gap: u16) -> Self {
        self.group_gap = gap;
        self
    }

    /// Set the style of the entire chart.
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// The style will be applied to everything that isn't styled (borders, bars, labels, ...).
    ///
    /// [`Color`]: ratatui_core::style::Color
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn style<S: Into<Style>>(mut self, style: S) -> Self {
        self.style = style.into();
        self
    }

    /// Set the direction of the bars.
    ///
    /// [`Vertical`](ratatui_core::layout::Direction::Vertical) bars are the default.
    ///
    /// # Examples
    ///
    /// Vertical bars
    /// ```plain
    ///   █
    /// █ █
    /// f b
    /// ```
    ///
    /// Horizontal bars
    /// ```plain
    /// █foo██
    ///
    /// █bar██
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }
}

#[derive(Clone, Copy)]
struct LabelInfo {
    group_label_visible: bool,
    bar_label_visible: bool,
    height: u16,
}

impl BarChart<'_> {
    /// Returns the visible bars length in ticks. A cell contains 8 ticks.
    /// `available_space` used to calculate how many bars can fit in the space
    /// `bar_max_length` is the maximal length a bar can take.
    fn group_ticks(&self, available_space: u16, bar_max_length: u16) -> Vec<Vec<u64>> {
        let max: u64 = self.maximum_data_value();
        self.data
            .iter()
            .scan(available_space, |space, group| {
                if *space == 0 {
                    return None;
                }
                let bar_count = u16::try_from(group.bars.len()).unwrap_or(u16::MAX);
                let group_width = self.bars_width(bar_count);

                // `space` is a `u16`, so a group whose width saturates at `u16::MAX` never fits
                // whole and takes the partial-fit branch. `bars_width` is 0 only for an empty group
                // or zero-width bars with no gap, which always fit, so `slot_width` is never 0.
                let visible_count = if *space > group_width {
                    let used = group_width
                        .saturating_add(self.group_gap)
                        .saturating_add(self.bar_gap);
                    *space = space.saturating_sub(used);
                    Some(group.bars.len())
                } else {
                    // These sums can pass `u16::MAX`. Stopping there would make a bar that is too
                    // wide look like it fits.
                    let bar_gap = usize::from(self.bar_gap);
                    let slot_width = usize::from(self.bar_width) + bar_gap;
                    let max_bars = (usize::from(*space) + bar_gap) / slot_width;
                    if max_bars > 0 {
                        *space = 0;
                        Some(max_bars)
                    } else {
                        None
                    }
                };

                visible_count.map(|count| {
                    group
                        .bars
                        .iter()
                        .take(count)
                        .map(|bar| Self::scale_ticks(bar.value, max, bar_max_length))
                        .collect()
                })
            })
            .collect()
    }

    fn scale_ticks(value: u64, max: u64, max_length: u16) -> u64 {
        let max_ticks = u128::from(max_length) * 8;
        let ticks = u128::from(value) * max_ticks / u128::from(max);
        ticks.min(max_ticks) as u64
    }

    /// Get label information.
    ///
    /// height is the number of lines, which depends on whether we need to print the bar
    /// labels and/or the group labels.
    /// - If there are no labels, height is 0.
    /// - If there are only bar labels, height is 1.
    /// - If there are only group labels, height is 1.
    /// - If there are both bar and group labels, height is 2.
    fn label_info(&self, available_height: u16) -> LabelInfo {
        if available_height == 0 {
            return LabelInfo {
                group_label_visible: false,
                bar_label_visible: false,
                height: 0,
            };
        }

        let bar_label_visible = self
            .data
            .iter()
            .any(|e| e.bars.iter().any(|e| e.label.is_some()));

        if available_height == 1 && bar_label_visible {
            return LabelInfo {
                group_label_visible: false,
                bar_label_visible: true,
                height: 1,
            };
        }

        let group_label_visible = self.data.iter().any(|e| e.label.is_some());
        LabelInfo {
            group_label_visible,
            bar_label_visible,
            // convert true to 1 and false to 0 and add the two values
            height: u16::from(group_label_visible) + u16::from(bar_label_visible),
        }
    }

    fn render_horizontal(&self, buf: &mut Buffer, area: Rect) {
        // get the longest label
        let label_size = self
            .data
            .iter()
            .flat_map(|group| group.bars.iter().map(|bar| &bar.label))
            .flatten() // bar.label is an Option<Line>
            .map(Line::width)
            .max()
            .unwrap_or(0);
        let label_size = u16::try_from(label_size).unwrap_or(u16::MAX);

        // The label column cannot be wider than the chart area itself. Without this clamp a
        // label longer than the area is written past the widget's right edge.
        let label_size = label_size.min(area.width);

        let label_x = area.x;
        let bars_area = {
            let margin = u16::from(label_size != 0);
            Rect {
                x: area.x.saturating_add(label_size).saturating_add(margin),
                width: area.width.saturating_sub(label_size).saturating_sub(margin),
                ..area
            }
        };

        let group_ticks = self.group_ticks(bars_area.height, bars_area.width);

        // print all visible bars, label and values
        let mut bar_y = bars_area.top();
        let mut label_y = bar_y;
        for (ticks_vec, group) in group_ticks.into_iter().zip(self.data.iter()) {
            for (ticks, bar) in ticks_vec.into_iter().zip(group.bars.iter()) {
                let bar_length = (ticks / 8) as u16;
                let bar_style = self.bar_style.patch(bar.style);

                for y in 0..self.bar_width {
                    let bar_y = bar_y + y;
                    for x in 0..bars_area.width {
                        let symbol = if x < bar_length {
                            self.bar_set.full
                        } else {
                            self.bar_set.empty
                        };
                        buf[(bars_area.left() + x, bar_y)]
                            .set_symbol(symbol)
                            .set_style(bar_style);
                    }
                }

                let bar_value_area = Rect {
                    y: bar_y + (self.bar_width >> 1),
                    ..bars_area
                };

                // label
                if let Some(label) = &bar.label {
                    buf.set_line(label_x, bar_value_area.top(), label, label_size);
                }

                bar.render_value_with_different_styles(
                    buf,
                    bar_value_area,
                    bar_length as usize,
                    self.value_style,
                    self.bar_style,
                );

                label_y = bar_y.saturating_add(self.bar_width);
                bar_y = label_y.saturating_add(self.bar_gap);
            }

            // if group_gap is zero, then there is no place to print the group label
            // check also if the group label is still inside the visible area
            if self.group_gap > 0 && label_y < bars_area.bottom() {
                let label_rect = Rect {
                    y: label_y,
                    ..bars_area
                };
                group.render_label(buf, label_rect, self.label_style);
                bar_y = bar_y.saturating_add(self.group_gap);
            }
        }
    }

    fn render_vertical(&self, buf: &mut Buffer, area: Rect) {
        let label_info = self.label_info(area.height.saturating_sub(1));

        let bars_area = Rect {
            height: area.height.saturating_sub(label_info.height),
            ..area
        };

        let group_ticks = self.group_ticks(bars_area.width, bars_area.height);
        self.render_vertical_bars(bars_area, buf, &group_ticks);
        self.render_labels_and_values(area, buf, label_info, &group_ticks);
    }

    fn render_vertical_bars(&self, area: Rect, buf: &mut Buffer, group_ticks: &[Vec<u64>]) {
        // print all visible bars (without labels and values)
        let mut bar_x = area.left();
        for (ticks_vec, group) in group_ticks.iter().zip(&self.data) {
            for (ticks, bar) in ticks_vec.iter().zip(&group.bars) {
                let mut ticks = *ticks;
                for j in (0..area.height).rev() {
                    let symbol = match ticks {
                        0 => self.bar_set.empty,
                        1 => self.bar_set.one_eighth,
                        2 => self.bar_set.one_quarter,
                        3 => self.bar_set.three_eighths,
                        4 => self.bar_set.half,
                        5 => self.bar_set.five_eighths,
                        6 => self.bar_set.three_quarters,
                        7 => self.bar_set.seven_eighths,
                        _ => self.bar_set.full,
                    };

                    let bar_style = self.bar_style.patch(bar.style);

                    for x in 0..self.bar_width {
                        buf[(bar_x + x, area.top() + j)]
                            .set_symbol(symbol)
                            .set_style(bar_style);
                    }

                    ticks = ticks.saturating_sub(8);
                }
                bar_x = bar_x
                    .saturating_add(self.bar_gap)
                    .saturating_add(self.bar_width);
            }
            bar_x = bar_x.saturating_add(self.group_gap);
        }
    }

    /// get the maximum data value. the returned value is always greater equal 1
    fn maximum_data_value(&self) -> u64 {
        self.max
            .unwrap_or_else(|| {
                self.data
                    .iter()
                    .map(|group| group.max().unwrap_or_default())
                    .max()
                    .unwrap_or_default()
            })
            .max(1)
    }

    fn render_labels_and_values(
        &self,
        area: Rect,
        buf: &mut Buffer,
        label_info: LabelInfo,
        group_ticks: &[Vec<u64>],
    ) {
        // print labels and values in one go
        let mut bar_x = area.left();
        let bar_y = area.bottom() - label_info.height - 1;
        for (group, ticks_vec) in self.data.iter().zip(group_ticks) {
            if group.bars.is_empty() {
                continue;
            }
            // print group labels under the bars or the previous labels
            if label_info.group_label_visible {
                let bar_count = u16::try_from(ticks_vec.len()).unwrap_or(u16::MAX);
                let group_area = Rect {
                    x: bar_x,
                    y: area.bottom() - 1,
                    width: self.bars_width(bar_count),
                    height: 1,
                };
                group.render_label(buf, group_area, self.label_style);
            }

            // print the bar values and numbers
            for (bar, ticks) in group.bars.iter().zip(ticks_vec) {
                if label_info.bar_label_visible {
                    bar.render_label(buf, self.bar_width, bar_x, bar_y + 1, self.label_style);
                }

                bar.render_value(buf, self.bar_width, bar_x, bar_y, self.value_style, *ticks);

                bar_x = bar_x
                    .saturating_add(self.bar_gap)
                    .saturating_add(self.bar_width);
            }
            bar_x = bar_x.saturating_add(self.group_gap);
        }
    }

    /// The width of `bar_count` bars and the gaps between them, saturating at `u16::MAX`.
    const fn bars_width(&self, bar_count: u16) -> u16 {
        let gaps = bar_count.saturating_sub(1);
        bar_count
            .saturating_mul(self.bar_width)
            .saturating_add(gaps.saturating_mul(self.bar_gap))
    }
}

impl Widget for BarChart<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Widget::render(&self, area, buf);
    }
}

impl Widget for &BarChart<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        if area.is_empty() {
            return;
        }

        buf.set_style(area, self.style);

        self.block.as_ref().render(area, buf);
        let inner = self.block.inner_if_some(area);

        if inner.is_empty() || self.data.is_empty() || self.bar_width == 0 {
            return;
        }

        match self.direction {
            Direction::Horizontal => self.render_horizontal(buf, inner),
            Direction::Vertical => self.render_vertical(buf, inner),
        }
    }
}

impl Styled for BarChart<'_> {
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
    use alloc::format;

    use itertools::iproduct;
    use ratatui_core::layout::Alignment;
    use ratatui_core::style::{Color, Modifier, Stylize};
    use ratatui_core::text::Span;
    use rstest::rstest;

    use super::*;
    use crate::borders::BorderType;

    #[test]
    fn default() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 3));
        let widget = BarChart::default();
        widget.render(buffer.area, &mut buffer);
        assert_eq!(buffer, Buffer::with_lines(["          "; 3]));
    }

    #[test]
    fn horizontal_empty_barchart_does_not_panic() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 3));
        let widget = BarChart::horizontal(Vec::<Bar>::new());

        widget.render(buffer.area, &mut buffer);
    }

    #[test]
    fn constructors_ignore_empty_groups() {
        assert_eq!(BarChart::new(Vec::<Bar>::new()).data, Vec::new());
        assert_eq!(BarChart::horizontal(Vec::<Bar>::new()).data, Vec::new());

        let chart = BarChart::grouped([
            BarGroup::new(Vec::<Bar>::new()),
            BarGroup::new([Bar::new(1)]),
        ]);
        assert_eq!(chart.data, vec![BarGroup::new([Bar::new(1)])]);
    }

    #[test]
    fn data() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 3));
        let widget = BarChart::default().data(&[("foo", 1), ("bar", 2)]);
        widget.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "  █       ",
            "1 2       ",
            "f b       ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn block() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 5));
        let block = Block::bordered()
            .border_type(BorderType::Double)
            .title("Block");
        let widget = BarChart::default()
            .data(&[("foo", 1), ("bar", 2)])
            .block(block);
        widget.render(buffer.area, &mut buffer);
        let expected = Buffer::with_lines([
            "╔Block═══╗",
            "║  █     ║",
            "║1 2     ║",
            "║f b     ║",
            "╚════════╝",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn max() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 3));
        let without_max = BarChart::default().data(&[("foo", 1), ("bar", 2), ("baz", 100)]);
        without_max.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "    █     ",
            "    █     ",
            "f b b     ",
        ]);
        assert_eq!(buffer, expected);
        let with_max = BarChart::default()
            .data(&[("foo", 1), ("bar", 2), ("baz", 100)])
            .max(2);
        with_max.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "  █ █     ",
            "1 2 █     ",
            "f b b     ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn bar_style() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 3));
        let widget = BarChart::default()
            .data(&[("foo", 1), ("bar", 2)])
            .bar_style(Style::new().red());
        widget.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let mut expected = Buffer::with_lines([
            "  █       ",
            "1 2       ",
            "f b       ",
        ]);
        for (x, y) in iproduct!([0, 2], [0, 1]) {
            expected[(x, y)].set_fg(Color::Red);
        }
        assert_eq!(buffer, expected);
    }

    #[test]
    fn bar_width() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 3));
        let widget = BarChart::default()
            .data(&[("foo", 1), ("bar", 2)])
            .bar_width(3);
        widget.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "    ███   ",
            "█1█ █2█   ",
            "foo bar   ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn bar_gap() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 3));
        let widget = BarChart::default()
            .data(&[("foo", 1), ("bar", 2)])
            .bar_gap(2);
        widget.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "   █      ",
            "1  2      ",
            "f  b      ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn bar_set() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 3));
        let widget = BarChart::default()
            .data(&[("foo", 0), ("bar", 1), ("baz", 3)])
            .bar_set(symbols::bar::THREE_LEVELS);
        widget.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "    █     ",
            "  ▄ 3     ",
            "f b b     ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn bar_set_nine_levels() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 18, 3));
        let widget = BarChart::default()
            .data(&[
                ("a", 0),
                ("b", 1),
                ("c", 2),
                ("d", 3),
                ("e", 4),
                ("f", 5),
                ("g", 6),
                ("h", 7),
                ("i", 8),
            ])
            .bar_set(symbols::bar::NINE_LEVELS);
        widget.render(Rect::new(0, 1, 18, 2), &mut buffer);
        let expected = Buffer::with_lines([
            "                  ",
            "  ▁ ▂ ▃ ▄ ▅ ▆ ▇ 8 ",
            "a b c d e f g h i ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn value_style() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 3));
        let widget = BarChart::default()
            .data(&[("foo", 1), ("bar", 2)])
            .bar_width(3)
            .value_style(Style::new().red());
        widget.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let mut expected = Buffer::with_lines([
            "    ███   ",
            "█1█ █2█   ",
            "foo bar   ",
        ]);
        expected[(1, 1)].set_fg(Color::Red);
        expected[(5, 1)].set_fg(Color::Red);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn label_style() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 3));
        let widget = BarChart::default()
            .data(&[("foo", 1), ("bar", 2)])
            .label_style(Style::new().red());
        widget.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let mut expected = Buffer::with_lines([
            "  █       ",
            "1 2       ",
            "f b       ",
        ]);
        expected[(0, 2)].set_fg(Color::Red);
        expected[(2, 2)].set_fg(Color::Red);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn style() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 3));
        let widget = BarChart::default()
            .data(&[("foo", 1), ("bar", 2)])
            .style(Style::new().red());
        widget.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let mut expected = Buffer::with_lines([
            "  █       ",
            "1 2       ",
            "f b       ",
        ]);
        for (x, y) in iproduct!(0..10, 0..3) {
            expected[(x, y)].set_fg(Color::Red);
        }
        assert_eq!(buffer, expected);
    }

    #[test]
    fn can_be_stylized() {
        assert_eq!(
            BarChart::default().black().on_white().bold().style,
            Style::default()
                .fg(Color::Black)
                .bg(Color::White)
                .add_modifier(Modifier::BOLD)
        );
    }

    #[test]
    fn test_empty_group() {
        let chart = BarChart::default()
            .data(BarGroup::default().label("invisible"))
            .data(
                BarGroup::default()
                    .label("G")
                    .bars(&[Bar::default().value(1), Bar::default().value(2)]),
            );

        let mut buffer = Buffer::empty(Rect::new(0, 0, 3, 3));
        chart.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "  █",
            "1 2",
            "G  ",
        ]);
        assert_eq!(buffer, expected);
    }

    fn build_test_barchart<'a>() -> BarChart<'a> {
        BarChart::default()
            .data(BarGroup::default().label("G1").bars(&[
                Bar::default().value(2),
                Bar::default().value(3),
                Bar::default().value(4),
            ]))
            .data(BarGroup::default().label("G2").bars(&[
                Bar::default().value(3),
                Bar::default().value(4),
                Bar::default().value(5),
            ]))
            .group_gap(1)
            .direction(Direction::Horizontal)
            .bar_gap(0)
    }

    #[test]
    fn test_horizontal_bars() {
        let chart: BarChart<'_> = build_test_barchart();

        let mut buffer = Buffer::empty(Rect::new(0, 0, 5, 8));
        chart.render(buffer.area, &mut buffer);
        let expected = Buffer::with_lines([
            "2█   ",
            "3██  ",
            "4███ ",
            "G1   ",
            "3██  ",
            "4███ ",
            "5████",
            "G2   ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn test_horizontal_bars_no_space_for_group_label() {
        let chart: BarChart<'_> = build_test_barchart();

        let mut buffer = Buffer::empty(Rect::new(0, 0, 5, 7));
        chart.render(buffer.area, &mut buffer);
        let expected = Buffer::with_lines([
            "2█   ",
            "3██  ",
            "4███ ",
            "G1   ",
            "3██  ",
            "4███ ",
            "5████",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn test_horizontal_bars_no_space_for_all_bars() {
        let chart: BarChart<'_> = build_test_barchart();

        let mut buffer = Buffer::empty(Rect::new(0, 0, 5, 5));
        chart.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "2█   ",
            "3██  ",
            "4███ ",
            "G1   ",
            "3██  ",
        ]);
        assert_eq!(buffer, expected);
    }

    fn test_horizontal_bars_label_width_greater_than_bar(bar_color: Option<Color>) {
        let mut bar = Bar::default()
            .value(2)
            .text_value("label")
            .value_style(Style::default().red());

        if let Some(color) = bar_color {
            bar = bar.style(Style::default().fg(color));
        }

        let chart: BarChart<'_> = BarChart::default()
            .data(BarGroup::default().bars(&[bar, Bar::default().value(5)]))
            .direction(Direction::Horizontal)
            .bar_style(Style::default().yellow())
            .value_style(Style::default().italic())
            .bar_gap(0);

        let mut buffer = Buffer::empty(Rect::new(0, 0, 5, 2));
        chart.render(buffer.area, &mut buffer);

        let mut expected = Buffer::with_lines(["label", "5████"]);

        // first line has a yellow foreground. first cell contains italic "5"
        expected[(0, 1)].modifier.insert(Modifier::ITALIC);
        for x in 0..5 {
            expected[(x, 1)].set_fg(Color::Yellow);
        }

        let expected_color = bar_color.unwrap_or(Color::Yellow);

        // second line contains the word "label". Since the bar value is 2,
        // then the first 2 characters of "label" are italic red.
        // the rest is white (using the Bar's style).
        let cell = expected[(0, 0)].set_fg(Color::Red);
        cell.modifier.insert(Modifier::ITALIC);
        let cell = expected[(1, 0)].set_fg(Color::Red);
        cell.modifier.insert(Modifier::ITALIC);
        expected[(2, 0)].set_fg(expected_color);
        expected[(3, 0)].set_fg(expected_color);
        expected[(4, 0)].set_fg(expected_color);

        assert_eq!(buffer, expected);
    }

    #[test]
    fn test_horizontal_bars_label_width_greater_than_bar_without_style() {
        test_horizontal_bars_label_width_greater_than_bar(None);
    }

    #[test]
    fn test_horizontal_bars_label_width_greater_than_bar_with_style() {
        test_horizontal_bars_label_width_greater_than_bar(Some(Color::White));
    }

    /// Tests horizontal bars label are presents
    #[test]
    fn test_horizontal_label() {
        let chart = BarChart::default()
            .direction(Direction::Horizontal)
            .bar_gap(0)
            .data(&[("Jan", 10), ("Feb", 20), ("Mar", 5)]);

        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 3));
        chart.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "Jan 10█   ",
            "Feb 20████",
            "Mar 5     ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn test_group_label_style() {
        let chart: BarChart<'_> = BarChart::default()
            .data(
                BarGroup::default()
                    .label(Span::from("G1").red())
                    .bars(&[Bar::default().value(2)]),
            )
            .group_gap(1)
            .direction(Direction::Horizontal)
            .label_style(Style::default().bold().yellow());

        let mut buffer = Buffer::empty(Rect::new(0, 0, 5, 2));
        chart.render(buffer.area, &mut buffer);

        // G1 should have the bold red style
        // bold: because of BarChart::label_style
        // red: is included with the label itself
        let mut expected = Buffer::with_lines(["2████", "G1   "]);
        let cell = expected[(0, 1)].set_fg(Color::Red);
        cell.modifier.insert(Modifier::BOLD);
        let cell = expected[(1, 1)].set_fg(Color::Red);
        cell.modifier.insert(Modifier::BOLD);

        assert_eq!(buffer, expected);
    }

    #[test]
    fn test_group_label_center() {
        // test the centered group position when one bar is outside the group
        let group = BarGroup::from(&[("a", 1), ("b", 2), ("c", 3), ("c", 4)]);
        let chart = BarChart::default()
            .data(
                group
                    .clone()
                    .label(Line::from("G1").alignment(Alignment::Center)),
            )
            .data(group.label(Line::from("G2").alignment(Alignment::Center)));

        let mut buffer = Buffer::empty(Rect::new(0, 0, 13, 5));
        chart.render(buffer.area, &mut buffer);
        let expected = Buffer::with_lines([
            "    ▂ █     ▂",
            "  ▄ █ █   ▄ █",
            "▆ 2 3 4 ▆ 2 3",
            "a b c c a b c",
            "  G1     G2  ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn test_group_label_right() {
        let chart: BarChart<'_> = BarChart::default().data(
            BarGroup::default()
                .label(Line::from(Span::from("G")).alignment(Alignment::Right))
                .bars(&[Bar::default().value(2), Bar::default().value(5)]),
        );

        let mut buffer = Buffer::empty(Rect::new(0, 0, 3, 3));
        chart.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "  █",
            "▆ 5",
            "  G",
        ]);
        assert_eq!(buffer, expected);
    }

    /// A group label wider than its group is truncated to the group instead of overwriting
    /// the label of the next group.
    #[test]
    fn group_label_is_truncated_to_the_group_width() {
        let chart = BarChart::default()
            .data(
                BarGroup::default()
                    .label("long label")
                    .bars(&[Bar::default().value(1)]),
            )
            .data(
                BarGroup::default()
                    .label("B")
                    .bars(&[Bar::default().value(1)]),
            );

        let mut buffer = Buffer::empty(Rect::new(0, 0, 12, 4));
        chart.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "█ █         ",
            "█ █         ",
            "1 1         ",
            "l B         ",
        ]);
        assert_eq!(buffer, expected);
    }

    /// The bar label column is wider than this chart. Labels must be clipped to the chart
    /// area instead of being written past its right edge.
    #[test]
    fn horizontal_bar_labels_stay_within_a_narrow_area() {
        let area = Rect::new(5, 3, 2, 3);
        let buffer_area = Rect::new(0, 0, 12, 8);
        let mut buffer = Buffer::filled(buffer_area, ratatui_core::buffer::Cell::new("x"));
        let expected = buffer.clone();

        BarChart::default()
            .direction(Direction::Horizontal)
            .data(BarGroup::default().bars(&[Bar::with_label("wide", 3)]))
            .render(area, &mut buffer);

        assert_eq!(buffer[(5, 3)].symbol(), "w");
        assert_eq!(buffer[(6, 3)].symbol(), "i");

        for y in buffer_area.top()..buffer_area.bottom() {
            for x in buffer_area.left()..buffer_area.right() {
                if !area.contains((x, y).into()) {
                    assert_eq!(
                        buffer[(x, y)],
                        expected[(x, y)],
                        "cell ({x}, {y}) outside {area:?} was written"
                    );
                }
            }
        }
    }

    #[test]
    fn test_unicode_as_value() {
        let group = BarGroup::default().bars(&[
            Bar::default().value(123).label("B1").text_value("写"),
            Bar::default().value(321).label("B2").text_value("写"),
            Bar::default().value(333).label("B2").text_value("写"),
        ]);
        let chart = BarChart::default().data(group).bar_width(3).bar_gap(1);

        let mut buffer = Buffer::empty(Rect::new(0, 0, 11, 5));
        chart.render(buffer.area, &mut buffer);
        let expected = Buffer::with_lines([
            "    ▆▆▆ ███",
            "    ███ ███",
            "▃▃▃ ███ ███",
            "写█ 写█ 写█",
            "B1  B2  B2 ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn handles_zero_width() {
        // this test is to ensure that a BarChart with zero bar / gap width does not panic
        let chart = BarChart::default()
            .data(&[("A", 1)])
            .bar_width(0)
            .bar_gap(0);
        let mut buffer = Buffer::empty(Rect::new(0, 0, 0, 10));
        chart.render(buffer.area, &mut buffer);
        assert_eq!(buffer, Buffer::empty(Rect::new(0, 0, 0, 10)));
    }

    #[test]
    fn single_line() {
        let mut group: BarGroup = (&[
            ("a", 0),
            ("b", 1),
            ("c", 2),
            ("d", 3),
            ("e", 4),
            ("f", 5),
            ("g", 6),
            ("h", 7),
            ("i", 8),
        ])
            .into();
        group = group.label("Group");

        let chart = BarChart::default()
            .data(group)
            .bar_set(symbols::bar::NINE_LEVELS);

        let mut buffer = Buffer::empty(Rect::new(0, 0, 17, 1));
        chart.render(buffer.area, &mut buffer);
        assert_eq!(buffer, Buffer::with_lines(["  ▁ ▂ ▃ ▄ ▅ ▆ ▇ 8"]));
    }

    #[test]
    fn two_lines() {
        let mut group: BarGroup = (&[
            ("a", 0),
            ("b", 1),
            ("c", 2),
            ("d", 3),
            ("e", 4),
            ("f", 5),
            ("g", 6),
            ("h", 7),
            ("i", 8),
        ])
            .into();
        group = group.label("Group");

        let chart = BarChart::default()
            .data(group)
            .bar_set(symbols::bar::NINE_LEVELS);

        let mut buffer = Buffer::empty(Rect::new(0, 0, 17, 3));
        chart.render(Rect::new(0, 1, buffer.area.width, 2), &mut buffer);
        let expected = Buffer::with_lines([
            "                 ",
            "  ▁ ▂ ▃ ▄ ▅ ▆ ▇ 8",
            "a b c d e f g h i",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn three_lines() {
        let mut group: BarGroup = (&[
            ("a", 0),
            ("b", 1),
            ("c", 2),
            ("d", 3),
            ("e", 4),
            ("f", 5),
            ("g", 6),
            ("h", 7),
            ("i", 8),
        ])
            .into();
        group = group.label(Line::from("Group").alignment(Alignment::Center));

        let chart = BarChart::default()
            .data(group)
            .bar_set(symbols::bar::NINE_LEVELS);

        let mut buffer = Buffer::empty(Rect::new(0, 0, 17, 3));
        chart.render(buffer.area, &mut buffer);
        let expected = Buffer::with_lines([
            "  ▁ ▂ ▃ ▄ ▅ ▆ ▇ 8",
            "a b c d e f g h i",
            "      Group      ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn three_lines_double_width() {
        let mut group = BarGroup::from(&[
            ("a", 0),
            ("b", 1),
            ("c", 2),
            ("d", 3),
            ("e", 4),
            ("f", 5),
            ("g", 6),
            ("h", 7),
            ("i", 8),
        ]);
        group = group.label(Line::from("Group").alignment(Alignment::Center));

        let chart = BarChart::default()
            .data(group)
            .bar_width(2)
            .bar_set(symbols::bar::NINE_LEVELS);

        let mut buffer = Buffer::empty(Rect::new(0, 0, 26, 3));
        chart.render(buffer.area, &mut buffer);
        let expected = Buffer::with_lines([
            "   1▁ 2▂ 3▃ 4▄ 5▅ 6▆ 7▇ 8█",
            "a  b  c  d  e  f  g  h  i ",
            "          Group           ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn four_lines() {
        let mut group: BarGroup = (&[
            ("a", 0),
            ("b", 1),
            ("c", 2),
            ("d", 3),
            ("e", 4),
            ("f", 5),
            ("g", 6),
            ("h", 7),
            ("i", 8),
        ])
            .into();
        group = group.label(Line::from("Group").alignment(Alignment::Center));

        let chart = BarChart::default()
            .data(group)
            .bar_set(symbols::bar::NINE_LEVELS);

        let mut buffer = Buffer::empty(Rect::new(0, 0, 17, 4));
        chart.render(buffer.area, &mut buffer);
        let expected = Buffer::with_lines([
            "          ▂ ▄ ▆ █",
            "  ▂ ▄ ▆ 4 5 6 7 8",
            "a b c d e f g h i",
            "      Group      ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn two_lines_without_bar_labels() {
        let group = BarGroup::default()
            .label(Line::from("Group").alignment(Alignment::Center))
            .bars(&[
                Bar::default().value(0),
                Bar::default().value(1),
                Bar::default().value(2),
                Bar::default().value(3),
                Bar::default().value(4),
                Bar::default().value(5),
                Bar::default().value(6),
                Bar::default().value(7),
                Bar::default().value(8),
            ]);

        let chart = BarChart::default().data(group);

        let mut buffer = Buffer::empty(Rect::new(0, 0, 17, 3));
        chart.render(Rect::new(0, 1, buffer.area.width, 2), &mut buffer);
        let expected = Buffer::with_lines([
            "                 ",
            "  ▁ ▂ ▃ ▄ ▅ ▆ ▇ 8",
            "      Group      ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn one_lines_with_more_bars() {
        let bars: Vec<Bar> = (0..30).map(|i| Bar::default().value(i)).collect();

        let chart = BarChart::default().data(BarGroup::default().bars(&bars));

        let mut buffer = Buffer::empty(Rect::new(0, 0, 59, 1));
        chart.render(buffer.area, &mut buffer);
        let expected =
            Buffer::with_lines(["        ▁ ▁ ▁ ▁ ▂ ▂ ▂ ▃ ▃ ▃ ▃ ▄ ▄ ▄ ▄ ▅ ▅ ▅ ▆ ▆ ▆ ▆ ▇ ▇ ▇ █"]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn first_bar_of_the_group_is_half_outside_view() {
        let chart = BarChart::default()
            .data(&[("a", 1), ("b", 2)])
            .data(&[("a", 1), ("b", 2)])
            .bar_width(2);

        let mut buffer = Buffer::empty(Rect::new(0, 0, 7, 6));
        chart.render(buffer.area, &mut buffer);
        let expected = Buffer::with_lines([
            "   ██  ",
            "   ██  ",
            "▄▄ ██  ",
            "██ ██  ",
            "1█ 2█  ",
            "a  b   ",
        ]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn render_handles_u64_max_value() {
        let chart = BarChart::new([Bar::new(u64::MAX)]).max(u64::MAX);
        let mut buffer = Buffer::empty(Rect::new(0, 0, 5, 5));

        chart.render(buffer.area, &mut buffer);

        let expected = Buffer::with_lines(["█    "; 5]);
        assert_eq!(buffer, expected);
    }

    #[test]
    fn render_keeps_integer_precision_for_large_values() {
        let chart = BarChart::new([Bar::new(u64::MAX - 1)]).max(u64::MAX);
        let mut buffer = Buffer::empty(Rect::new(0, 0, 1, 1));

        chart.render(buffer.area, &mut buffer);

        assert_eq!(buffer, Buffer::with_lines(["▇"]));
    }

    #[test]
    fn test_barchart_new() {
        let bars = [Bar::with_label("Red", 1), Bar::with_label("Green", 2)];

        let chart = BarChart::new(bars.clone());
        assert_eq!(chart.data.len(), 1);
        assert_eq!(chart.data[0].bars, bars);

        let bars2 = [("Blue", 3)];

        let updated_chart = chart.data(&bars2);
        assert_eq!(updated_chart.data.len(), 2);
        assert_eq!(updated_chart.data[1].bars, [Bar::with_label("Blue", 3)]);
    }

    /// Regression test for issue <https://github.com/ratatui/ratatui/issues/1928>
    ///
    /// This test ensures that the `BarChart` doesn't panic when rendering text labels with
    /// multi-byte characters in the bar labels.
    #[test]
    fn regression_1928() {
        let text_value = "\u{202f}"; // Narrow No-Break Space
        let bars = [
            Bar::default().text_value(text_value).value(0),
            Bar::default().text_value(text_value).value(1),
            Bar::default().text_value(text_value).value(2),
            Bar::default().text_value(text_value).value(3),
            Bar::default().text_value(text_value).value(4),
        ];
        let chart = BarChart::default()
            .data(BarGroup::default().bars(&bars))
            .bar_gap(0)
            .direction(Direction::Horizontal);
        let mut buffer = Buffer::empty(Rect::new(0, 0, 4, 5));
        chart.render(buffer.area, &mut buffer);
        #[rustfmt::skip]
        let expected = Buffer::with_lines([
            "\u{202f}   ",
            "\u{202f}   ",
            "\u{202f}█  ",
            "\u{202f}██ ",
            "\u{202f}███",
        ]);
        assert_eq!(buffer, expected);
    }

    #[rstest]
    #[case::horizontal(Direction::Horizontal)]
    #[case::vertical(Direction::Vertical)]
    fn render_in_minimal_buffer(#[case] direction: Direction) {
        let chart = BarChart::default()
            .data(&[("A", 1), ("B", 2)])
            .bar_width(3)
            .bar_gap(1)
            .direction(direction);

        let mut buffer = Buffer::empty(Rect::new(0, 0, 1, 1));
        // This should not panic, even if the buffer is too small to render the chart.
        chart.render(buffer.area, &mut buffer);
        assert_eq!(buffer, Buffer::with_lines([" "]));
    }

    #[rstest]
    #[case::horizontal(Direction::Horizontal)]
    #[case::vertical(Direction::Vertical)]
    fn render_in_zero_size_buffer(#[case] direction: Direction) {
        let chart = BarChart::default()
            .data(&[("A", 1), ("B", 2)])
            .bar_width(3)
            .bar_gap(1)
            .direction(direction);

        let mut buffer = Buffer::empty(Rect::ZERO);
        // This should not panic, even if the buffer has zero size.
        chart.render(buffer.area, &mut buffer);
    }

    #[test]
    fn wide_value_label_centered_by_display_width() {
        // A double-width (CJK) value label must be centered by its display width,
        // not its byte length. "中文" is 4 columns wide, so in an 8-wide bar it
        // gets 2 columns of padding on each side. Centering by byte length (6)
        // would instead give only 1 column on the left.
        let mut buffer = Buffer::empty(Rect::new(0, 0, 8, 2));
        let widget = BarChart::default()
            .bar_width(8)
            .data(BarGroup::new([Bar::new(1).text_value("中文")]));
        widget.render(buffer.area, &mut buffer);
        assert_eq!(buffer, Buffer::with_lines(["████████", "██中文██"]));
    }

    /// Empty `text_value` skips value painting and leaves only the bar fill.
    #[test]
    fn horizontal_empty_text_value_skips_value_paint() {
        let chart = BarChart::default()
            .direction(Direction::Horizontal)
            .bar_gap(0)
            .data(BarGroup::default().bars(&[Bar::default().value(5).text_value("")]));
        let mut buffer = Buffer::empty(Rect::new(0, 0, 5, 1));
        chart.render(buffer.area, &mut buffer);
        assert_eq!(buffer, Buffer::with_lines(["█████"]));
    }

    /// Multi-byte single-width characters must be split by display width on
    /// horizontal bars, not by UTF-8 byte length.
    ///
    /// `"α"` is two bytes and one cell. With `bar_length == 3` the value
    /// `"ααααα"` must paint all five cells; the first three use `value_style`
    /// and the rest use the bar style. Splitting on byte indices leaves a
    /// filled-block cell in the middle and styles the overflow incorrectly.
    #[test]
    fn horizontal_multibyte_text_value_split_by_display_width() {
        let bar = Bar::default()
            .value(3)
            .text_value("ααααα")
            .value_style(Style::default().red());
        let chart = BarChart::default()
            .data(BarGroup::default().bars(&[bar, Bar::default().value(5)]))
            .direction(Direction::Horizontal)
            .bar_style(Style::default().yellow())
            .value_style(Style::default().italic())
            .bar_gap(0);

        let mut buffer = Buffer::empty(Rect::new(0, 0, 5, 2));
        chart.render(buffer.area, &mut buffer);

        let mut expected = Buffer::with_lines(["ααααα", "5████"]);
        for x in 0..3 {
            let cell = &mut expected[(x, 0)];
            cell.set_fg(Color::Red);
            cell.modifier.insert(Modifier::ITALIC);
        }
        for x in 3..5 {
            expected[(x, 0)].set_fg(Color::Yellow);
        }
        expected[(0, 1)].modifier.insert(Modifier::ITALIC);
        for x in 0..5 {
            expected[(x, 1)].set_fg(Color::Yellow);
        }
        assert_eq!(buffer, expected);
    }

    #[rstest]
    #[case::joined_emoji("👨‍👩‍👧‍👦", 2)]
    #[case::flag("🇹🇷", 2)]
    #[case::emoji_presentation("❤️", 2)]
    #[case::combining_mark("e\u{301}", 1)]
    #[case::halfwidth_kana("ｶﾞ", 2)]
    #[case::halfwidth_sound_mark("ﾞ", 1)]
    fn horizontal_text_value_preserves_graphemes(#[case] grapheme: &str, #[case] width: u16) {
        let bar = Bar::new(u64::from(width))
            .text_value(format!("{grapheme}x"))
            .value_style(Style::new().red());
        let chart = BarChart::new([bar])
            .max(u64::from(width + 1))
            .direction(Direction::Horizontal)
            .bar_style(Style::new().yellow());
        let mut buffer = Buffer::empty(Rect::new(0, 0, width + 1, 1));

        chart.render(buffer.area, &mut buffer);

        assert_eq!(buffer[(0, 0)].symbol(), grapheme);
        assert_eq!(buffer[(0, 0)].fg, Color::Red);
        assert_eq!(buffer[(width, 0)].symbol(), "x");
        assert_eq!(buffer[(width, 0)].fg, Color::Yellow);
    }

    #[rstest]
    #[case::empty_bar(0, Color::Yellow, Color::Yellow)]
    #[case::inside_wide_grapheme(1, Color::Yellow, Color::Yellow)]
    #[case::after_wide_grapheme(2, Color::Red, Color::Yellow)]
    #[case::full_bar(3, Color::Red, Color::Red)]
    fn horizontal_joined_emoji_at_style_boundary(
        #[case] value: u64,
        #[case] emoji_color: Color,
        #[case] suffix_color: Color,
    ) {
        let bar = Bar::new(value)
            .text_value("👨‍👩‍👧‍👦x")
            .value_style(Style::new().red());
        let chart = BarChart::new([bar])
            .max(3)
            .direction(Direction::Horizontal)
            .bar_style(Style::new().yellow());
        let mut buffer = Buffer::empty(Rect::new(2, 1, 3, 1));

        chart.render(buffer.area, &mut buffer);

        let mut expected = Buffer::with_lines(["👨‍👩‍👧‍👦x"]);
        expected[(0, 0)].set_fg(emoji_color);
        expected[(2, 0)].set_fg(suffix_color);
        expected.area = buffer.area;
        assert_eq!(buffer, expected);
    }

    #[rstest]
    #[case::control("a\nb")]
    #[case::carriage_return_line_feed("a\r\nb")]
    #[case::zero_width("\u{200b}ab")]
    fn horizontal_text_value_skips_nonprinting_graphemes(#[case] text: &str) {
        let bar = Bar::new(1).text_value(text).value_style(Style::new().red());
        let chart = BarChart::new([bar])
            .max(2)
            .direction(Direction::Horizontal)
            .bar_style(Style::new().yellow());
        let mut buffer = Buffer::empty(Rect::new(0, 0, 2, 1));

        chart.render(buffer.area, &mut buffer);

        let mut expected = Buffer::with_lines(["ab"]);
        expected[(0, 0)].set_fg(Color::Red);
        expected[(1, 0)].set_fg(Color::Yellow);
        assert_eq!(buffer, expected);
    }

    /// CJK text values are multi-byte and double-width. On a full-width bar the
    /// old byte-length split could subtract a larger byte count from
    /// `area.width`, overflowing in debug builds.
    #[test]
    fn horizontal_cjk_text_value_does_not_panic_when_longer_than_bar() {
        let chart = BarChart::default()
            .direction(Direction::Horizontal)
            .bar_gap(0)
            .data(
                BarGroup::default()
                    .bars(&[Bar::default().value(10).text_value("一二三四五六七八九十")]),
            );
        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 1));
        chart.render(buffer.area, &mut buffer);
        // First five CJK glyphs fill the 10-wide area (2 cells each); the rest
        // is truncated by the buffer width.
        assert_eq!(buffer, Buffer::with_lines(["一二三四五"]));
    }

    #[rstest]
    fn render_barchart_outside_buffer_is_noop(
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
        BarChart::default()
            .data(&[("one", 1)])
            .render(area, &mut buf);
        assert_eq!(buf, expected, "rendering into {area:?}");
    }

    #[test]
    fn render_barchart_clips_to_offset_buffer() {
        let area = Rect::new(10, 10, 30, 8);
        let mut buf = Buffer::empty(area);
        let mut expected = Buffer::empty(area);
        let widget = BarChart::default().data(&[("one", 1)]);
        (&widget).render(Rect::new(9, 9, 40, 10), &mut buf);
        (&widget).render(area, &mut expected);
        assert_eq!(buf, expected);
        assert_ne!(buf, Buffer::empty(area));
    }

    /// 32,769 bars at the default width and gap are 65,537 cells wide.
    #[test]
    fn vertical_chart_with_many_bars_does_not_overflow() {
        let bars: Vec<Bar> = (0..32_769).map(|_| Bar::new(1)).collect();
        let chart = BarChart::default().data(BarGroup::default().label("Group").bars(&bars));
        let mut buffer = Buffer::empty(Rect::new(0, 0, 20, 10));

        chart.render(buffer.area, &mut buffer);

        assert_eq!(buffer[(0, 0)].symbol(), "█");
    }

    /// 65,536 bars are more than a `u16` can count.
    #[test]
    fn horizontal_chart_with_u16_bar_count_does_not_overflow() {
        let bars: Vec<Bar> = (0..65_536).map(|_| Bar::new(1)).collect();
        let chart = BarChart::default()
            .direction(Direction::Horizontal)
            .data(BarGroup::default().bars(&bars));
        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 5));

        chart.render(buffer.area, &mut buffer);

        // The value text replaces the block on a one-cell bar. Seeing it means a bar was drawn.
        assert_eq!(buffer[(0, 0)].symbol(), "1");
    }

    /// A bar `u16::MAX` wide plus its gap is wider than a `u16`.
    #[test]
    fn wide_bar_does_not_overflow_group_width() {
        let chart = BarChart::default()
            .bar_width(u16::MAX)
            .data(BarGroup::default().bars(&[Bar::new(1)]));
        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 5));

        chart.render(buffer.area, &mut buffer);

        assert_eq!(buffer, Buffer::empty(buffer.area));
    }

    /// Zero-width bars with no gap take no space, so they never reach the partial-fit division.
    #[test]
    fn zero_width_bars_without_gap_do_not_divide_by_zero() {
        let chart = BarChart::default().bar_width(0).bar_gap(0).data(
            BarGroup::default()
                .label("G")
                .bars(&[Bar::new(1), Bar::new(2)]),
        );
        let mut buffer = Buffer::empty(Rect::new(0, 0, 3, 3));

        chart.render(buffer.area, &mut buffer);

        // The group label gets the bars' width, which is 0.
        assert_eq!(buffer, Buffer::with_lines(["   ", "   ", "   "]));
    }

    /// Moving past the last visible bar used to overflow the next bar's position.
    #[rstest]
    #[case::vertical_bar_gap(Direction::Vertical, u16::MAX, 0)]
    #[case::vertical_group_gap(Direction::Vertical, 1, u16::MAX)]
    #[case::horizontal_bar_gap(Direction::Horizontal, u16::MAX, 0)]
    #[case::horizontal_group_gap(Direction::Horizontal, 1, u16::MAX)]
    fn huge_gaps_do_not_overflow_bar_position(
        #[case] direction: Direction,
        #[case] bar_gap: u16,
        #[case] group_gap: u16,
    ) {
        let group = BarGroup::default().label("G").bars(&[Bar::new(1)]);
        let chart = BarChart::default()
            .direction(direction)
            .bar_gap(bar_gap)
            .group_gap(group_gap)
            .data(group.clone())
            .data(group);
        let mut buffer = Buffer::empty(Rect::new(0, 0, 3, 3));

        chart.render(buffer.area, &mut buffer);
    }

    /// With the largest gap, only the first bar can be visible, and only when it fits.
    #[rstest]
    #[case::vertical_fits(Direction::Vertical, 2, ["██ ", "██ ", "██ "])]
    #[case::vertical_fits_exactly(Direction::Vertical, 3, ["███", "███", "███"])]
    #[case::vertical_too_wide(Direction::Vertical, 4, ["   ", "   ", "   "])]
    #[case::horizontal_fits(Direction::Horizontal, 2, ["███", "███", "   "])]
    #[case::horizontal_fits_exactly(Direction::Horizontal, 3, ["███", "███", "███"])]
    #[case::horizontal_too_wide(Direction::Horizontal, 4, ["   ", "   ", "   "])]
    fn bar_with_largest_gap_is_visible_when_it_fits(
        #[case] direction: Direction,
        #[case] bar_width: u16,
        #[case] expected: [&str; 3],
    ) {
        let bar = Bar::new(1).text_value("");
        let chart = BarChart::new([bar.clone(), bar])
            .direction(direction)
            .bar_width(bar_width)
            .bar_gap(u16::MAX);
        let mut buffer = Buffer::empty(Rect::new(0, 0, 3, 3));

        chart.render(buffer.area, &mut buffer);

        assert_eq!(buffer, Buffer::with_lines(expected));
    }

    /// The label goes right below the bar, even when the gap after the bar passes `u16::MAX`.
    #[test]
    fn horizontal_group_label_is_below_bar_with_huge_gap() {
        let group = BarGroup::new([Bar::new(1).text_value("")]).label("G");
        let chart = BarChart::grouped([group])
            .direction(Direction::Horizontal)
            .bar_gap(u16::MAX)
            .group_gap(1);
        let mut buffer = Buffer::empty(Rect::new(0, 5, 3, 3));

        chart.render(buffer.area, &mut buffer);

        #[rustfmt::skip]
        let mut expected = Buffer::with_lines([
            "███",
            "G  ",
            "   ",
        ]);
        expected.area.y = 5;
        assert_eq!(buffer, expected);
    }

    /// A bar label 65,535 columns wide used to overflow the bars' x position.
    #[test]
    fn wide_bar_label_does_not_overflow_bars_area() {
        let label = "x".repeat(usize::from(u16::MAX));
        let chart = BarChart::default()
            .direction(Direction::Horizontal)
            .data(BarGroup::default().bars(&[Bar::new(1).label(label)]));
        let mut buffer = Buffer::empty(Rect::new(5, 0, 10, 3));

        chart.render(buffer.area, &mut buffer);
    }
}
