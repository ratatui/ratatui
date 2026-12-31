//! Generates the values that widgets are made from, favoring those near a limit.

use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;
use ratatui_core::layout::{Alignment, Constraint, Flex, Rect};
use ratatui_core::symbols::Marker;
use ratatui_core::text::{Line, Span, Text};
use ratatui_widgets::block::{Block, Padding};
use ratatui_widgets::borders::Borders;

/// A width, height, gap or position.
pub fn size() -> impl Strategy<Value = u16> {
    prop_oneof![
        4 => 0..=24_u16,
        1 => u16::MAX - 24..=u16::MAX,
        1 => any::<u16>(),
    ]
}

/// An index or a number of items.
pub fn index() -> impl Strategy<Value = usize> {
    prop_oneof![
        4 => 0..=24_usize,
        1 => usize::MAX - 24..=usize::MAX,
        1 => any::<usize>(),
    ]
}

/// A way to change which row of a list or table is selected.
#[derive(Debug, Clone, Copy)]
pub enum Navigation {
    Select(Option<usize>),
    Next,
    Previous,
    First,
    Last,
    ScrollDown(u16),
    ScrollUp(u16),
}

pub fn navigation() -> impl Strategy<Value = Navigation> {
    prop_oneof![
        option::of(index()).prop_map(Navigation::Select),
        Just(Navigation::Next),
        Just(Navigation::Previous),
        Just(Navigation::First),
        Just(Navigation::Last),
        size().prop_map(Navigation::ScrollDown),
        size().prop_map(Navigation::ScrollUp),
    ]
}

/// The heights of a few rows, each tall enough to see.
pub fn row_heights() -> impl Strategy<Value = Vec<u16>> {
    vec(1..=3_u16, 0..=8)
}

/// A value to show in a chart.
pub fn value() -> impl Strategy<Value = u64> {
    prop_oneof![
        4 => 0..=24_u64,
        1 => u64::MAX - 24..=u64::MAX,
        1 => any::<u64>(),
    ]
}

/// A canvas or chart coordinate.
pub fn coordinate() -> impl Strategy<Value = f64> {
    let extremes = [
        0.0,
        f64::MIN_POSITIVE,
        1e9,
        -1e9,
        f64::MAX,
        f64::MIN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ];
    prop_oneof![-10.0..=10.0, select(extremes.to_vec())]
}

pub fn point() -> impl Strategy<Value = (f64, f64)> {
    (coordinate(), coordinate())
}

pub fn bounds() -> impl Strategy<Value = [f64; 2]> {
    [coordinate(), coordinate()]
}

/// Up to eight characters, including wide, combining, zero-width and control characters.
pub fn string() -> impl Strategy<Value = String> {
    let symbols = [
        "a",
        "b",
        " ",
        "─",
        "é",
        "e\u{301}",
        "界",
        "あ",
        "ｶﾞ",
        "❤\u{fe0f}",
        "👨\u{200d}👩\u{200d}👧",
        "\u{200b}",
        "\n",
        "\t",
        "\u{1b}",
    ];
    vec(select(symbols.to_vec()), 0..=8).prop_map(|symbols| symbols.concat())
}

pub fn line() -> impl Strategy<Value = Line<'static>> {
    let spans = vec(string().prop_map(Span::raw), 0..=4);
    (spans, option::of(alignment())).prop_map(|(spans, alignment)| Line {
        spans,
        alignment,
        ..Line::default()
    })
}

pub fn text() -> impl Strategy<Value = Text<'static>> {
    let lines = vec(line(), 0..=4);
    (lines, option::of(alignment())).prop_map(|(lines, alignment)| Text {
        lines,
        alignment,
        ..Text::default()
    })
}

pub fn alignment() -> impl Strategy<Value = Alignment> {
    select(vec![Alignment::Left, Alignment::Center, Alignment::Right])
}

/// Keeps percentages to 100 or less, because `Table` documents a panic above that.
pub fn constraint() -> impl Strategy<Value = Constraint> {
    prop_oneof![
        size().prop_map(Constraint::Length),
        size().prop_map(Constraint::Min),
        size().prop_map(Constraint::Max),
        (0..=100_u16).prop_map(Constraint::Percentage),
        size().prop_map(Constraint::Fill),
        any::<(u32, u32)>().prop_map(|(top, bottom)| Constraint::Ratio(top, bottom)),
    ]
}

pub fn flex() -> impl Strategy<Value = Flex> {
    select(vec![
        Flex::Legacy,
        Flex::Start,
        Flex::End,
        Flex::Center,
        Flex::SpaceBetween,
        Flex::SpaceAround,
        Flex::SpaceEvenly,
    ])
}

pub fn marker() -> impl Strategy<Value = Marker> {
    select(vec![
        Marker::Dot,
        Marker::Block,
        Marker::Bar,
        Marker::Braille,
        Marker::HalfBlock,
        Marker::Quadrant,
        Marker::Sextant,
        Marker::Octant,
    ])
}

/// Usually a block with no padding, so that most widgets have room to draw.
pub fn block() -> impl Strategy<Value = Block<'static>> {
    let borders = any::<u8>().prop_map(Borders::from_bits_truncate);
    let padding = prop_oneof![
        3 => Just(Padding::ZERO),
        1 => [size(), size(), size(), size()]
            .prop_map(|[left, right, top, bottom]| Padding::new(left, right, top, bottom)),
    ];
    let titles = (vec(line(), 0..=2), vec(line(), 0..=2));
    (borders, padding, titles, alignment()).prop_map(
        |(borders, padding, (top_titles, bottom_titles), alignment)| {
            let block = Block::new()
                .borders(borders)
                .padding(padding)
                .title_alignment(alignment);
            let block = top_titles.into_iter().fold(block, Block::title_top);
            bottom_titles.into_iter().fold(block, Block::title_bottom)
        },
    )
}

/// Where to draw a widget, and the buffer to draw it in.
#[derive(Debug, Clone, Copy)]
pub struct Placement {
    pub area: Rect,
    /// Each edge is up to three cells inside or outside the same edge of `area`.
    pub buffer_area: Rect,
}

pub fn placement() -> impl Strategy<Value = Placement> {
    let edges = [-3..=3_i16, -3..=3, -3..=3, -3..=3];
    (area(), edges).prop_map(|(area, [left, right, top, bottom])| {
        let left = area.left().saturating_add_signed(left);
        let right = area.right().saturating_add_signed(right);
        let top = area.top().saturating_add_signed(top);
        let bottom = area.bottom().saturating_add_signed(bottom);
        let width = right.saturating_sub(left);
        let height = bottom.saturating_sub(top);
        Placement {
            area,
            buffer_area: Rect::new(left, top, width, height),
        }
    })
}

/// A small area anywhere on the largest possible screen.
pub fn area() -> impl Strategy<Value = Rect> {
    (size(), size(), 0..=40_u16, 0..=16_u16)
        .prop_map(|(x, y, width, height)| Rect::new(x, y, width, height))
}
