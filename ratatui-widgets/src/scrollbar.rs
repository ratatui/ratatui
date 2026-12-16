//! The [`Scrollbar`] widget is used to display a scrollbar alongside other widgets.
#![warn(clippy::pedantic)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::module_name_repetitions
)]

use core::iter;

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::style::Style;
use ratatui_core::symbols::scrollbar::{DOUBLE_HORIZONTAL, DOUBLE_VERTICAL, Set};
use ratatui_core::widgets::StatefulWidget;
use strum::{Display, EnumString};

/// A widget to display a scrollbar
///
/// The following components of the scrollbar are customizable in symbol and style. Note the
/// scrollbar is represented horizontally but it can also be set vertically (which is actually the
/// default).
///
/// ```text
/// <--▮------->
/// ^  ^   ^   ^
/// │  │   │   └ end
/// │  │   └──── track
/// │  └──────── thumb
/// └─────────── begin
/// ```
///
/// # Important
///
/// You must specify the [`ScrollbarState::content_length`] before rendering the `Scrollbar`, or
/// else the `Scrollbar` will render blank.
///
/// # Examples
///
/// ```rust
/// use ratatui::Frame;
/// use ratatui::layout::{Margin, Rect};
/// use ratatui::text::Line;
/// use ratatui::widgets::{
///     Block, Borders, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState, StatefulWidget,
/// };
///
/// # fn render_paragraph_with_scrollbar(frame: &mut Frame, area: Rect) {
/// let vertical_scroll = 0; // from app state
///
/// let items = vec![
///     Line::from("Item 1"),
///     Line::from("Item 2"),
///     Line::from("Item 3"),
/// ];
/// let paragraph = Paragraph::new(items.clone())
///     .scroll((vertical_scroll, 0))
///     .block(Block::new().borders(Borders::RIGHT)); // to show a background for the scrollbar
///
/// let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
///     .begin_symbol(Some("↑"))
///     .end_symbol(Some("↓"));
///
/// let mut scrollbar_state = ScrollbarState::new(items.len()).position(vertical_scroll);
///
/// let area = frame.area();
/// // Note we render the paragraph
/// frame.render_widget(paragraph, area);
/// // and the scrollbar, those are separate widgets
/// frame.render_stateful_widget(
///     scrollbar,
///     area.inner(Margin {
///         // using an inner vertical margin of 1 unit makes the scrollbar inside the block
///         vertical: 1,
///         horizontal: 0,
///     }),
///     &mut scrollbar_state,
/// );
/// # }
/// ```
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct Scrollbar<'a> {
    orientation: ScrollbarOrientation,
    thumb_style: Style,
    thumb_symbol: &'a str,
    track_style: Style,
    track_symbol: Option<&'a str>,
    begin_symbol: Option<&'a str>,
    begin_style: Style,
    end_symbol: Option<&'a str>,
    end_style: Style,
}

/// This is the position of the scrollbar around a given area.
///
/// ```plain
///           HorizontalTop
///             ┌───────┐
/// VerticalLeft│       │VerticalRight
///             └───────┘
///          HorizontalBottom
/// ```
#[derive(Debug, Default, Display, EnumString, Clone, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ScrollbarOrientation {
    /// Positions the scrollbar on the right, scrolling vertically
    #[default]
    VerticalRight,
    /// Positions the scrollbar on the left, scrolling vertically
    VerticalLeft,
    /// Positions the scrollbar on the bottom, scrolling horizontally
    HorizontalBottom,
    /// Positions the scrollbar on the top, scrolling horizontally
    HorizontalTop,
}

/// A struct representing the state of a Scrollbar widget.
///
/// # Important
///
/// It's essential to set the `content_length` field when using this struct. This field
/// represents the total length of the scrollable content. The default value is zero
/// which will result in the Scrollbar not rendering.
///
/// For example, in the following list, assume there are 4 bullet points:
///
/// - the `content_length` is 4
/// - the `position` is 0
/// - the `viewport_content_length` is 2
///
/// ```text
/// ┌───────────────┐
/// │1. this is a   █
/// │   single item █
/// │2. this is a   ║
/// │   second item ║
/// └───────────────┘
/// ```
///
/// Set [`ScrollbarState::viewport_content_length`] so that [`ScrollbarState::next`],
/// [`ScrollbarState::last`], and [`ScrollbarState::is_at_end`] use
/// `content_length.saturating_sub(viewport_content_length)` as the end position. When all the
/// content fits in the viewport, the end position is zero.
///
/// If `viewport_content_length` is left at its default of zero, rendering uses the scrollbar
/// area's width or height as the viewport length. The state helpers cannot infer that length,
/// so they use `content_length.saturating_sub(1)` as the end position instead.
#[derive(Debug, Default, Clone, Copy, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ScrollbarState {
    /// The total length of the scrollable content.
    content_length: usize,
    /// The current position within the scrollable content.
    position: usize,
    /// The length of content in current viewport.
    ///
    /// FIXME: this should be `Option<usize>`, but it will break serialization to change it.
    viewport_content_length: usize,
}

/// An enum representing a scrolling direction.
///
/// This is used with [`ScrollbarState::scroll`].
///
/// It is useful for example when you want to store in which direction to scroll.
#[derive(Debug, Default, Display, EnumString, Clone, Copy, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ScrollDirection {
    /// Forward scroll direction, usually corresponds to scrolling downwards or rightwards.
    #[default]
    Forward,
    /// Backward scroll direction, usually corresponds to scrolling upwards or leftwards.
    Backward,
}

impl Default for Scrollbar<'_> {
    fn default() -> Self {
        Self::new(ScrollbarOrientation::default())
    }
}

impl<'a> Scrollbar<'a> {
    /// Creates a new scrollbar with the given orientation.
    ///
    /// Most of the time you'll want [`ScrollbarOrientation::VerticalRight`] or
    /// [`ScrollbarOrientation::HorizontalBottom`]. See [`ScrollbarOrientation`] for more options.
    #[must_use = "creates the Scrollbar"]
    pub const fn new(orientation: ScrollbarOrientation) -> Self {
        let symbols = if orientation.is_vertical() {
            DOUBLE_VERTICAL
        } else {
            DOUBLE_HORIZONTAL
        };
        Self::new_with_symbols(orientation, &symbols)
    }

    /// Creates a new scrollbar with the given orientation and symbol set.
    #[must_use = "creates the Scrollbar"]
    const fn new_with_symbols(orientation: ScrollbarOrientation, symbols: &Set<'a>) -> Self {
        Self {
            orientation,
            thumb_symbol: symbols.thumb,
            thumb_style: Style::new(),
            track_symbol: Some(symbols.track),
            track_style: Style::new(),
            begin_symbol: Some(symbols.begin),
            begin_style: Style::new(),
            end_symbol: Some(symbols.end),
            end_style: Style::new(),
        }
    }

    /// Sets the position of the scrollbar.
    ///
    /// The orientation of the scrollbar is the position it will take around a [`Rect`]. See
    /// [`ScrollbarOrientation`] for more details.
    ///
    /// Resets the symbols to [`DOUBLE_VERTICAL`] or [`DOUBLE_HORIZONTAL`] based on orientation.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn orientation(mut self, orientation: ScrollbarOrientation) -> Self {
        self.orientation = orientation;
        let symbols = if self.orientation.is_vertical() {
            DOUBLE_VERTICAL
        } else {
            DOUBLE_HORIZONTAL
        };
        self.symbols(symbols)
    }

    /// Sets the orientation and symbols for the scrollbar from a [`Set`].
    ///
    /// This has the same effect as calling [`Scrollbar::orientation`] and then
    /// [`Scrollbar::symbols`]. See those for more details.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn orientation_and_symbol(
        mut self,
        orientation: ScrollbarOrientation,
        symbols: Set<'a>,
    ) -> Self {
        self.orientation = orientation;
        self.symbols(symbols)
    }

    /// Sets the symbol that represents the thumb of the scrollbar.
    ///
    /// The thumb is the handle representing the progression on the scrollbar. See [`Scrollbar`]
    /// for a visual example of what this represents.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn thumb_symbol(mut self, thumb_symbol: &'a str) -> Self {
        self.thumb_symbol = thumb_symbol;
        self
    }

    /// Sets the style on the scrollbar thumb.
    ///
    /// The thumb is the handle representing the progression on the scrollbar. See [`Scrollbar`]
    /// for a visual example of what this represents.
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// [`Color`]: ratatui_core::style::Color
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn thumb_style<S: Into<Style>>(mut self, thumb_style: S) -> Self {
        self.thumb_style = thumb_style.into();
        self
    }

    /// Sets the symbol that represents the track of the scrollbar.
    ///
    /// See [`Scrollbar`] for a visual example of what this represents.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn track_symbol(mut self, track_symbol: Option<&'a str>) -> Self {
        self.track_symbol = track_symbol;
        self
    }

    /// Sets the style that is used for the track of the scrollbar.
    ///
    /// See [`Scrollbar`] for a visual example of what this represents.
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// [`Color`]: ratatui_core::style::Color
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn track_style<S: Into<Style>>(mut self, track_style: S) -> Self {
        self.track_style = track_style.into();
        self
    }

    /// Sets the symbol that represents the beginning of the scrollbar.
    ///
    /// See [`Scrollbar`] for a visual example of what this represents.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn begin_symbol(mut self, begin_symbol: Option<&'a str>) -> Self {
        self.begin_symbol = begin_symbol;
        self
    }

    /// Sets the style that is used for the beginning of the scrollbar.
    ///
    /// See [`Scrollbar`] for a visual example of what this represents.
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// [`Color`]: ratatui_core::style::Color
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn begin_style<S: Into<Style>>(mut self, begin_style: S) -> Self {
        self.begin_style = begin_style.into();
        self
    }

    /// Sets the symbol that represents the end of the scrollbar.
    ///
    /// See [`Scrollbar`] for a visual example of what this represents.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn end_symbol(mut self, end_symbol: Option<&'a str>) -> Self {
        self.end_symbol = end_symbol;
        self
    }

    /// Sets the style that is used for the end of the scrollbar.
    ///
    /// See [`Scrollbar`] for a visual example of what this represents.
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// [`Color`]: ratatui_core::style::Color
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn end_style<S: Into<Style>>(mut self, end_style: S) -> Self {
        self.end_style = end_style.into();
        self
    }

    /// Sets the symbols used for the various parts of the scrollbar from a [`Set`].
    ///
    /// ```text
    /// <--▮------->
    /// ^  ^   ^   ^
    /// │  │   │   └ end
    /// │  │   └──── track
    /// │  └──────── thumb
    /// └─────────── begin
    /// ```
    ///
    /// Only sets `begin_symbol`, `end_symbol` and `track_symbol` if they already contain a value.
    /// If they were set to `None` explicitly, this function will respect that choice. Use their
    /// respective setters to change their value.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    #[expect(clippy::needless_pass_by_value)] // Breaking change
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn symbols(mut self, symbols: Set<'a>) -> Self {
        self.thumb_symbol = symbols.thumb;
        if self.track_symbol.is_some() {
            self.track_symbol = Some(symbols.track);
        }
        if self.begin_symbol.is_some() {
            self.begin_symbol = Some(symbols.begin);
        }
        if self.end_symbol.is_some() {
            self.end_symbol = Some(symbols.end);
        }
        self
    }

    /// Sets the style used for the various parts of the scrollbar from a [`Style`].
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// ```text
    /// <--▮------->
    /// ^  ^   ^   ^
    /// │  │   │   └ end
    /// │  │   └──── track
    /// │  └──────── thumb
    /// └─────────── begin
    /// ```
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// [`Color`]: ratatui_core::style::Color
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn style<S: Into<Style>>(mut self, style: S) -> Self {
        let style = style.into();
        self.track_style = style;
        self.thumb_style = style;
        self.begin_style = style;
        self.end_style = style;
        self
    }
}

impl ScrollbarState {
    /// Constructs a new [`ScrollbarState`] with the specified content length.
    ///
    /// `content_length` is the total number of element, that can be scrolled. See
    /// [`ScrollbarState`] for more details.
    #[must_use = "creates the ScrollbarState"]
    pub const fn new(content_length: usize) -> Self {
        Self {
            content_length,
            position: 0,
            viewport_content_length: 0,
        }
    }

    /// Sets the scroll position of the scrollbar.
    ///
    /// This represents the number of scrolled items.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn position(mut self, position: usize) -> Self {
        self.position = position;
        self
    }

    /// Sets the length of the scrollable content.
    ///
    /// This is the number of scrollable items. If items have a length of one, then this is the
    /// same as the number of scrollable cells.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn content_length(mut self, content_length: usize) -> Self {
        self.content_length = content_length;
        self
    }

    /// Sets the number of content items visible in the viewport.
    ///
    /// This determines the end position used by the scrolling helpers. A value of zero leaves
    /// the viewport length unspecified. See [`ScrollbarState`] for details.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn viewport_content_length(mut self, viewport_content_length: usize) -> Self {
        self.viewport_content_length = viewport_content_length;
        self
    }

    /// Decrements the scroll position by one, ensuring it doesn't go below zero.
    pub const fn prev(&mut self) {
        self.position = self.position.saturating_sub(1);
    }

    /// Increments the scroll position by one, ensuring it doesn't exceed the end position.
    ///
    /// The end position accounts for the configured [`Self::viewport_content_length`].
    pub fn next(&mut self) {
        self.position = self.position.saturating_add(1).min(self.max_position());
    }

    /// Sets the scroll position to the start of the scrollable content.
    pub const fn first(&mut self) {
        self.position = 0;
    }

    /// Sets the scroll position to the end of the scrollable content.
    ///
    /// The end position accounts for the configured [`Self::viewport_content_length`].
    pub const fn last(&mut self) {
        self.position = self.max_position();
    }

    /// Changes the scroll position based on the provided [`ScrollDirection`].
    pub fn scroll(&mut self, direction: ScrollDirection) {
        match direction {
            ScrollDirection::Forward => {
                self.next();
            }
            ScrollDirection::Backward => {
                self.prev();
            }
        }
    }

    /// Returns the current position within the scrollable content.
    #[must_use = "returns the current position within the scrollable content"]
    pub const fn get_position(&self) -> usize {
        self.position
    }

    /// Returns the current configured `content_length`.
    #[must_use]
    pub const fn get_content_length(&self) -> usize {
        self.content_length
    }

    /// Returns the current configured `viewport_content_length`.
    #[must_use]
    pub const fn get_viewport_content_length(&self) -> usize {
        self.viewport_content_length
    }

    /// Returns `true` if the scroll position is at the start of the scrollable content.
    ///
    /// # See also
    ///
    /// - [`ScrollbarState::is_at_end`] to check the opposite boundary.
    /// - [`ScrollbarState::first`] to scroll to the start of the scrollable content.
    #[must_use = "returns whether the scroll position is at the start of the scrollable content"]
    pub const fn is_at_start(&self) -> bool {
        self.position == 0
    }

    /// Returns `true` if the scroll position is at or beyond the end of the scrollable content.
    ///
    /// The end position accounts for the configured [`Self::viewport_content_length`].
    ///
    /// # See also
    ///
    /// - [`ScrollbarState::is_at_start`] to check the opposite boundary.
    /// - [`ScrollbarState::last`] to scroll to the end of the scrollable content.
    #[must_use = "returns whether the scroll position is at the end of the scrollable content"]
    pub const fn is_at_end(&self) -> bool {
        self.position >= self.max_position()
    }

    const fn max_position(&self) -> usize {
        let viewport_length = if self.viewport_content_length == 0 {
            // The state cannot infer the rendered area's size. Keep the existing boundary
            // unless the viewport length is explicitly configured.
            1
        } else {
            self.viewport_content_length
        };
        self.content_length.saturating_sub(viewport_length)
    }
}

impl StatefulWidget for Scrollbar<'_> {
    type State = ScrollbarState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let area = area.intersection(buf.area);
        if area.is_empty() {
            return;
        }

        if state.content_length == 0 || self.track_length_excluding_arrow_heads(area) == 0 {
            return;
        }

        if let Some(area) = self.scrollbar_area(area) {
            let areas = area.columns().flat_map(Rect::rows);
            let bar_symbols = self.bar_symbols(area, state);
            for (area, bar) in areas.zip(bar_symbols) {
                if let Some((symbol, style)) = bar {
                    buf.set_stringn(area.x, area.y, symbol, usize::from(area.width), style);
                }
            }
        }
    }
}

impl Scrollbar<'_> {
    /// Returns an iterator over the symbols and styles of the scrollbar.
    fn bar_symbols(
        &self,
        area: Rect,
        state: &ScrollbarState,
    ) -> impl Iterator<Item = Option<(&str, Style)>> {
        let (track_start_len, thumb_len, track_end_len) = self.part_lengths(area, state);

        let begin = self.begin_symbol.map(|s| Some((s, self.begin_style)));
        let track = Some(self.track_symbol.map(|s| (s, self.track_style)));
        let thumb = Some(Some((self.thumb_symbol, self.thumb_style)));
        let end = self.end_symbol.map(|s| Some((s, self.end_style)));

        // `<`
        iter::once(begin)
            // `<═══`
            .chain(iter::repeat_n(track, track_start_len))
            // `<═══█████`
            .chain(iter::repeat_n(thumb, thumb_len))
            // `<═══█████═══════`
            .chain(iter::repeat_n(track, track_end_len))
            // `<═══█████═══════>`
            .chain(iter::once(end))
            .flatten()
    }

    /// Returns the lengths of the parts of a scrollbar
    ///
    /// The scrollbar has 3 parts of note:
    /// - `<═══█████═══════>`: full scrollbar
    /// - ` ═══             `: track start
    /// - `    █████        `: thumb
    /// - `         ═══════ `: track end
    ///
    /// This method returns the length of the start, thumb, and end as a tuple.
    fn part_lengths(&self, area: Rect, state: &ScrollbarState) -> (usize, usize, usize) {
        // This returns `value * scale / total`, rounded to the nearest integer, but rounding
        // up instead of rounding down (as is the case for plain integer division).
        //
        // The arithmetic is performed in `u128`: for extreme state values (for example a
        // `viewport_content_length` of `usize::MAX`) the intermediate product and the rounding
        // offset do not fit in a `usize`, which panicked in debug builds and rendered a too
        // short thumb in release builds.
        #[inline]
        const fn rounded_ratio(value: usize, scale: usize, total: u128) -> usize {
            let numerator = value as u128 * scale as u128;
            ((numerator + total / 2) / total) as usize
        }

        let track_length = self.track_length_excluding_arrow_heads(area) as usize;

        if track_length == 0 {
            return (0, 0, 0);
        }

        let viewport_length = self.viewport_length(state, area);

        let max_position = state.content_length.saturating_sub(1);
        let start_position = state.position.clamp(0, max_position);
        let max_viewport_position = max_position as u128 + viewport_length as u128;

        if max_viewport_position == 0 {
            // just in case to prevent division by zero
            return (0, track_length, 0);
        }

        let thumb_length = rounded_ratio(viewport_length, track_length, max_viewport_position)
            .clamp(1, track_length);

        let thumb_travel = track_length.saturating_sub(thumb_length);

        // The furthest an application can scroll to is `content_length - viewport_length`:
        // scrolling any further would push content out of the viewport. The thumb therefore has
        // to travel over that range, not over `content_length - 1 + viewport_length`, otherwise
        // it stops short of the end of the track once the content is fully scrolled. See
        // issue #1681.
        let max_scroll_position = state.content_length.saturating_sub(viewport_length);
        let thumb_start = if max_scroll_position == 0 {
            // The content fits inside the viewport, so there is nothing to scroll and the
            // position carries no information. Keep the historical rendering in that case so
            // that non-scrollable content is unaffected.
            rounded_ratio(start_position, track_length, max_viewport_position)
        } else {
            rounded_ratio(
                start_position.min(max_scroll_position),
                thumb_travel,
                max_scroll_position as u128,
            )
        }
        // Clamp so the thumb always fits within the track (`thumb_start + thumb_length <=
        // track_length`). Clamping to `track_length - 1` instead let a large thumb overrun the
        // track at the end, pushing the end symbol out of the rendered area. See issue #2582.
        .clamp(0, thumb_travel);

        let track_end = track_length.saturating_sub(thumb_start + thumb_length);
        (thumb_start, thumb_length, track_end)
    }

    fn scrollbar_area(&self, area: Rect) -> Option<Rect> {
        match self.orientation {
            ScrollbarOrientation::VerticalLeft => area.columns().next(),
            ScrollbarOrientation::VerticalRight => area.columns().next_back(),
            ScrollbarOrientation::HorizontalTop => area.rows().next(),
            ScrollbarOrientation::HorizontalBottom => area.rows().next_back(),
        }
    }

    /// Calculates length of the track excluding the arrow heads
    ///
    /// ```plain
    ///        ┌────────── track_length
    ///  vvvvvvvvvvvvvvv
    /// <═══█████═══════>
    /// ```
    fn track_length_excluding_arrow_heads(&self, area: Rect) -> u16 {
        let start_len = u16::from(self.begin_symbol.is_some());
        let end_len = u16::from(self.end_symbol.is_some());
        let arrows_len = start_len + end_len;
        if self.orientation.is_vertical() {
            area.height.saturating_sub(arrows_len)
        } else {
            area.width.saturating_sub(arrows_len)
        }
    }

    const fn viewport_length(&self, state: &ScrollbarState, area: Rect) -> usize {
        if state.viewport_content_length != 0 {
            state.viewport_content_length
        } else if self.orientation.is_vertical() {
            area.height as usize
        } else {
            area.width as usize
        }
    }
}

impl ScrollbarOrientation {
    /// Returns `true` if the scrollbar is vertical.
    #[must_use = "returns the requested kind of the scrollbar"]
    pub const fn is_vertical(&self) -> bool {
        matches!(self, Self::VerticalRight | Self::VerticalLeft)
    }

    /// Returns `true` if the scrollbar is horizontal.
    #[must_use = "returns the requested kind of the scrollbar"]
    pub const fn is_horizontal(&self) -> bool {
        matches!(self, Self::HorizontalBottom | Self::HorizontalTop)
    }
}

#[cfg(test)]
mod tests {
    use alloc::format;
    use alloc::string::ToString;
    use core::str::FromStr;

    use ratatui_core::text::Text;
    use ratatui_core::widgets::Widget;
    use rstest::{fixture, rstest};
    use strum::ParseError;
    use unicode_width::UnicodeWidthStr;

    use super::*;

    #[test]
    fn scroll_direction_to_string() {
        assert_eq!(ScrollDirection::Forward.to_string(), "Forward");
        assert_eq!(ScrollDirection::Backward.to_string(), "Backward");
    }

    #[test]
    fn scroll_direction_from_str() {
        assert_eq!("Forward".parse(), Ok(ScrollDirection::Forward));
        assert_eq!("Backward".parse(), Ok(ScrollDirection::Backward));
        assert_eq!(
            ScrollDirection::from_str(""),
            Err(ParseError::VariantNotFound)
        );
    }

    #[test]
    fn scrollbar_orientation_to_string() {
        use ScrollbarOrientation::*;
        assert_eq!(VerticalRight.to_string(), "VerticalRight");
        assert_eq!(VerticalLeft.to_string(), "VerticalLeft");
        assert_eq!(HorizontalBottom.to_string(), "HorizontalBottom");
        assert_eq!(HorizontalTop.to_string(), "HorizontalTop");
    }

    #[test]
    fn scrollbar_orientation_from_str() {
        use ScrollbarOrientation::*;
        assert_eq!("VerticalRight".parse(), Ok(VerticalRight));
        assert_eq!("VerticalLeft".parse(), Ok(VerticalLeft));
        assert_eq!("HorizontalBottom".parse(), Ok(HorizontalBottom));
        assert_eq!("HorizontalTop".parse(), Ok(HorizontalTop));
        assert_eq!(
            ScrollbarOrientation::from_str(""),
            Err(ParseError::VariantNotFound)
        );
    }

    #[rstest]
    #[case::start(0, true, false)]
    #[case::middle(1, false, false)]
    #[case::end(2, false, true)]
    #[case::past_end(5, false, true)]
    fn scrollbar_state_is_at_start_and_end(
        #[case] position: usize,
        #[case] expected_at_start: bool,
        #[case] expected_at_end: bool,
    ) {
        let state = ScrollbarState::new(3).position(position);
        assert_eq!(state.is_at_start(), expected_at_start);
        assert_eq!(state.is_at_end(), expected_at_end);
    }

    #[test]
    fn scrollbar_state_is_at_start_and_end_with_empty_content() {
        let state = ScrollbarState::new(0);
        assert!(state.is_at_start());
        assert!(state.is_at_end());
    }

    #[rstest]
    #[case::shorter_content(3)]
    #[case::empty_content(0)]
    fn scrollbar_state_remains_at_end_after_content_shrinks(#[case] content_length: usize) {
        let state = ScrollbarState::new(6).position(5);
        assert!(state.is_at_end());

        let state = state.content_length(content_length);
        assert_eq!(state.get_position(), 5);
        assert!(!state.is_at_start());
        assert!(state.is_at_end());
    }

    #[test]
    fn scrollbar_state_is_at_end_after_first_and_last() {
        let mut state = ScrollbarState::new(5).position(2);

        state.last();
        assert!(state.is_at_end());
        assert!(!state.is_at_start());

        state.first();
        assert!(state.is_at_start());
        assert!(!state.is_at_end());
    }

    #[test]
    fn scrollbar_state_getters() {
        let state = ScrollbarState::new(10)
            .position(4)
            .viewport_content_length(2);

        assert_eq!(state.get_content_length(), 10);
        assert_eq!(state.get_position(), 4);
        assert_eq!(state.get_viewport_content_length(), 2);
    }

    #[rstest]
    #[case::before_end(77, false)]
    #[case::at_end(78, true)]
    #[case::past_end(99, true)]
    fn scrollbar_state_is_at_end_with_viewport(
        #[case] position: usize,
        #[case] expected_at_end: bool,
    ) {
        let state = ScrollbarState::new(100)
            .viewport_content_length(22)
            .position(position);

        assert_eq!(state.is_at_end(), expected_at_end);
    }

    #[rstest]
    #[case::viewport_unset(100, 0, 99)]
    #[case::viewport_of_one(100, 1, 99)]
    #[case::scrollable_content(100, 22, 78)]
    #[case::content_fits_viewport(22, 22, 0)]
    #[case::content_shorter_than_viewport(10, 22, 0)]
    #[case::empty_content(0, 22, 0)]
    #[case::empty_content_with_viewport_unset(0, 0, 0)]
    #[case::maximum_viewport(100, usize::MAX, 0)]
    fn scrollbar_state_scrolling_stops_at_end_of_viewport(
        #[case] content_length: usize,
        #[case] viewport_content_length: usize,
        #[case] expected_position: usize,
    ) {
        let mut state = ScrollbarState::new(content_length)
            .viewport_content_length(viewport_content_length)
            .position(expected_position.saturating_sub(1));

        state.next();
        assert_eq!(state.get_position(), expected_position);
        assert!(state.is_at_end());

        state.next();
        assert_eq!(state.get_position(), expected_position);

        state = state.position(usize::MAX);
        state.next();
        assert_eq!(state.get_position(), expected_position);

        state.first();
        state.last();
        assert_eq!(state.get_position(), expected_position);
        assert!(state.is_at_end());
    }

    #[rstest]
    fn scrollbar_state_helpers_follow_rendered_viewport_boundary(scrollbar_no_arrows: Scrollbar) {
        let mut state = ScrollbarState::new(10).viewport_content_length(2);
        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 1));

        state.last();
        scrollbar_no_arrows
            .clone()
            .render(buffer.area, &mut buffer, &mut state);
        assert_eq!(state.get_position(), 8);
        assert!(state.is_at_end());
        assert_eq!(buffer, Buffer::with_lines(["--------##"]));

        state.scroll(ScrollDirection::Backward);
        scrollbar_no_arrows
            .clone()
            .render(buffer.area, &mut buffer, &mut state);
        assert_eq!(state.get_position(), 7);
        assert!(!state.is_at_end());
        assert_eq!(buffer, Buffer::with_lines(["-------##-"]));

        state.scroll(ScrollDirection::Forward);
        state.scroll(ScrollDirection::Forward);
        scrollbar_no_arrows.render(buffer.area, &mut buffer, &mut state);
        assert_eq!(state.get_position(), 8);
        assert!(state.is_at_end());
        assert_eq!(buffer, Buffer::with_lines(["--------##"]));
    }

    #[fixture]
    fn scrollbar_no_arrows() -> Scrollbar<'static> {
        Scrollbar::new(ScrollbarOrientation::HorizontalTop)
            .begin_symbol(None)
            .end_symbol(None)
            .track_symbol(Some("-"))
            .thumb_symbol("#")
    }

    #[rstest]
    #[case::area_2_position_0("#-", 0, 2)]
    #[case::area_2_position_1("-#", 1, 2)]
    fn render_scrollbar_simplest(
        #[case] expected: &str,
        #[case] position: usize,
        #[case] content_length: usize,
        scrollbar_no_arrows: Scrollbar,
    ) {
        let mut buffer = Buffer::empty(Rect::new(0, 0, expected.width() as u16, 1));
        let mut state = ScrollbarState::new(content_length).position(position);
        scrollbar_no_arrows.render(buffer.area, &mut buffer, &mut state);
        assert_eq!(buffer, Buffer::with_lines([expected]));
    }

    #[rstest]
    #[case::position_0("#####-----", 0, 10)]
    #[case::position_1("-#####----", 1, 10)]
    #[case::position_2("-#####----", 2, 10)]
    #[case::position_3("--#####---", 3, 10)]
    #[case::position_4("--#####---", 4, 10)]
    #[case::position_5("---#####--", 5, 10)]
    #[case::position_6("---#####--", 6, 10)]
    #[case::position_7("----#####-", 7, 10)]
    #[case::position_8("----#####-", 8, 10)]
    #[case::position_9("-----#####", 9, 10)]
    fn render_scrollbar_simple(
        #[case] expected: &str,
        #[case] position: usize,
        #[case] content_length: usize,
        scrollbar_no_arrows: Scrollbar,
    ) {
        let mut buffer = Buffer::empty(Rect::new(0, 0, expected.width() as u16, 1));
        let mut state = ScrollbarState::new(content_length).position(position);
        scrollbar_no_arrows.render(buffer.area, &mut buffer, &mut state);
        assert_eq!(buffer, Buffer::with_lines([expected]));
    }

    #[rstest]
    #[case::position_0("          ", 0, 0)]
    fn render_scrollbar_nobar(
        #[case] expected: &str,
        #[case] position: usize,
        #[case] content_length: usize,
        scrollbar_no_arrows: Scrollbar,
    ) {
        let size = expected.width();
        let mut buffer = Buffer::empty(Rect::new(0, 0, size as u16, 1));
        let mut state = ScrollbarState::new(content_length).position(position);
        scrollbar_no_arrows.render(buffer.area, &mut buffer, &mut state);
        assert_eq!(buffer, Buffer::with_lines([expected]));
    }

    #[rstest]
    #[case::fullbar_position_0("##########", 0, 1)]
    #[case::almost_fullbar_position_0("#########-", 0, 2)]
    #[case::almost_fullbar_position_1("-#########", 1, 2)]
    fn render_scrollbar_fullbar(
        #[case] expected: &str,
        #[case] position: usize,
        #[case] content_length: usize,
        scrollbar_no_arrows: Scrollbar,
    ) {
        let size = expected.width();
        let mut buffer = Buffer::empty(Rect::new(0, 0, size as u16, 1));
        let mut state = ScrollbarState::new(content_length).position(position);
        scrollbar_no_arrows.render(buffer.area, &mut buffer, &mut state);
        assert_eq!(buffer, Buffer::with_lines([expected]));
    }

    #[rstest]
    #[case::position_0("#########-", 0, 2)]
    #[case::position_1("-#########", 1, 2)]
    fn render_scrollbar_almost_fullbar(
        #[case] expected: &str,
        #[case] position: usize,
        #[case] content_length: usize,
        scrollbar_no_arrows: Scrollbar,
    ) {
        let size = expected.width();
        let mut buffer = Buffer::empty(Rect::new(0, 0, size as u16, 1));
        let mut state = ScrollbarState::new(content_length).position(position);
        scrollbar_no_arrows.render(buffer.area, &mut buffer, &mut state);
        assert_eq!(buffer, Buffer::with_lines([expected]));
    }

    #[rstest]
    #[case::position_0("█████═════", 0, 10)]
    #[case::position_1("═█████════", 1, 10)]
    #[case::position_2("═█████════", 2, 10)]
    #[case::position_3("══█████═══", 3, 10)]
    #[case::position_4("══█████═══", 4, 10)]
    #[case::position_5("═══█████══", 5, 10)]
    #[case::position_6("═══█████══", 6, 10)]
    #[case::position_7("════█████═", 7, 10)]
    #[case::position_8("════█████═", 8, 10)]
    #[case::position_9("═════█████", 9, 10)]
    #[case::position_out_of_bounds("═════█████", 100, 10)]
    fn render_scrollbar_without_symbols(
        #[case] expected: &str,
        #[case] position: usize,
        #[case] content_length: usize,
    ) {
        let size = expected.width() as u16;
        let mut buffer = Buffer::empty(Rect::new(0, 0, size, 1));
        let mut state = ScrollbarState::new(content_length).position(position);
        Scrollbar::new(ScrollbarOrientation::HorizontalBottom)
            .begin_symbol(None)
            .end_symbol(None)
            .render(buffer.area, &mut buffer, &mut state);
        assert_eq!(buffer, Buffer::with_lines([expected]));
    }

    #[rstest]
    #[case::position_0("█████     ", 0, 10)]
    #[case::position_1(" █████    ", 1, 10)]
    #[case::position_2(" █████    ", 2, 10)]
    #[case::position_3("  █████   ", 3, 10)]
    #[case::position_4("  █████   ", 4, 10)]
    #[case::position_5("   █████  ", 5, 10)]
    #[case::position_6("   █████  ", 6, 10)]
    #[case::position_7("    █████ ", 7, 10)]
    #[case::position_8("    █████ ", 8, 10)]
    #[case::position_9("     █████", 9, 10)]
    #[case::position_out_of_bounds("     █████", 100, 10)]
    fn render_scrollbar_without_track_symbols(
        #[case] expected: &str,
        #[case] position: usize,
        #[case] content_length: usize,
    ) {
        let size = expected.width() as u16;
        let mut buffer = Buffer::empty(Rect::new(0, 0, size, 1));
        let mut state = ScrollbarState::new(content_length).position(position);
        Scrollbar::new(ScrollbarOrientation::HorizontalBottom)
            .track_symbol(None)
            .begin_symbol(None)
            .end_symbol(None)
            .render(buffer.area, &mut buffer, &mut state);
        assert_eq!(buffer, Buffer::with_lines([expected]));
    }

    #[rstest]
    #[case::position_0("█████-----", 0, 10)]
    #[case::position_1("-█████----", 1, 10)]
    #[case::position_2("-█████----", 2, 10)]
    #[case::position_3("--█████---", 3, 10)]
    #[case::position_4("--█████---", 4, 10)]
    #[case::position_5("---█████--", 5, 10)]
    #[case::position_6("---█████--", 6, 10)]
    #[case::position_7("----█████-", 7, 10)]
    #[case::position_8("----█████-", 8, 10)]
    #[case::position_9("-----█████", 9, 10)]
    #[case::position_out_of_bounds("-----█████", 100, 10)]
    fn render_scrollbar_without_track_symbols_over_content(
        #[case] expected: &str,
        #[case] position: usize,
        #[case] content_length: usize,
    ) {
        let size = expected.width() as u16;
        let mut buffer = Buffer::empty(Rect::new(0, 0, size, 1));
        let width = buffer.area.width as usize;
        let s = "";
        Text::from(format!("{s:-^width$}")).render(buffer.area, &mut buffer);
        let mut state = ScrollbarState::new(content_length).position(position);
        Scrollbar::new(ScrollbarOrientation::HorizontalBottom)
            .track_symbol(None)
            .begin_symbol(None)
            .end_symbol(None)
            .render(buffer.area, &mut buffer, &mut state);
        assert_eq!(buffer, Buffer::with_lines([expected]));
    }

    #[rstest]
    #[case::position_0("<####---->", 0, 10)]
    #[case::position_1("<####---->", 1, 10)]
    #[case::position_2("<-####--->", 2, 10)]
    #[case::position_3("<-####--->", 3, 10)]
    #[case::position_4("<--####-->", 4, 10)]
    #[case::position_5("<--####-->", 5, 10)]
    #[case::position_6("<---####->", 6, 10)]
    #[case::position_7("<---####->", 7, 10)]
    #[case::position_8("<---####->", 8, 10)]
    #[case::position_9("<----####>", 9, 10)]
    #[case::position_one_out_of_bounds("<----####>", 10, 10)]
    #[case::position_few_out_of_bounds("<----####>", 15, 10)]
    #[case::position_very_many_out_of_bounds("<----####>", 500, 10)]
    fn render_scrollbar_with_symbols(
        #[case] expected: &str,
        #[case] position: usize,
        #[case] content_length: usize,
    ) {
        let size = expected.width() as u16;
        let mut buffer = Buffer::empty(Rect::new(0, 0, size, 1));
        let mut state = ScrollbarState::new(content_length).position(position);
        Scrollbar::new(ScrollbarOrientation::HorizontalTop)
            .begin_symbol(Some("<"))
            .end_symbol(Some(">"))
            .track_symbol(Some("-"))
            .thumb_symbol("#")
            .render(buffer.area, &mut buffer, &mut state);
        assert_eq!(buffer, Buffer::with_lines([expected]));
    }

    #[rstest]
    #[case::position_0("█████═════", 0, 10)]
    #[case::position_1("═█████════", 1, 10)]
    #[case::position_2("═█████════", 2, 10)]
    #[case::position_3("══█████═══", 3, 10)]
    #[case::position_4("══█████═══", 4, 10)]
    #[case::position_5("═══█████══", 5, 10)]
    #[case::position_6("═══█████══", 6, 10)]
    #[case::position_7("════█████═", 7, 10)]
    #[case::position_8("════█████═", 8, 10)]
    #[case::position_9("═════█████", 9, 10)]
    #[case::position_out_of_bounds("═════█████", 100, 10)]
    fn render_scrollbar_horizontal_bottom(
        #[case] expected: &str,
        #[case] position: usize,
        #[case] content_length: usize,
    ) {
        let size = expected.width() as u16;
        let mut buffer = Buffer::empty(Rect::new(0, 0, size, 2));
        let mut state = ScrollbarState::new(content_length).position(position);
        Scrollbar::new(ScrollbarOrientation::HorizontalBottom)
            .begin_symbol(None)
            .end_symbol(None)
            .render(buffer.area, &mut buffer, &mut state);
        let empty_string = " ".repeat(size as usize);
        assert_eq!(buffer, Buffer::with_lines([&empty_string, expected]));
    }

    #[rstest]
    #[case::position_0("█████═════", 0, 10)]
    #[case::position_1("═█████════", 1, 10)]
    #[case::position_2("═█████════", 2, 10)]
    #[case::position_3("══█████═══", 3, 10)]
    #[case::position_4("══█████═══", 4, 10)]
    #[case::position_5("═══█████══", 5, 10)]
    #[case::position_6("═══█████══", 6, 10)]
    #[case::position_7("════█████═", 7, 10)]
    #[case::position_8("════█████═", 8, 10)]
    #[case::position_9("═════█████", 9, 10)]
    #[case::position_out_of_bounds("═════█████", 100, 10)]
    fn render_scrollbar_horizontal_top(
        #[case] expected: &str,
        #[case] position: usize,
        #[case] content_length: usize,
    ) {
        let size = expected.width() as u16;
        let mut buffer = Buffer::empty(Rect::new(0, 0, size, 2));
        let mut state = ScrollbarState::new(content_length).position(position);
        Scrollbar::new(ScrollbarOrientation::HorizontalTop)
            .begin_symbol(None)
            .end_symbol(None)
            .render(buffer.area, &mut buffer, &mut state);
        let empty_string = " ".repeat(size as usize);
        assert_eq!(buffer, Buffer::with_lines([expected, &empty_string]));
    }

    #[rstest]
    #[case::position_0("<####---->", 0, 10)]
    #[case::position_1("<####---->", 1, 10)]
    #[case::position_2("<-####--->", 2, 10)]
    #[case::position_3("<-####--->", 3, 10)]
    #[case::position_4("<--####-->", 4, 10)]
    #[case::position_5("<--####-->", 5, 10)]
    #[case::position_6("<---####->", 6, 10)]
    #[case::position_7("<---####->", 7, 10)]
    #[case::position_8("<---####->", 8, 10)]
    #[case::position_9("<----####>", 9, 10)]
    #[case::position_one_out_of_bounds("<----####>", 10, 10)]
    #[case::position_few_out_of_bounds("<----####>", 15, 10)]
    #[case::position_very_many_out_of_bounds("<----####>", 500, 10)]
    fn render_scrollbar_vertical_left(
        #[case] expected: &str,
        #[case] position: usize,
        #[case] content_length: usize,
    ) {
        let size = expected.width() as u16;
        let mut buffer = Buffer::empty(Rect::new(0, 0, 5, size));
        let mut state = ScrollbarState::new(content_length).position(position);
        Scrollbar::new(ScrollbarOrientation::VerticalLeft)
            .begin_symbol(Some("<"))
            .end_symbol(Some(">"))
            .track_symbol(Some("-"))
            .thumb_symbol("#")
            .render(buffer.area, &mut buffer, &mut state);
        let bar = expected.chars().map(|c| format!("{c}    "));
        assert_eq!(buffer, Buffer::with_lines(bar));
    }

    #[rstest]
    #[case::position_0("<####---->", 0, 10)]
    #[case::position_1("<####---->", 1, 10)]
    #[case::position_2("<-####--->", 2, 10)]
    #[case::position_3("<-####--->", 3, 10)]
    #[case::position_4("<--####-->", 4, 10)]
    #[case::position_5("<--####-->", 5, 10)]
    #[case::position_6("<---####->", 6, 10)]
    #[case::position_7("<---####->", 7, 10)]
    #[case::position_8("<---####->", 8, 10)]
    #[case::position_9("<----####>", 9, 10)]
    #[case::position_one_out_of_bounds("<----####>", 10, 10)]
    #[case::position_few_out_of_bounds("<----####>", 15, 10)]
    #[case::position_very_many_out_of_bounds("<----####>", 500, 10)]
    fn render_scrollbar_vertical_right(
        #[case] expected: &str,
        #[case] position: usize,
        #[case] content_length: usize,
    ) {
        let size = expected.width() as u16;
        let mut buffer = Buffer::empty(Rect::new(0, 0, 5, size));
        let mut state = ScrollbarState::new(content_length).position(position);
        Scrollbar::new(ScrollbarOrientation::VerticalRight)
            .begin_symbol(Some("<"))
            .end_symbol(Some(">"))
            .track_symbol(Some("-"))
            .thumb_symbol("#")
            .render(buffer.area, &mut buffer, &mut state);
        let bar = expected.chars().map(|c| format!("    {c}"));
        assert_eq!(buffer, Buffer::with_lines(bar));
    }

    #[rstest]
    // The expectations below assume the historical normalization, which placed the thumb at
    // `position * track_length / (content_length - 1 + viewport)`. As of the fix for #1681 the
    // thumb travels over `content_length - viewport` instead, so it tracks the scroll position
    // more accurately: 6/8, 7/8 and 8/8 of the way through the content now map to 6/8, 7/8 and
    // 8/8 of the way along the track.
    #[case::position_0("##--------", 0, 10)]
    #[case::position_1("-##-------", 1, 10)]
    #[case::position_2("--##------", 2, 10)]
    #[case::position_3("---##-----", 3, 10)]
    #[case::position_4("----##----", 4, 10)]
    #[case::position_5("-----##---", 5, 10)]
    #[case::position_6("------##--", 6, 10)]
    #[case::position_7("-------##-", 7, 10)]
    #[case::position_8("--------##", 8, 10)]
    #[case::position_9("--------##", 9, 10)]
    #[case::position_one_out_of_bounds("--------##", 10, 10)]
    fn custom_viewport_length(
        #[case] expected: &str,
        #[case] position: usize,
        #[case] content_length: usize,
        scrollbar_no_arrows: Scrollbar,
    ) {
        let size = expected.width() as u16;
        let mut buffer = Buffer::empty(Rect::new(0, 0, size, 1));
        let mut state = ScrollbarState::new(content_length)
            .position(position)
            .viewport_content_length(2);
        scrollbar_no_arrows.render(buffer.area, &mut buffer, &mut state);
        assert_eq!(buffer, Buffer::with_lines([expected]));
    }

    /// Fixes <https://github.com/ratatui/ratatui/pull/959> which was a bug that would not
    /// render a thumb when the viewport was very small in comparison to the content length.
    ///
    /// The expectations assume the fix for #1681: the thumb travels over
    /// `content_length - viewport`, so 60/98 and 80/98 of the way through the content map to
    /// 2/4 and 3/4 of the way along the track.
    #[rstest]
    #[case::position_0("#----", 0, 100)]
    #[case::position_10("#----", 10, 100)]
    #[case::position_20("-#---", 20, 100)]
    #[case::position_30("-#---", 30, 100)]
    #[case::position_40("--#--", 40, 100)]
    #[case::position_50("--#--", 50, 100)]
    #[case::position_60("--#--", 60, 100)]
    #[case::position_70("---#-", 70, 100)]
    #[case::position_80("---#-", 80, 100)]
    #[case::position_90("----#", 90, 100)]
    #[case::position_one_out_of_bounds("----#", 100, 100)]
    fn thumb_visible_on_very_small_track(
        #[case] expected: &str,
        #[case] position: usize,
        #[case] content_length: usize,
        scrollbar_no_arrows: Scrollbar,
    ) {
        let size = expected.width() as u16;
        let mut buffer = Buffer::empty(Rect::new(0, 0, size, 1));
        let mut state = ScrollbarState::new(content_length)
            .position(position)
            .viewport_content_length(2);
        scrollbar_no_arrows.render(buffer.area, &mut buffer, &mut state);
        assert_eq!(buffer, Buffer::with_lines([expected]));
    }

    #[rstest]
    #[case::scrollbar_height_0(10, 0)]
    #[case::scrollbar_width_0(0, 10)]
    fn do_not_render_with_empty_area(#[case] width: u16, #[case] height: u16) {
        let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
            .begin_symbol(Some("<"))
            .end_symbol(Some(">"))
            .track_symbol(Some("-"))
            .thumb_symbol("#");
        let zero_width_area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(Rect::new(0, 0, 10, 10));

        let mut state = ScrollbarState::new(10);
        scrollbar.render(zero_width_area, &mut buffer, &mut state);
    }

    #[rstest]
    #[case::vertical_left(ScrollbarOrientation::VerticalLeft)]
    #[case::vertical_right(ScrollbarOrientation::VerticalRight)]
    #[case::horizontal_top(ScrollbarOrientation::HorizontalTop)]
    #[case::horizontal_bottom(ScrollbarOrientation::HorizontalBottom)]
    fn render_in_minimal_buffer(#[case] orientation: ScrollbarOrientation) {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 1, 1));
        let scrollbar = Scrollbar::new(orientation);
        let mut state = ScrollbarState::new(10).position(5);
        // This should not panic, even if the buffer is too small to render the scrollbar.
        scrollbar.render(buffer.area, &mut buffer, &mut state);
        assert_eq!(buffer, Buffer::with_lines([" "]));
    }

    #[rstest]
    #[case::vertical_left(ScrollbarOrientation::VerticalLeft)]
    #[case::vertical_right(ScrollbarOrientation::VerticalRight)]
    #[case::horizontal_top(ScrollbarOrientation::HorizontalTop)]
    #[case::horizontal_bottom(ScrollbarOrientation::HorizontalBottom)]
    fn render_in_zero_size_buffer(#[case] orientation: ScrollbarOrientation) {
        let mut buffer = Buffer::empty(Rect::ZERO);
        let scrollbar = Scrollbar::new(orientation);
        let mut state = ScrollbarState::new(10).position(5);
        // This should not panic, even if the buffer has zero size.
        scrollbar.render(buffer.area, &mut buffer, &mut state);
    }

    #[rstest]
    #[case::horizontal_width_eq_arrows(ScrollbarOrientation::HorizontalTop, Rect::new(0, 0, 2, 1))]
    #[case::horizontal_width_lt_arrows(ScrollbarOrientation::HorizontalTop, Rect::new(0, 0, 1, 1))]
    #[case::vertical_height_eq_arrows(ScrollbarOrientation::VerticalLeft, Rect::new(0, 0, 1, 2))]
    #[case::vertical_height_lt_arrows(ScrollbarOrientation::VerticalLeft, Rect::new(0, 0, 1, 1))]
    fn part_lengths_returns_zeros_when_track_len_is_zero(
        #[case] orientation: ScrollbarOrientation,
        #[case] area: Rect,
    ) {
        let scrollbar = Scrollbar::new(orientation)
            .begin_symbol(Some("<"))
            .end_symbol(Some(">"))
            .track_symbol(Some("-"))
            .thumb_symbol("#");

        let state = ScrollbarState::new(10)
            .position(5)
            .viewport_content_length(2);

        let (start, thumb_len, end) = scrollbar.part_lengths(area, &state);
        assert_eq!((start, thumb_len, end), (0, 0, 0));
    }

    #[test]
    fn part_lengths_returns_zeros_when_area_dimension_is_zero_even_without_arrows() {
        let scrollbar = Scrollbar::new(ScrollbarOrientation::HorizontalTop)
            .begin_symbol(None)
            .end_symbol(None)
            .track_symbol(Some("-"))
            .thumb_symbol("#");

        let state = ScrollbarState::new(10)
            .position(3)
            .viewport_content_length(2);

        let (start, thumb_len, end) = scrollbar.part_lengths(Rect::new(0, 0, 0, 1), &state);
        assert_eq!((start, thumb_len, end), (0, 0, 0));
    }

    /// Regression test for <https://github.com/ratatui/ratatui/issues/2582>.
    ///
    /// A thumb that is large relative to the track (content shorter than the viewport) must not
    /// overrun the track when the position is at the end. Otherwise the rendered thumb pushes the
    /// end symbol out of the area, leaving a thumb cell where the end arrow should be.
    #[test]
    fn thumb_stays_within_track_for_large_thumb_at_end() {
        let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight);
        // height 24 minus the two arrow heads leaves a track of 22.
        let area = Rect::new(0, 0, 1, 24);
        let state = ScrollbarState::new(9).position(8);

        let (start, thumb_len, end) = scrollbar.part_lengths(area, &state);

        assert!(
            start + thumb_len <= 22,
            "thumb overruns the track: start={start} + thumb_len={thumb_len} > 22"
        );
        assert_eq!(
            start + thumb_len + end,
            22,
            "parts must sum to the track length"
        );
    }

    /// Visual regression for <https://github.com/ratatui/ratatui/issues/2582>: with an end symbol
    /// set, a large thumb at the end must render the end symbol rather than overwriting it.
    #[rstest]
    #[case::large_thumb_at_end("<-----#################>", 8, 9)]
    fn render_scrollbar_keeps_end_symbol_for_large_thumb(
        #[case] expected: &str,
        #[case] position: usize,
        #[case] content_length: usize,
    ) {
        let scrollbar = Scrollbar::new(ScrollbarOrientation::HorizontalTop)
            .begin_symbol(Some("<"))
            .end_symbol(Some(">"))
            .track_symbol(Some("-"))
            .thumb_symbol("#");
        let mut buffer = Buffer::empty(Rect::new(0, 0, expected.width() as u16, 1));
        let mut state = ScrollbarState::new(content_length).position(position);
        scrollbar.render(buffer.area, &mut buffer, &mut state);
        assert_eq!(buffer, Buffer::with_lines([expected]));
    }

    /// Regression test for arithmetic overflow in `part_lengths`.
    ///
    /// The intermediate arithmetic used to be performed in `usize`, so extreme state values
    /// overflowed: a `viewport_content_length` of `usize::MAX` panicked in debug builds, and a
    /// content length of `usize::MAX` overflowed while positioning the thumb.
    #[rstest]
    #[case::maximum_viewport(
        ScrollbarState::new(100).position(99).viewport_content_length(usize::MAX),
        "##########"
    )]
    #[case::maximum_content(
        ScrollbarState::new(usize::MAX).position(usize::MAX - 1).viewport_content_length(2),
        "---------#"
    )]
    #[case::maximum_content_and_viewport(
        ScrollbarState::new(usize::MAX).viewport_content_length(usize::MAX),
        "#####-----"
    )]
    fn render_scrollbar_with_extreme_state_values(
        #[case] state: ScrollbarState,
        #[case] expected: &str,
        scrollbar_no_arrows: Scrollbar,
    ) {
        let mut buffer = Buffer::empty(Rect::new(0, 0, expected.width() as u16, 1));
        let mut state = state;
        scrollbar_no_arrows.render(buffer.area, &mut buffer, &mut state);
        assert_eq!(buffer, Buffer::with_lines([expected]));
    }

    #[rstest]
    fn render_scrollbar_outside_buffer_is_noop(
        #[values(
            ScrollbarOrientation::VerticalLeft,
            ScrollbarOrientation::VerticalRight,
            ScrollbarOrientation::HorizontalTop,
            ScrollbarOrientation::HorizontalBottom
        )]
        orientation: ScrollbarOrientation,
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
        let mut buf = Buffer::empty(Rect::new(10, 10, 30, 8));
        let expected = buf.clone();
        let mut state = ScrollbarState::new(10).position(3);
        Scrollbar::new(orientation).render(area, &mut buf, &mut state);
        assert_eq!(buf, expected);
        assert_eq!(state, ScrollbarState::new(10).position(3));
    }

    #[rstest]
    fn render_scrollbar_clips_to_offset_buffer(
        #[values(
            ScrollbarOrientation::VerticalLeft,
            ScrollbarOrientation::VerticalRight,
            ScrollbarOrientation::HorizontalTop,
            ScrollbarOrientation::HorizontalBottom
        )]
        orientation: ScrollbarOrientation,
    ) {
        let area = Rect::new(10, 10, 30, 8);
        let mut buf = Buffer::empty(area);
        let mut expected = Buffer::empty(area);
        let mut state = ScrollbarState::new(10).position(3);
        Scrollbar::new(orientation.clone()).render(Rect::new(9, 9, 40, 10), &mut buf, &mut state);
        Scrollbar::new(orientation).render(area, &mut expected, &mut state);
        assert_eq!(buf, expected);
        assert_ne!(buf, Buffer::empty(area));
    }

    /// Regression test for <https://github.com/ratatui/ratatui/issues/1681>.
    ///
    /// The maximum position an application can scroll to is `content_length -
    /// viewport_content_length`: scrolling any further would push content out of view. Once the
    /// content is scrolled that far the thumb has to sit flush against the end of the track,
    /// otherwise the widget reports a scroll position that the content never reaches.
    ///
    /// The case where the content fits inside the viewport is deliberately not covered here:
    /// there is nothing to scroll in that case, and `part_lengths` keeps its historical
    /// rendering for it.
    #[rstest]
    #[case::content_twice_viewport(20, 10, 10)]
    #[case::content_much_larger_than_viewport(100, 22, 78)]
    #[case::content_ten_times_viewport(100, 10, 90)]
    #[case::viewport_of_one(100, 1, 99)]
    #[case::viewport_of_two(100, 2, 98)]
    fn thumb_reaches_end_of_track_when_content_is_fully_scrolled(
        #[case] content_length: usize,
        #[case] viewport_content_length: usize,
        #[case] max_position: usize,
    ) {
        // A track of 22 is what a 24 cell tall scrollbar with arrow heads leaves behind, which
        // matches the layout used by the scrollbar example.
        let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight);
        let area = Rect::new(0, 0, 1, 24);
        let track_length = 22;

        let state = ScrollbarState::new(content_length)
            .position(max_position)
            .viewport_content_length(viewport_content_length);

        let (start, thumb_len, end) = scrollbar.part_lengths(area, &state);

        assert_eq!(
            start + thumb_len + end,
            track_length,
            "parts must sum to the track length"
        );
        assert_eq!(
            end, 0,
            "thumb is not flush with the end of the track: \
             content_length={content_length}, viewport={viewport_content_length}, \
             position={max_position} leaves {end} track cell(s) after the thumb"
        );
    }

    #[rstest]
    #[case::vertical_left(
        ScrollbarOrientation::VerticalLeft,
        ["<xxxxx", "#xxxxx", "#xxxxx", "-xxxxx", ">xxxxx"]
    )]
    #[case::vertical_right(
        ScrollbarOrientation::VerticalRight,
        ["xxx<xx", "xxx#xx", "xxx#xx", "xxx-xx", "xxx>xx"]
    )]
    fn multi_char_vertical_symbols_stay_within_scrollbar_area(
        #[case] orientation: ScrollbarOrientation,
        #[case] expected: [&str; 5],
    ) {
        let mut buf = Buffer::with_lines(["xxxxxx"; 5]);
        let mut state = ScrollbarState::new(5).position(0);
        Scrollbar::new(orientation)
            .begin_symbol(Some("<<"))
            .end_symbol(Some(">>"))
            .track_symbol(Some("--"))
            .thumb_symbol("##")
            .render(Rect::new(0, 0, 4, 5), &mut buf, &mut state);
        assert_eq!(buf, Buffer::with_lines(expected));
    }

    #[test]
    fn multi_char_horizontal_symbols_stay_within_area() {
        let mut buf = Buffer::with_lines(["xxxxxxxxxx"]);
        let mut state = ScrollbarState::new(6).position(0);
        Scrollbar::new(ScrollbarOrientation::HorizontalTop)
            .begin_symbol(Some("<<"))
            .end_symbol(Some(">>"))
            .track_symbol(Some("--"))
            .thumb_symbol("##")
            .render(Rect::new(0, 0, 6, 1), &mut buf, &mut state);
        assert_eq!(buf, Buffer::with_lines(["<##-->xxxx"]));
    }

    #[test]
    fn multi_char_horizontal_thumb_without_track_stays_within_area() {
        let mut buf = Buffer::with_lines(["abcdefghij"]);
        let mut state = ScrollbarState::new(10).position(9);
        Scrollbar::new(ScrollbarOrientation::HorizontalBottom)
            .begin_symbol(None)
            .end_symbol(None)
            .track_symbol(None)
            .thumb_symbol("##")
            .render(Rect::new(0, 0, 5, 1), &mut buf, &mut state);
        assert_eq!(buf, Buffer::with_lines(["abc##fghij"]));
    }

    #[test]
    fn wide_vertical_symbol_does_not_clobber_adjacent_cells() {
        let mut buf = Buffer::with_lines(["xxxxxx"; 3]);
        let mut state = ScrollbarState::new(6).position(0);
        Scrollbar::new(ScrollbarOrientation::VerticalLeft)
            .begin_symbol(None)
            .end_symbol(None)
            .track_symbol(Some("-"))
            .thumb_symbol("中")
            .render(Rect::new(0, 0, 1, 3), &mut buf, &mut state);
        assert_eq!(buf, Buffer::with_lines(["xxxxxx", "-xxxxx", "-xxxxx"]));
    }

    #[test]
    fn wide_horizontal_symbol_does_not_clobber_adjacent_cells() {
        let mut buf = Buffer::with_lines(["xxxxxx"]);
        let mut state = ScrollbarState::new(8).position(7);
        Scrollbar::new(ScrollbarOrientation::HorizontalTop)
            .begin_symbol(None)
            .end_symbol(None)
            .track_symbol(Some("-"))
            .thumb_symbol("中")
            .render(Rect::new(0, 0, 4, 1), &mut buf, &mut state);
        assert_eq!(buf, Buffer::with_lines(["---xxx"]));
    }
}
