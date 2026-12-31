//! The [`Table`] widget is used to display multiple rows and columns in a grid and allows selecting
//! one or multiple cells.

use alloc::vec;
use alloc::vec::Vec;

use itertools::Itertools;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Constraint, Flex, Layout, Rect};
use ratatui_core::style::{Style, Styled};
use ratatui_core::text::Text;
use ratatui_core::widgets::{StatefulWidget, Widget};

pub use self::cell::Cell;
pub use self::highlight_spacing::TableHighlightSpacing;
pub use self::row::Row;
pub use self::state::TableState;
use crate::block::{Block, BlockExt};

mod cell;
mod highlight_spacing;
mod row;
mod state;

/// A widget to display data in formatted columns.
///
/// A `Table` is a collection of [`Row`]s, each composed of [`Cell`]s:
///
/// You can construct a [`Table`] using either [`Table::new`] or [`Table::default`] and then chain
/// builder style methods to set the desired properties.
///
/// Table cells can be aligned, for more details see [`Cell`].
///
/// Make sure to call the [`Table::widths`] method, otherwise the columns will all have a width of 0
/// and thus not be visible.
///
/// [`Table`] implements [`Widget`] and so it can be drawn using `Frame::render_widget`.
///
/// [`Table`] is also a [`StatefulWidget`], which means you can use it with [`TableState`] to allow
/// the user to scroll through the rows and select one of them. When rendering a [`Table`] with a
/// [`TableState`], the selected row, column and cell will be highlighted. If the selected row is
/// not visible (based on the offset), the table will be scrolled to make the selected row visible.
///
/// Note: if the `widths` field is empty, the table will be rendered with equal widths.
/// Note: Highlight styles are applied in the following order: Row, Column, Cell.
///
/// See the table example and the recipe and traceroute tabs in the demo2 example in the [Examples]
/// directory for a more in depth example of the various configuration options and for how to handle
/// state.
///
/// [Examples]: https://github.com/ratatui/ratatui/blob/master/examples/README.md
///
/// # Constructor methods
///
/// - [`Table::new`] creates a new [`Table`] with the given rows.
/// - [`Table::default`] creates an empty [`Table`]. You can then add rows using [`Table::rows`].
///
/// # Setter methods
///
/// These methods are fluent setters. They return a new `Table` with the specified property set.
///
/// - [`Table::rows`] sets the rows of the [`Table`].
/// - [`Table::header`] sets the header row of the [`Table`].
/// - [`Table::footer`] sets the footer row of the [`Table`].
/// - [`Table::widths`] sets the width constraints of each column.
/// - [`Table::column_spacing`] sets the spacing between each column.
/// - [`Table::row_spacing`] sets the number of blank lines between each row.
/// - [`Table::block`] wraps the table in a [`Block`] widget.
/// - [`Table::style`] sets the base style of the widget.
/// - [`Table::row_highlight_style`] sets the style of the selected row.
/// - [`Table::column_highlight_style`] sets the style of the selected column.
/// - [`Table::cell_highlight_style`] sets the style of the selected cell.
/// - [`Table::highlight_symbol`] sets the symbol to be displayed in front of the selected row.
/// - [`Table::highlight_spacing`] sets when to show the highlight spacing.
/// - [`Table::scroll_padding`] sets the number of rows to keep visible before and after the
///   selected row.
///
/// # Example
///
/// ```rust
/// use ratatui::layout::Constraint;
/// use ratatui::style::{Style, Stylize};
/// use ratatui::widgets::{Block, Row, Table};
///
/// let rows = [Row::new(vec!["Cell1", "Cell2", "Cell3"])];
/// // Columns widths are constrained in the same way as Layout...
/// let widths = [
///     Constraint::Length(5),
///     Constraint::Length(5),
///     Constraint::Length(10),
/// ];
/// let table = Table::new(rows, widths)
///     // ...and they can be separated by a fixed spacing.
///     .column_spacing(1)
///     // You can set the style of the entire Table.
///     .style(Style::new().blue())
///     // It has an optional header, which is simply a Row always visible at the top.
///     .header(
///         Row::new(vec!["Col1", "Col2", "Col3"])
///             .style(Style::new().bold())
///             // To add space between the header and the rest of the rows, specify the margin
///             .bottom_margin(1),
///     )
///     // It has an optional footer, which is simply a Row always visible at the bottom.
///     .footer(Row::new(vec!["Updated on Dec 28"]))
///     // As any other widget, a Table can be wrapped in a Block.
///     .block(Block::new().title("Table"))
///     // The selected row, column, cell and its content can also be styled.
///     .row_highlight_style(Style::new().reversed())
///     .column_highlight_style(Style::new().red())
///     .cell_highlight_style(Style::new().blue())
///     // ...and potentially show a symbol in front of the selection.
///     .highlight_symbol(">>");
/// ```
///
/// Rows can be created from an iterator of [`Cell`]s. Each row can have an associated height,
/// bottom margin, and style. See [`Row`] for more details.
///
/// ```rust
/// use ratatui::style::{Style, Stylize};
/// use ratatui::text::{Line, Span};
/// use ratatui::widgets::{Cell, Row, Table};
///
/// // a Row can be created from simple strings.
/// let row = Row::new(vec!["Row11", "Row12", "Row13"]);
///
/// // You can style the entire row.
/// let row = Row::new(vec!["Row21", "Row22", "Row23"]).style(Style::new().red());
///
/// // If you need more control over the styling, create Cells directly
/// let row = Row::new(vec![
///     Cell::from("Row31"),
///     Cell::from("Row32").style(Style::new().yellow()),
///     Cell::from(Line::from(vec![Span::raw("Row"), Span::from("33").green()])),
/// ]);
///
/// // If a Row need to display some content over multiple lines, specify the height.
/// let row = Row::new(vec![
///     Cell::from("Row\n41"),
///     Cell::from("Row\n42"),
///     Cell::from("Row\n43"),
/// ])
/// .height(2);
/// ```
///
/// Cells can be created from anything that can be converted to [`Text`]. See [`Cell`] for more
/// details.
///
/// ```rust
/// use ratatui::style::{Style, Stylize};
/// use ratatui::text::{Line, Span, Text};
/// use ratatui::widgets::Cell;
///
/// Cell::from("simple string");
/// Cell::from("simple styled span".red());
/// Cell::from(Span::raw("raw span"));
/// Cell::from(Span::styled("styled span", Style::new().red()));
/// Cell::from(Line::from(vec![
///     Span::raw("a vec of "),
///     Span::from("spans").bold(),
/// ]));
/// Cell::from(Text::from("text"));
/// ```
///
/// Just as rows can be collected from iterators of `Cell`s, tables can be collected from iterators
/// of `Row`s.  This will create a table with column widths evenly dividing the space available.
/// These default columns widths can be overridden using the `Table::widths` method.
///
/// ```rust
/// use ratatui::layout::Constraint;
/// use ratatui::widgets::{Row, Table};
///
/// let text = "Mary had a\nlittle lamb.";
///
/// let table = text
///     .split("\n")
///     .map(|line: &str| -> Row { line.split_ascii_whitespace().collect() })
///     .collect::<Table>()
///     .widths([Constraint::Length(10); 3]);
/// ```
///
/// `Table` also implements the [`Styled`] trait, which means you can use style shorthands from
/// the [`Stylize`] trait to set the style of the widget more concisely.
///
/// ```rust
/// use ratatui::layout::Constraint;
/// use ratatui::style::Stylize;
/// use ratatui::widgets::{Row, Table};
///
/// let rows = [Row::new(vec!["Cell1", "Cell2", "Cell3"])];
/// let widths = [
///     Constraint::Length(5),
///     Constraint::Length(5),
///     Constraint::Length(10),
/// ];
/// let table = Table::new(rows, widths).red().italic();
/// ```
///
/// # Stateful example
///
/// `Table` is a [`StatefulWidget`], which means you can use it with [`TableState`] to allow the
/// user to scroll through the rows and select one of them.
///
/// ```rust
/// use ratatui::Frame;
/// use ratatui::layout::{Constraint, Rect};
/// use ratatui::style::{Style, Stylize};
/// use ratatui::widgets::{Block, Row, Table, TableState};
///
/// # fn ui(frame: &mut Frame) {
/// # let area = Rect::default();
/// // Note: TableState should be stored in your application state (not constructed in your render
/// // method) so that the selected row is preserved across renders
/// let mut table_state = TableState::default();
/// let rows = [
///     Row::new(vec!["Row11", "Row12", "Row13"]),
///     Row::new(vec!["Row21", "Row22", "Row23"]),
///     Row::new(vec!["Row31", "Row32", "Row33"]),
/// ];
/// let widths = [
///     Constraint::Length(5),
///     Constraint::Length(5),
///     Constraint::Length(10),
/// ];
/// let table = Table::new(rows, widths)
///     .block(Block::new().title("Table"))
///     .row_highlight_style(Style::new().reversed())
///     .highlight_symbol(">>");
///
/// frame.render_stateful_widget(table, area, &mut table_state);
/// # }
/// ```
///
/// [`Stylize`]: ratatui_core::style::Stylize
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct Table<'a> {
    /// Data to display in each row
    rows: Vec<Row<'a>>,

    /// Optional header
    header: Option<Row<'a>>,

    /// Optional footer
    footer: Option<Row<'a>>,

    /// Width constraints for each column
    widths: Vec<Constraint>,

    /// Space between each column
    column_spacing: u16,

    /// Space between each row
    row_spacing: u16,

    /// A block to wrap the widget in
    block: Option<Block<'a>>,

    /// Base style for the widget
    style: Style,

    /// Style used to render the selected row
    row_highlight_style: Style,

    /// Style used to render the selected column
    column_highlight_style: Style,

    /// Style used to render the selected cell
    cell_highlight_style: Style,

    /// Symbol in front of the selected row
    highlight_symbol: Text<'a>,

    /// Decides when to allocate spacing for the row selection
    highlight_spacing: TableHighlightSpacing,

    /// Controls how to distribute extra space among the columns
    flex: Flex,

    /// How many rows to try to keep visible before and after the selected row
    scroll_padding: usize,
}

impl Default for Table<'_> {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            header: None,
            footer: None,
            widths: Vec::new(),
            column_spacing: 1,
            row_spacing: 0,
            block: None,
            style: Style::new(),
            row_highlight_style: Style::new(),
            column_highlight_style: Style::new(),
            cell_highlight_style: Style::new(),
            highlight_symbol: Text::default(),
            highlight_spacing: TableHighlightSpacing::default(),
            flex: Flex::Start,
            scroll_padding: 0,
        }
    }
}

impl<'a> Table<'a> {
    /// Creates a new [`Table`] widget with the given rows.
    ///
    /// The `rows` parameter accepts any value that can be converted into an iterator of [`Row`]s.
    /// This includes arrays, slices, and [`Vec`]s.
    ///
    /// The `widths` parameter accepts any type that implements `IntoIterator<Item =
    /// Into<Constraint>>`. This includes arrays, slices, vectors, iterators. `Into<Constraint>` is
    /// implemented on u16, so you can pass an array, vec, etc. of u16 to this function to create a
    /// table with fixed width columns.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui::layout::Constraint;
    /// use ratatui::widgets::{Row, Table};
    ///
    /// let rows = [
    ///     Row::new(vec!["Cell1", "Cell2"]),
    ///     Row::new(vec!["Cell3", "Cell4"]),
    /// ];
    /// let widths = [Constraint::Length(5), Constraint::Length(5)];
    /// let table = Table::new(rows, widths);
    /// ```
    pub fn new<R, C>(rows: R, widths: C) -> Self
    where
        R: IntoIterator,
        R::Item: Into<Row<'a>>,
        C: IntoIterator,
        C::Item: Into<Constraint>,
    {
        let widths = widths.into_iter().map(Into::into).collect_vec();
        ensure_percentages_less_than_100(&widths);

        let rows = rows.into_iter().map(Into::into).collect();
        Self {
            rows,
            widths,
            ..Default::default()
        }
    }

    /// Set the rows
    ///
    /// The `rows` parameter accepts any value that can be converted into an iterator of [`Row`]s.
    /// This includes arrays, slices, and [`Vec`]s.
    ///
    /// # Warning
    ///
    /// This method does not currently set the column widths. You will need to set them manually by
    /// calling [`Table::widths`].
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui::widgets::{Row, Table};
    ///
    /// let rows = [
    ///     Row::new(vec!["Cell1", "Cell2"]),
    ///     Row::new(vec!["Cell3", "Cell4"]),
    /// ];
    /// let table = Table::default().rows(rows);
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn rows<T>(mut self, rows: T) -> Self
    where
        T: IntoIterator<Item = Row<'a>>,
    {
        self.rows = rows.into_iter().collect();
        self
    }

    /// Sets the header row
    ///
    /// The `header` parameter is a [`Row`] which will be displayed at the top of the [`Table`]
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui::widgets::{Cell, Row, Table};
    ///
    /// let header = Row::new(vec![
    ///     Cell::from("Header Cell 1"),
    ///     Cell::from("Header Cell 2"),
    /// ]);
    /// let table = Table::default().header(header);
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn header(mut self, header: Row<'a>) -> Self {
        self.header = Some(header);
        self
    }

    /// Sets the footer row
    ///
    /// The `footer` parameter is a [`Row`] which will be displayed at the bottom of the [`Table`]
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui::widgets::{Cell, Row, Table};
    ///
    /// let footer = Row::new(vec![
    ///     Cell::from("Footer Cell 1"),
    ///     Cell::from("Footer Cell 2"),
    /// ]);
    /// let table = Table::default().footer(footer);
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn footer(mut self, footer: Row<'a>) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Set the widths of the columns.
    ///
    /// The `widths` parameter accepts any type that implements `IntoIterator<Item =
    /// Into<Constraint>>`. This includes arrays, slices, vectors, iterators. `Into<Constraint>` is
    /// implemented on u16, so you can pass an array, vec, etc. of u16 to this function to create a
    /// table with fixed width columns.
    ///
    /// If the widths are empty, the table will be rendered with equal widths.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui::layout::Constraint;
    /// use ratatui::widgets::{Cell, Row, Table};
    ///
    /// let table = Table::default().widths([Constraint::Length(5), Constraint::Length(5)]);
    /// let table = Table::default().widths(vec![Constraint::Length(5); 2]);
    ///
    /// // widths could also be computed at runtime
    /// let widths = [10, 10, 20].into_iter().map(|c| Constraint::Length(c));
    /// let table = Table::default().widths(widths);
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn widths<I>(mut self, widths: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<Constraint>,
    {
        let widths = widths.into_iter().map(Into::into).collect_vec();
        ensure_percentages_less_than_100(&widths);
        self.widths = widths;
        self
    }

    /// Set the spacing between columns
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui::layout::Constraint;
    /// use ratatui::widgets::{Row, Table};
    ///
    /// let rows = [Row::new(vec!["Cell1", "Cell2"])];
    /// let widths = [Constraint::Length(5), Constraint::Length(5)];
    /// let table = Table::new(rows, widths).column_spacing(1);
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn column_spacing(mut self, spacing: u16) -> Self {
        self.column_spacing = spacing;
        self
    }

    /// Set the number of blank lines between rows
    ///
    /// The spacing is added after all rows except the last one in the table.
    /// It does not apply to the header or footer.
    /// Default is `0`.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui::layout::Constraint;
    /// use ratatui::widgets::{Row, Table};
    ///
    /// let rows = [
    ///     Row::new(vec!["Cell1", "Cell2"]),
    ///     Row::new(vec!["Cell3", "Cell4"]),
    /// ];
    /// let widths = [Constraint::Length(5), Constraint::Length(5)];
    /// let table = Table::new(rows, widths).row_spacing(1);
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn row_spacing(mut self, spacing: u16) -> Self {
        self.row_spacing = spacing;
        self
    }

    /// Wraps the table with a custom [`Block`] widget.
    ///
    /// The `block` parameter is of type [`Block`]. This holds the specified block to be
    /// created around the [`Table`]
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui::layout::Constraint;
    /// use ratatui::widgets::{Block, Cell, Row, Table};
    ///
    /// let rows = [Row::new(vec!["Cell1", "Cell2"])];
    /// let widths = [Constraint::Length(5), Constraint::Length(5)];
    /// let block = Block::bordered().title("Table");
    /// let table = Table::new(rows, widths).block(block);
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self
    }

    /// Sets the base style of the widget
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// All text rendered by the widget will use this style, unless overridden by [`Block::style`],
    /// [`Row::style`], [`Cell::style`], or the styles of cell's content.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui::layout::Constraint;
    /// use ratatui::style::{Style, Stylize};
    /// use ratatui::widgets::{Row, Table};
    ///
    /// # let rows = [Row::new(vec!["Cell1", "Cell2"])];
    /// # let widths = [Constraint::Length(5), Constraint::Length(5)];
    /// let table = Table::new(rows, widths).style(Style::new().red().italic());
    /// ```
    ///
    /// `Table` also implements the [`Styled`] trait, which means you can use style shorthands from
    /// the [`Stylize`] trait to set the style of the widget more concisely.
    ///
    /// ```rust
    /// use ratatui::layout::Constraint;
    /// use ratatui::style::Stylize;
    /// use ratatui::widgets::{Cell, Row, Table};
    ///
    /// # let rows = [Row::new(vec!["Cell1", "Cell2"])];
    /// # let widths = vec![Constraint::Length(5), Constraint::Length(5)];
    /// let table = Table::new(rows, widths).red().italic();
    /// ```
    ///
    /// [`Color`]: ratatui_core::style::Color
    /// [`Stylize`]: ratatui_core::style::Stylize
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn style<S: Into<Style>>(mut self, style: S) -> Self {
        self.style = style.into();
        self
    }

    /// Set the style of the selected row
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// This style will be applied to the entire row, including the selection symbol if it is
    /// displayed, and will override any style set on the row or on the individual cells.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui::layout::Constraint;
    /// use ratatui::style::{Style, Stylize};
    /// use ratatui::widgets::{Cell, Row, Table};
    ///
    /// let rows = [Row::new(vec!["Cell1", "Cell2"])];
    /// let widths = [Constraint::Length(5), Constraint::Length(5)];
    /// let table = Table::new(rows, widths).highlight_style(Style::new().red().italic());
    /// ```
    ///
    /// [`Color`]: ratatui_core::style::Color
    #[must_use = "method moves the value of self and returns the modified value"]
    #[deprecated(since = "0.29.0", note = "use `row_highlight_style()` instead")]
    pub fn highlight_style<S: Into<Style>>(self, highlight_style: S) -> Self {
        self.row_highlight_style(highlight_style)
    }

    /// Set the style of the selected row
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// This style will be applied to the entire row, including the selection symbol if it is
    /// displayed, and will override any style set on the row or on the individual cells.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use ratatui::{layout::Constraint, style::{Style, Stylize}, widgets::{Row, Table}};
    /// # let rows = [Row::new(vec!["Cell1", "Cell2"])];
    /// # let widths = [Constraint::Length(5), Constraint::Length(5)];
    /// let table = Table::new(rows, widths).row_highlight_style(Style::new().red().italic());
    /// ```
    /// [`Color`]: ratatui_core::style::Color
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn row_highlight_style<S: Into<Style>>(mut self, highlight_style: S) -> Self {
        self.row_highlight_style = highlight_style.into();
        self
    }

    /// Set the style of the selected column
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// This style will be applied to the entire column, and will override any style set on the
    /// row or on the individual cells.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use ratatui::{layout::Constraint, style::{Style, Stylize}, widgets::{Row, Table}};
    /// # let rows = [Row::new(vec!["Cell1", "Cell2"])];
    /// # let widths = [Constraint::Length(5), Constraint::Length(5)];
    /// let table = Table::new(rows, widths).column_highlight_style(Style::new().red().italic());
    /// ```
    /// [`Color`]: ratatui_core::style::Color
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn column_highlight_style<S: Into<Style>>(mut self, highlight_style: S) -> Self {
        self.column_highlight_style = highlight_style.into();
        self
    }

    /// Set the style of the selected cell
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// This style will be applied to the selected cell, and will override any style set on the
    /// row or on the individual cells.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use ratatui::{layout::Constraint, style::{Style, Stylize}, widgets::{Row, Table}};
    /// # let rows = [Row::new(vec!["Cell1", "Cell2"])];
    /// # let widths = [Constraint::Length(5), Constraint::Length(5)];
    /// let table = Table::new(rows, widths).cell_highlight_style(Style::new().red().italic());
    /// ```
    /// [`Color`]: ratatui_core::style::Color
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn cell_highlight_style<S: Into<Style>>(mut self, highlight_style: S) -> Self {
        self.cell_highlight_style = highlight_style.into();
        self
    }

    /// Set the symbol to be displayed in front of the selected row
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui::layout::Constraint;
    /// use ratatui::widgets::{Cell, Row, Table};
    ///
    /// # let rows = [Row::new(vec!["Cell1", "Cell2"])];
    /// # let widths = [Constraint::Length(5), Constraint::Length(5)];
    /// let table = Table::new(rows, widths).highlight_symbol(">>");
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn highlight_symbol<T: Into<Text<'a>>>(mut self, highlight_symbol: T) -> Self {
        self.highlight_symbol = highlight_symbol.into();
        self
    }

    /// Set when to show the highlight spacing
    ///
    /// The highlight spacing is the spacing that is allocated for the selection symbol column (if
    /// enabled) and is used to shift the table when a row is selected. This method allows you to
    /// configure when this spacing is allocated.
    ///
    /// - [`TableHighlightSpacing::Always`] will always allocate the spacing, regardless of whether
    ///   a row is selected or not. This means that the table will never change size, regardless of
    ///   if a row is selected or not.
    /// - [`TableHighlightSpacing::WhenSelected`] will only allocate the spacing if a row is
    ///   selected. This means that the table will shift when a row is selected. This is the default
    ///   setting for backwards compatibility, but it is recommended to use
    ///   `TableHighlightSpacing::Always` for a better user experience.
    /// - [`TableHighlightSpacing::Never`] will never allocate the spacing, regardless of whether a
    ///   row is selected or not. This means that the highlight symbol will never be drawn.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui::layout::Constraint;
    /// use ratatui::widgets::{Row, Table, TableHighlightSpacing};
    ///
    /// let rows = [Row::new(vec!["Cell1", "Cell2"])];
    /// let widths = [Constraint::Length(5), Constraint::Length(5)];
    /// let table = Table::new(rows, widths).highlight_spacing(TableHighlightSpacing::Always);
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn highlight_spacing(mut self, value: TableHighlightSpacing) -> Self {
        self.highlight_spacing = value;
        self
    }

    /// Set how extra space is distributed amongst columns.
    ///
    /// This determines how the space is distributed when the constraints are satisfied. By default,
    /// the extra space is not distributed at all.  But this can be changed to distribute all extra
    /// space to the last column or to distribute it equally.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Examples
    ///
    /// Create a table that needs at least 30 columns to display.  Any extra space will be assigned
    /// to the last column.
    /// ```
    /// use ratatui::layout::{Constraint, Flex};
    /// use ratatui::widgets::{Row, Table};
    ///
    /// let widths = [
    ///     Constraint::Min(10),
    ///     Constraint::Min(10),
    ///     Constraint::Min(10),
    /// ];
    /// let table = Table::new(Vec::<Row>::new(), widths).flex(Flex::Legacy);
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn flex(mut self, flex: Flex) -> Self {
        self.flex = flex;
        self
    }

    /// Set the number of rows to keep visible before and after the selected row when scrolling.
    ///
    /// This is similar to the `scrolloff` option in Vim, and ensures context around the selected
    /// row is visible. If the padding value is too large for the visible area, it will be
    /// automatically reduced to keep the selected row visible.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui::widgets::Table;
    ///
    /// let table = Table::default().scroll_padding(1);
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub const fn scroll_padding(mut self, padding: usize) -> Self {
        self.scroll_padding = padding;
        self
    }
}

impl Widget for Table<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Widget::render(&self, area, buf);
    }
}

impl Widget for &Table<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let mut state = TableState::default();
        StatefulWidget::render(self, area, buf, &mut state);
    }
}

impl StatefulWidget for Table<'_> {
    type State = TableState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        StatefulWidget::render(&self, area, buf, state);
    }
}

impl StatefulWidget for &Table<'_> {
    type State = TableState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let area = area.intersection(buf.area);
        if area.is_empty() {
            return;
        }

        buf.set_style(area, self.style);
        self.block.as_ref().render(area, buf);
        let table_area = self.block.inner_if_some(area);
        if table_area.is_empty() {
            return;
        }

        if state.selected.is_some_and(|s| s >= self.rows.len()) {
            state.select(Some(self.rows.len().saturating_sub(1)));
        }

        if self.rows.is_empty() {
            state.select(None);
        }

        let column_count = self.column_count();
        if state.selected_column.is_some_and(|s| s >= column_count) {
            state.select_column(Some(column_count.saturating_sub(1)));
        }
        if column_count == 0 {
            state.select_column(None);
        }

        let selection_width = self.selection_width(state).min(table_area.width);
        let column_widths = self.get_column_widths(table_area.width, selection_width, column_count);
        let (header_area, rows_area, footer_area) = self.layout(table_area);

        self.render_header(header_area, buf, &column_widths);

        self.render_rows(rows_area, buf, selection_width, state, &column_widths);

        self.render_footer(footer_area, buf, &column_widths);
    }
}

// private methods for rendering
impl Table<'_> {
    /// Splits the table area into a header, rows area and a footer
    fn layout(&self, area: Rect) -> (Rect, Rect, Rect) {
        let header_top_margin = self.header.as_ref().map_or(0, |h| h.top_margin);
        let header_height = self.header.as_ref().map_or(0, |h| h.height);
        let header_bottom_margin = self.header.as_ref().map_or(0, |h| h.bottom_margin);
        let footer_top_margin = self.footer.as_ref().map_or(0, |h| h.top_margin);
        let footer_height = self.footer.as_ref().map_or(0, |f| f.height);
        let footer_bottom_margin = self.footer.as_ref().map_or(0, |h| h.bottom_margin);
        let layout = Layout::vertical([
            Constraint::Length(header_top_margin),
            Constraint::Length(header_height),
            Constraint::Length(header_bottom_margin),
            Constraint::Min(0),
            Constraint::Length(footer_top_margin),
            Constraint::Length(footer_height),
            Constraint::Length(footer_bottom_margin),
        ])
        .split(area);
        let (header_area, rows_area, footer_area) = (layout[1], layout[3], layout[5]);
        (header_area, rows_area, footer_area)
    }

    /// Render the header cells, if they are not `None`
    ///
    /// The `x` and `width` fields of each `Rect` in `column_widths` denote the starting
    /// x-coordinate and width of each column in the table.
    fn render_header(&self, area: Rect, buf: &mut Buffer, column_widths: &[Rect]) {
        if let Some(ref header) = self.header {
            buf.set_style(area, header.style);
            Self::render_row_cells(buf, column_widths, &header.cells, area);
        }
    }

    /// Render the footer cells, if they are not `None`
    ///
    /// The `x` and `width` fields of each `Rect` in `column_widths` denote the starting
    /// x-coordinate and width of each column in the table.
    fn render_footer(&self, area: Rect, buf: &mut Buffer, column_widths: &[Rect]) {
        if let Some(ref footer) = self.footer {
            buf.set_style(area, footer.style);
            Self::render_row_cells(buf, column_widths, &footer.cells, area);
        }
    }

    /// Returns the spacing to leave after the row at `index`
    ///
    /// The last row in the table gets no spacing, so spacing only appears between rows.
    const fn row_spacing_after(&self, index: usize) -> u16 {
        if index + 1 < self.rows.len() {
            self.row_spacing
        } else {
            0
        }
    }

    /// Render the table rows
    ///
    /// The `x` and `width` fields of each `Rect` in `column_widths` denote the starting
    /// x-coordinate and width of each column in the table.
    fn render_rows(
        &self,
        area: Rect,
        buf: &mut Buffer,
        selection_width: u16,
        state: &mut TableState,
        columns_widths: &[Rect],
    ) {
        if self.rows.is_empty() {
            return;
        }

        let (start_index, end_index) = self.visible_rows(state, area);
        state.offset = start_index;

        let mut y = area.y;

        let mut selected_row_area = None;
        for (i, row) in self
            .rows
            .iter()
            .enumerate()
            .skip(start_index)
            .take(end_index - start_index)
        {
            let row_top = y.saturating_add(row.top_margin);
            let row_area = Rect::new(area.x, row_top, area.width, row.height).intersection(area);
            buf.set_style(row_area, row.style);

            let is_selected = state.selected.is_some_and(|index| index == i);
            if selection_width > 0 && is_selected {
                self.set_selection_style(buf, selection_width, row_area, row);
            }
            Self::render_row_cells(buf, columns_widths, &row.cells, row_area);
            if is_selected {
                selected_row_area = Some(row_area);
            }

            y = y.saturating_add(
                row.height_with_margin()
                    .saturating_add(self.row_spacing_after(i)),
            );
        }

        let selected_column_area = state.selected_column.and_then(|s| {
            // The selection is clamped by the column count. Since a user can manually specify an
            // incorrect number of widths, we should use panic free methods.
            columns_widths.get(s).map(|column| {
                let x = area.x.saturating_add(column.x);
                Rect::new(x, area.y, column.width, area.height).intersection(area)
            })
        });

        match (selected_row_area, selected_column_area) {
            (Some(row_area), Some(col_area)) => {
                buf.set_style(row_area, self.row_highlight_style);
                buf.set_style(col_area, self.column_highlight_style);
                let cell_area = row_area.intersection(col_area);
                buf.set_style(cell_area, self.cell_highlight_style);
            }
            (Some(row_area), None) => {
                buf.set_style(row_area, self.row_highlight_style);
            }
            (None, Some(col_area)) => {
                buf.set_style(col_area, self.column_highlight_style);
            }
            (None, None) => (),
        }
    }

    /// Render cells into the columns of a row
    ///
    /// Render `Cell`s from `cells` into columns specified by `column_widths`, stopping
    /// if either of these iterators are finished.  Each `Cell` gets rendered across
    /// [`Cell::get_column_span`] columns plus the gaps between them, if this value is > 1.
    fn render_row_cells(buf: &mut Buffer, column_widths: &[Rect], cells: &[Cell], row_area: Rect) {
        let mut column_widths_iterator = column_widths.iter();
        for current_cell in cells {
            if let Some(cell_area) =
                Self::get_cell_area(&mut column_widths_iterator, current_cell.column_span)
            {
                let new_x = row_area.x.saturating_add(cell_area.x);
                let area_to_render = Rect::new(new_x, row_area.y, cell_area.width, row_area.height);
                current_cell.render(area_to_render.intersection(row_area), buf);
            }
        }
    }

    /// Set the row style and render the highlight symbol
    fn set_selection_style(
        &self,
        buf: &mut Buffer,
        selection_width: u16,
        row_area: Rect,
        row: &Row,
    ) {
        let selection_area = Rect {
            width: selection_width.min(row_area.width),
            ..row_area
        };
        buf.set_style(selection_area, row.style);
        (&self.highlight_symbol).render(selection_area, buf);
    }

    /// Return the area that a [`Cell`] should occupy, taking into account its
    /// [`Cell::column_span`].
    ///
    /// Returns `None` when there are no more columns for the [`Cell`] to occupy.
    ///
    /// Otherwise, returns `Some(Rect{x, y = 0, width, height = 0})`, representing the start
    /// x-coordinate and width of the [`Cell`].
    ///
    /// This function consumes `cell_column_span` `Rect`s from `column_widths_iterator` (or all the
    /// `Rects` if the iterator is less than `cell_column_span` `Rect`s long). The area
    /// runs from the left edge of the first `Rect` to the right edge of the last, or is `None` if
    /// `column_widths_iterator` is empty or `cell_column_span` is `0`.
    fn get_cell_area<'a, T>(column_widths_iterator: &mut T, cell_column_span: u16) -> Option<Rect>
    where
        T: Iterator<Item = &'a Rect>,
    {
        if cell_column_span == 0 {
            return None;
        }
        let first = column_widths_iterator.next()?;
        let last = column_widths_iterator
            .take((cell_column_span - 1).into())
            .last()
            .unwrap_or(first);
        let width = last.right() - first.x;
        Some(Rect::new(first.x, first.y, width, 1))
    }

    /// Return the indexes of the visible rows.
    ///
    /// The algorithm works as follows:
    /// - start at the offset and calculate the height of the rows that can be displayed within the
    ///   area.
    /// - if the selected row is not visible, scroll the table to ensure it is visible.
    /// - if scroll padding is set, ensure the padding number of rows are visible before and after
    ///   the selected row, adjusting the padding down when items of inconsistent sizes make it
    ///   impossible.
    /// - if there is still space to fill then there's a partial row at the end which should be
    ///   included in the view.
    fn visible_rows(&self, state: &TableState, area: Rect) -> (usize, usize) {
        let last_row = self.rows.len().saturating_sub(1);
        let mut start = state.offset.min(last_row);

        if let Some(selected) = state.selected {
            start = start.min(selected);
        }

        let mut end = start;

        let mut height = 0_u16;

        for (i, item) in self.rows.iter().enumerate().skip(start) {
            if height.saturating_add(item.height) > area.height {
                break;
            }
            height = height.saturating_add(
                item.height_with_margin()
                    .saturating_add(self.row_spacing_after(i)),
            );

            end += 1;
        }

        if let Some(selected) = state.selected {
            let selected = selected.min(last_row);

            let index_to_display = self.apply_scroll_padding_to_selected_index(
                selected,
                area.height as usize,
                start,
                end,
            );

            // scroll down until the target index is visible
            while index_to_display >= end {
                height = height.saturating_add(
                    self.rows[end]
                        .height_with_margin()
                        .saturating_add(self.row_spacing_after(end)),
                );
                end += 1;
                while height > area.height {
                    height = height.saturating_sub(
                        self.rows[start]
                            .height_with_margin()
                            .saturating_add(self.row_spacing_after(start)),
                    );
                    start += 1;
                }
            }

            // scroll up until the target index is visible
            while index_to_display < start {
                start -= 1;
                height = height.saturating_add(
                    self.rows[start]
                        .height_with_margin()
                        .saturating_add(self.row_spacing_after(start)),
                );
                while height > area.height {
                    end -= 1;
                    height = height.saturating_sub(
                        self.rows[end]
                            .height_with_margin()
                            .saturating_add(self.row_spacing_after(end)),
                    );
                }
            }
        }

        // Include a partial row if there is space
        if height < area.height && end < self.rows.len() {
            end += 1;
        }

        (start, end)
    }

    /// Applies scroll padding to the selected index, reducing the padding value to keep the
    /// selected row on screen even with rows of inconsistent sizes
    fn apply_scroll_padding_to_selected_index(
        &self,
        selected: usize,
        max_height: usize,
        first_visible_index: usize,
        last_visible_index: usize,
    ) -> usize {
        let last_valid_index = self.rows.len().saturating_sub(1);
        if self.scroll_padding == 0 {
            return selected;
        }

        let mut scroll_padding = self.scroll_padding.min(last_valid_index);
        let pad_start = selected.saturating_sub(scroll_padding);
        let pad_end = selected
            .saturating_add(scroll_padding)
            .min(last_valid_index);
        let mut height_around_selected = (pad_start..=pad_end)
            .map(|i| {
                self.rows[i]
                    .height_with_margin()
                    .saturating_add(self.row_spacing_after(i)) as usize
            })
            .sum::<usize>();

        while scroll_padding > 0 && height_around_selected > max_height {
            if let Some(index) = selected.checked_sub(scroll_padding) {
                height_around_selected = height_around_selected.saturating_sub(
                    self.rows[index]
                        .height_with_margin()
                        .saturating_add(self.row_spacing_after(index)) as usize,
                );
            }
            if let Some(index) = selected
                .checked_add(scroll_padding)
                .filter(|&index| index <= last_valid_index)
            {
                height_around_selected = height_around_selected.saturating_sub(
                    self.rows[index]
                        .height_with_margin()
                        .saturating_add(self.row_spacing_after(index)) as usize,
                );
            }
            scroll_padding -= 1;
        }

        let selected_after_padding = selected
            .saturating_add(scroll_padding)
            .min(last_valid_index);
        if selected_after_padding >= last_visible_index {
            selected_after_padding
        } else if selected.saturating_sub(scroll_padding) < first_visible_index {
            selected.saturating_sub(scroll_padding)
        } else {
            selected
        }
    }

    /// Get all offsets and widths of all user specified columns.
    ///
    /// Returns (x, width). When self.widths is empty, it is assumed `.widths()` has not been called
    /// and a default of equal widths is returned.
    fn get_column_widths(
        &self,
        max_width: u16,
        selection_width: u16,
        col_count: usize,
    ) -> Vec<Rect> {
        let widths = if self.widths.is_empty() {
            // Divide the space between each column equally
            let col_width = (usize::from(max_width) / col_count.max(1)) as u16;
            vec![Constraint::Length(col_width); col_count]
        } else {
            self.widths.clone()
        };
        // this will always allocate a selection area
        let [_selection_area, columns_area] =
            Layout::horizontal([Constraint::Length(selection_width), Constraint::Fill(0)])
                .areas(Rect::new(0, 0, max_width, 1));
        let rects = Layout::horizontal(widths)
            .flex(self.flex)
            .spacing(self.column_spacing)
            .split(columns_area);
        rects
            .iter()
            .map(|c| Rect::new(c.x, 0, c.width, 1))
            .collect()
    }

    fn column_count(&self) -> usize {
        self.rows
            .iter()
            .chain(self.footer.iter())
            .chain(self.header.iter())
            .map(|r| r.cells.len())
            .max()
            .unwrap_or_default()
    }

    /// Returns the width of the selection column if a row is selected, or the `highlight_spacing`
    /// is set to show the column always, otherwise 0.
    fn selection_width(&self, state: &TableState) -> u16 {
        let has_selection = state.selected.is_some();
        if self.highlight_spacing.should_add(has_selection) {
            u16::try_from(self.highlight_symbol.width()).unwrap_or(u16::MAX)
        } else {
            0
        }
    }
}

fn ensure_percentages_less_than_100(widths: &[Constraint]) {
    for w in widths {
        if let Constraint::Percentage(p) = w {
            assert!(
                *p <= 100,
                "Percentages should be between 0 and 100 inclusively."
            );
        }
    }
}

impl Styled for Table<'_> {
    type Item = Self;

    fn style(&self) -> Style {
        self.style
    }

    fn set_style<S: Into<Style>>(self, style: S) -> Self::Item {
        self.style(style)
    }
}

impl<'a, Item> FromIterator<Item> for Table<'a>
where
    Item: Into<Row<'a>>,
{
    /// Collects an iterator of rows into a table.
    ///
    /// When collecting from an iterator into a table, the user must provide the widths using
    /// `Table::widths` after construction.
    fn from_iter<Iter: IntoIterator<Item = Item>>(rows: Iter) -> Self {
        let widths: [Constraint; 0] = [];
        Self::new(rows, widths)
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;
    use alloc::{format, vec};

    use ratatui_core::layout::Constraint::*;
    use ratatui_core::style::{Color, Modifier, Style, Stylize};
    use ratatui_core::text::Line;
    use rstest::{fixture, rstest};

    use super::*;
    use crate::table::Cell;

    #[test]
    fn new() {
        let rows = [Row::new(vec![Cell::from("")])];
        let widths = [Constraint::Percentage(100)];
        let table = Table::new(rows.clone(), widths);
        assert_eq!(table.rows, rows);
        assert_eq!(table.header, None);
        assert_eq!(table.footer, None);
        assert_eq!(table.widths, widths);
        assert_eq!(table.column_spacing, 1);
        assert_eq!(table.row_spacing, 0);
        assert_eq!(table.block, None);
        assert_eq!(table.style, Style::default());
        assert_eq!(table.row_highlight_style, Style::default());
        assert_eq!(table.highlight_symbol, Text::default());
        assert_eq!(table.highlight_spacing, TableHighlightSpacing::WhenSelected);
        assert_eq!(table.flex, Flex::Start);
        assert_eq!(table.scroll_padding, 0);
    }

    #[test]
    fn default() {
        let table = Table::default();
        assert_eq!(table.rows, []);
        assert_eq!(table.header, None);
        assert_eq!(table.footer, None);
        assert_eq!(table.widths, []);
        assert_eq!(table.column_spacing, 1);
        assert_eq!(table.row_spacing, 0);
        assert_eq!(table.block, None);
        assert_eq!(table.style, Style::default());
        assert_eq!(table.row_highlight_style, Style::default());
        assert_eq!(table.highlight_symbol, Text::default());
        assert_eq!(table.highlight_spacing, TableHighlightSpacing::WhenSelected);
        assert_eq!(table.flex, Flex::Start);
        assert_eq!(table.scroll_padding, 0);
    }

    #[test]
    fn collect() {
        let table = (0..4)
            .map(|i| -> Row { (0..4).map(|j| format!("{i}*{j} = {}", i * j)).collect() })
            .collect::<Table>()
            .widths([Constraint::Percentage(25); 4]);

        let expected_rows: Vec<Row> = vec![
            Row::new(["0*0 = 0", "0*1 = 0", "0*2 = 0", "0*3 = 0"]),
            Row::new(["1*0 = 0", "1*1 = 1", "1*2 = 2", "1*3 = 3"]),
            Row::new(["2*0 = 0", "2*1 = 2", "2*2 = 4", "2*3 = 6"]),
            Row::new(["3*0 = 0", "3*1 = 3", "3*2 = 6", "3*3 = 9"]),
        ];

        assert_eq!(table.rows, expected_rows);
        assert_eq!(table.widths, [Constraint::Percentage(25); 4]);
    }

    #[test]
    fn widths() {
        let table = Table::default().widths([Constraint::Length(100)]);
        assert_eq!(table.widths, [Constraint::Length(100)]);

        // ensure that code that uses &[] continues to work as there is a large amount of code that
        // uses this pattern
        #[expect(clippy::needless_borrows_for_generic_args)]
        let table = Table::default().widths(&[Constraint::Length(100)]);
        assert_eq!(table.widths, [Constraint::Length(100)]);

        let table = Table::default().widths(vec![Constraint::Length(100)]);
        assert_eq!(table.widths, [Constraint::Length(100)]);

        // ensure that code that uses &some_vec continues to work as there is a large amount of code
        // that uses this pattern
        #[expect(clippy::needless_borrows_for_generic_args)]
        let table = Table::default().widths(&vec![Constraint::Length(100)]);
        assert_eq!(table.widths, [Constraint::Length(100)]);

        let table = Table::default().widths([100].into_iter().map(Constraint::Length));
        assert_eq!(table.widths, [Constraint::Length(100)]);
    }

    #[test]
    fn rows() {
        let rows = [Row::new(vec![Cell::from("")])];
        let table = Table::default().rows(rows.clone());
        assert_eq!(table.rows, rows);
    }

    #[test]
    fn column_spacing() {
        let table = Table::default().column_spacing(2);
        assert_eq!(table.column_spacing, 2);
    }

    #[test]
    fn row_spacing() {
        let table = Table::default().row_spacing(1);
        assert_eq!(table.row_spacing, 1);
    }

    #[test]
    fn block() {
        let block = Block::bordered().title("Table");
        let table = Table::default().block(block.clone());
        assert_eq!(table.block, Some(block));
    }

    #[test]
    fn header() {
        let header = Row::new(vec![Cell::from("")]);
        let table = Table::default().header(header.clone());
        assert_eq!(table.header, Some(header));
    }

    #[test]
    fn footer() {
        let footer = Row::new(vec![Cell::from("")]);
        let table = Table::default().footer(footer.clone());
        assert_eq!(table.footer, Some(footer));
    }

    #[test]
    #[expect(deprecated)]
    fn highlight_style() {
        let style = Style::default().red().italic();
        let table = Table::default().highlight_style(style);
        assert_eq!(table.row_highlight_style, style);
    }

    #[test]
    fn row_highlight_style() {
        let style = Style::default().red().italic();
        let table = Table::default().row_highlight_style(style);
        assert_eq!(table.row_highlight_style, style);
    }

    #[test]
    fn column_highlight_style() {
        let style = Style::default().red().italic();
        let table = Table::default().column_highlight_style(style);
        assert_eq!(table.column_highlight_style, style);
    }

    #[test]
    fn cell_highlight_style() {
        let style = Style::default().red().italic();
        let table = Table::default().cell_highlight_style(style);
        assert_eq!(table.cell_highlight_style, style);
    }

    #[test]
    fn highlight_symbol() {
        let table = Table::default().highlight_symbol(">>");
        assert_eq!(table.highlight_symbol, Text::from(">>"));
    }

    #[test]
    fn highlight_spacing() {
        let table = Table::default().highlight_spacing(TableHighlightSpacing::Always);
        assert_eq!(table.highlight_spacing, TableHighlightSpacing::Always);
    }

    #[test]
    fn scroll_padding() {
        let table = Table::default().scroll_padding(3);
        assert_eq!(table.scroll_padding, 3);
    }

    #[test]
    #[should_panic = "Percentages should be between 0 and 100 inclusively"]
    fn table_invalid_percentages() {
        let _ = Table::default().widths([Constraint::Percentage(110)]);
    }

    #[test]
    fn widths_conversions() {
        let array = [Constraint::Percentage(100)];
        let table = Table::new(Vec::<Row>::new(), array);
        assert_eq!(table.widths, [Constraint::Percentage(100)], "array");

        let array_ref = &[Constraint::Percentage(100)];
        let table = Table::new(Vec::<Row>::new(), array_ref);
        assert_eq!(table.widths, [Constraint::Percentage(100)], "array ref");

        let vec = vec![Constraint::Percentage(100)];
        let slice = vec.as_slice();
        let table = Table::new(Vec::<Row>::new(), slice);
        assert_eq!(table.widths, [Constraint::Percentage(100)], "slice");

        let vec = vec![Constraint::Percentage(100)];
        let table = Table::new(Vec::<Row>::new(), vec);
        assert_eq!(table.widths, [Constraint::Percentage(100)], "vec");

        let vec_ref = &vec![Constraint::Percentage(100)];
        let table = Table::new(Vec::<Row>::new(), vec_ref);
        assert_eq!(table.widths, [Constraint::Percentage(100)], "vec ref");
    }

    #[cfg(test)]
    mod state {
        use ratatui_core::buffer::Buffer;
        use ratatui_core::layout::{Constraint, Rect};
        use ratatui_core::widgets::StatefulWidget;

        use super::*;
        use crate::table::{Row, Table, TableState};

        #[fixture]
        fn table_buf() -> Buffer {
            Buffer::empty(Rect::new(0, 0, 10, 10))
        }

        #[rstest]
        fn test_list_state_empty_list(mut table_buf: Buffer) {
            let mut state = TableState::default();

            let rows: Vec<Row> = Vec::new();
            let widths = vec![Constraint::Percentage(100)];
            let table = Table::new(rows, widths);
            state.select_first();
            StatefulWidget::render(table, table_buf.area, &mut table_buf, &mut state);
            assert_eq!(state.selected, None);
            assert_eq!(state.selected_column, None);
        }

        #[rstest]
        fn test_list_state_single_item(mut table_buf: Buffer) {
            let mut state = TableState::default();

            let widths = vec![Constraint::Percentage(100)];

            let items = vec![Row::new(vec!["Item 1"])];
            let table = Table::new(items, widths);
            state.select_first();
            StatefulWidget::render(&table, table_buf.area, &mut table_buf, &mut state);
            assert_eq!(state.selected, Some(0));
            assert_eq!(state.selected_column, None);

            state.select_last();
            StatefulWidget::render(&table, table_buf.area, &mut table_buf, &mut state);
            assert_eq!(state.selected, Some(0));
            assert_eq!(state.selected_column, None);

            state.select_previous();
            StatefulWidget::render(&table, table_buf.area, &mut table_buf, &mut state);
            assert_eq!(state.selected, Some(0));
            assert_eq!(state.selected_column, None);

            state.select_next();
            StatefulWidget::render(&table, table_buf.area, &mut table_buf, &mut state);
            assert_eq!(state.selected, Some(0));
            assert_eq!(state.selected_column, None);

            let mut state = TableState::default();

            state.select_first_column();
            StatefulWidget::render(&table, table_buf.area, &mut table_buf, &mut state);
            assert_eq!(state.selected_column, Some(0));
            assert_eq!(state.selected, None);

            state.select_last_column();
            StatefulWidget::render(&table, table_buf.area, &mut table_buf, &mut state);
            assert_eq!(state.selected_column, Some(0));
            assert_eq!(state.selected, None);

            state.select_previous_column();
            StatefulWidget::render(&table, table_buf.area, &mut table_buf, &mut state);
            assert_eq!(state.selected_column, Some(0));
            assert_eq!(state.selected, None);

            state.select_next_column();
            StatefulWidget::render(&table, table_buf.area, &mut table_buf, &mut state);
            assert_eq!(state.selected_column, Some(0));
            assert_eq!(state.selected, None);
        }
    }

    #[cfg(test)]
    mod render {
        use ratatui_core::layout::Alignment;

        use super::*;

        #[test]
        fn render_empty_area() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 15, 3));
            let rows = vec![Row::new(vec!["Cell1", "Cell2"])];
            let table = Table::new(rows, vec![Constraint::Length(5); 2]);
            Widget::render(table, Rect::new(0, 0, 0, 0), &mut buf);
            assert_eq!(buf, Buffer::empty(Rect::new(0, 0, 15, 3)));
        }

        #[test]
        fn render_highlight_symbol_within_area() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 3, 1));
            let table =
                Table::new([Row::new(["a"])], [Constraint::Length(1)]).highlight_symbol(">>");
            let mut state = TableState::default().with_selected(Some(0));
            StatefulWidget::render(table, Rect::new(0, 0, 1, 1), &mut buf, &mut state);
            assert_eq!(buf, Buffer::with_lines([">  "]));
        }

        #[test]
        fn render_default() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 15, 3));
            let table = Table::default();
            Widget::render(table, Rect::new(0, 0, 15, 3), &mut buf);
            assert_eq!(buf, Buffer::empty(Rect::new(0, 0, 15, 3)));
        }

        #[test]
        fn render_with_block() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 15, 3));
            let rows = vec![
                Row::new(vec!["Cell1", "Cell2"]),
                Row::new(vec!["Cell3", "Cell4"]),
            ];
            let block = Block::bordered().title("Block");
            let table = Table::new(rows, vec![Constraint::Length(5); 2]).block(block);
            Widget::render(table, Rect::new(0, 0, 15, 3), &mut buf);
            #[rustfmt::skip]
            let expected = Buffer::with_lines([
                "┌Block────────┐",
                "│Cell1 Cell2  │",
                "└─────────────┘",
            ]);
            assert_eq!(buf, expected);
        }

        #[rstest]
        #[case(15, 5, vec![
                Row::new(vec![
                    Cell::new("Cell1").column_span(1),
                    Cell::new("Cell2").column_span(1),
                ]),
                Row::new(vec![
                    Cell::new("Cell3").column_span(1),
                    Cell::new("Cell4").column_span(1),
                ]),
            ],
            &Buffer::with_lines(["Cell1 Cell2    ", "Cell3 Cell4    "]))]
        #[case(15, 5, vec![
                Row::new(vec![
                    Cell::new("Cell1").column_span(0),
                    Cell::new("Cell2").column_span(1),
                ]),
                Row::new(vec![
                    Cell::new("Cell3").column_span(1),
                    Cell::new("Cell4").column_span(1),
                ]),
            ], &Buffer::with_lines(["Cell2          ", "Cell3 Cell4    "]))]
        #[case(15, 5, vec![
                Row::new(vec![
                    Cell::new("Cell1").column_span(2),
                    Cell::new("Cell2").column_span(1),
                ]),
                Row::new(vec![
                    Cell::new("Cell3").column_span(1),
                    Cell::new("Cell4").column_span(1),
                ]),
            ], &Buffer::with_lines(["Cell1          ", "Cell3 Cell4    "]))]
        fn test_colspans_2_cols<'rows, Rows>(
            #[case] width: u16,
            #[case] column_width: u16,
            #[case] rows: Rows,
            #[case] expected: &Buffer,
        ) where
            Rows: IntoIterator<Item = Row<'rows>>,
        {
            let mut buf = Buffer::empty(Rect::new(0, 0, width, 2));
            let table = Table::new(rows, [Constraint::Length(column_width); 2]);
            Widget::render(table, Rect::new(0, 0, width, 2), &mut buf);
            assert_eq!(buf, *expected);
        }

        #[rstest]
        #[case(17, 5, vec![
                Row::new(vec![
                    Cell::new("Cell1").column_span(2),
                    Cell::new("Cell2").column_span(1),
                ]),
                Row::new(vec![
                    Cell::new("Cell3").column_span(1),
                    Cell::new("Cell4").column_span(1),
                    Cell::new("Cell5").column_span(1),
                ]),
            ], &Buffer::with_lines(["Cell1       Cell2", "Cell3 Cell4 Cell5"]))]
        #[case(17, 5, vec![
                Row::new(vec![
                    Cell::new("Cell1").column_span(1),
                    Cell::new("Cell2").column_span(2),
                    Cell::new("Cell3").column_span(1),
                ]),
                Row::new(vec![
                    Cell::new("Cell4").column_span(1),
                    Cell::new("Cell5").column_span(1),
                    Cell::new("Cell6").column_span(1),
                ]),
            ], &Buffer::with_lines(["Cell1 Cell2      ", "Cell4 Cell5 Cell6"]))]
        #[case(15, 5, vec![
                Row::new(vec![
                    Cell::new("11111111111111111111").column_span(2),
                    Cell::new("22222222222222222222").column_span(1),
                ]),
                Row::new(vec![
                    Cell::new("33333333333333333333").column_span(1),
                    Cell::new("44444444444444444444").column_span(2),
                    Cell::new("55555555555555555555").column_span(1),
                ]),
            ], &Buffer::with_lines(["1111111111 2222", "3333 4444444444"]))]
        fn test_colspans_3_cols<'rows, Rows>(
            #[case] width: u16,
            #[case] column_width: u16,
            #[case] rows: Rows,
            #[case] expected: &Buffer,
        ) where
            Rows: IntoIterator<Item = Row<'rows>>,
        {
            let mut buf = Buffer::empty(Rect::new(0, 0, width, 2));
            let table = Table::new(rows, [Constraint::Length(column_width); 3]);
            Widget::render(table, Rect::new(0, 0, width, 2), &mut buf);
            assert_eq!(buf, *expected);
        }

        #[rstest]
        #[case::zero(0, "Z          ")]
        #[case::one(1, "ABC Z      ")]
        #[case::two(2, "ABCDEFG Z  ")]
        #[case::beyond_available(4, "ABCDEFG    ")]
        fn render_column_spans_in_header_and_footer(#[case] span: u16, #[case] expected: &str) {
            let row = Row::new([Cell::new("ABCDEFG").column_span(span), Cell::new("Z")]);
            let table = Table::new([row.clone()], [Constraint::Length(3); 3])
                .header(row.clone())
                .footer(row);
            let mut buf = Buffer::empty(Rect::new(0, 0, 11, 3));

            Widget::render(table, buf.area, &mut buf);

            assert_eq!(buf, Buffer::with_lines([expected; 3]));
        }

        #[test]
        fn render_column_spans_in_styled_offset_header_and_footer() {
            let row =
                Row::new([Cell::new("ABCDEFG").column_span(2).red(), Cell::new("Z")]).on_blue();
            let table = Table::new([row.clone()], [Constraint::Length(3); 3])
                .header(row.clone())
                .footer(row);
            let area = Rect::new(10, 5, 11, 3);
            let mut buf = Buffer::empty(area);
            let mut expected = Buffer::empty(area);
            expected.set_style(area, Style::new().on_blue());
            for y in 5..8 {
                expected.set_string(10, y, "ABCDEFG", Style::new().red());
                expected.set_string(18, y, "Z", Style::new());
            }

            Widget::render(table, area, &mut buf);

            assert_eq!(buf, expected);
        }

        #[test]
        fn render_with_header() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 15, 3));
            let header = Row::new(vec!["Head1", "Head2"]);
            let rows = vec![
                Row::new(vec!["Cell1", "Cell2"]),
                Row::new(vec!["Cell3", "Cell4"]),
            ];
            let table = Table::new(rows, [Constraint::Length(5); 2]).header(header);
            Widget::render(table, Rect::new(0, 0, 15, 3), &mut buf);
            #[rustfmt::skip]
            let expected = Buffer::with_lines([
                "Head1 Head2    ",
                "Cell1 Cell2    ",
                "Cell3 Cell4    ",
            ]);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_with_footer() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 15, 3));
            let footer = Row::new(vec!["Foot1", "Foot2"]);
            let rows = vec![
                Row::new(vec!["Cell1", "Cell2"]),
                Row::new(vec!["Cell3", "Cell4"]),
            ];
            let table = Table::new(rows, [Constraint::Length(5); 2]).footer(footer);
            Widget::render(table, Rect::new(0, 0, 15, 3), &mut buf);
            #[rustfmt::skip]
            let expected = Buffer::with_lines([
                "Cell1 Cell2    ",
                "Cell3 Cell4    ",
                "Foot1 Foot2    ",
            ]);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_with_header_and_footer() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 15, 3));
            let header = Row::new(vec!["Head1", "Head2"]);
            let footer = Row::new(vec!["Foot1", "Foot2"]);
            let rows = vec![Row::new(vec!["Cell1", "Cell2"])];
            let table = Table::new(rows, [Constraint::Length(5); 2])
                .header(header)
                .footer(footer);
            Widget::render(table, Rect::new(0, 0, 15, 3), &mut buf);
            #[rustfmt::skip]
            let expected = Buffer::with_lines([
                "Head1 Head2    ",
                "Cell1 Cell2    ",
                "Foot1 Foot2    ",
            ]);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_with_header_margin() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 15, 3));
            let header = Row::new(vec!["Head1", "Head2"]).bottom_margin(1);
            let rows = vec![
                Row::new(vec!["Cell1", "Cell2"]),
                Row::new(vec!["Cell3", "Cell4"]),
            ];
            let table = Table::new(rows, [Constraint::Length(5); 2]).header(header);
            Widget::render(table, Rect::new(0, 0, 15, 3), &mut buf);
            #[rustfmt::skip]
            let expected = Buffer::with_lines([
                "Head1 Head2    ",
                "               ",
                "Cell1 Cell2    ",
            ]);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_with_footer_margin() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 15, 3));
            let footer = Row::new(vec!["Foot1", "Foot2"]).top_margin(1);
            let rows = vec![Row::new(vec!["Cell1", "Cell2"])];
            let table = Table::new(rows, [Constraint::Length(5); 2]).footer(footer);
            Widget::render(table, Rect::new(0, 0, 15, 3), &mut buf);
            #[rustfmt::skip]
            let expected = Buffer::with_lines([
                "Cell1 Cell2    ",
                "               ",
                "Foot1 Foot2    ",
            ]);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_with_row_margin() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 15, 3));
            let rows = vec![
                Row::new(vec!["Cell1", "Cell2"]).bottom_margin(1),
                Row::new(vec!["Cell3", "Cell4"]),
            ];
            let table = Table::new(rows, [Constraint::Length(5); 2]);
            Widget::render(table, Rect::new(0, 0, 15, 3), &mut buf);
            #[rustfmt::skip]
            let expected = Buffer::with_lines([
                "Cell1 Cell2    ",
                "               ",
                "Cell3 Cell4    ",
            ]);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_with_row_spacing() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 15, 5));
            let rows = vec![
                Row::new(vec!["Cell1", "Cell2"]),
                Row::new(vec!["Cell3", "Cell4"]),
                Row::new(vec!["Cell5", "Cell6"]),
            ];
            let table = Table::new(rows, [Constraint::Length(5); 2]).row_spacing(1);
            Widget::render(table, Rect::new(0, 0, 15, 5), &mut buf);
            #[rustfmt::skip]
            let expected = Buffer::with_lines([
                "Cell1 Cell2    ",
                "               ",
                "Cell3 Cell4    ",
                "               ",
                "Cell5 Cell6    ",
            ]);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_with_row_spacing_scrolled_to_last_row() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 5, 5));
            let rows = vec![
                Row::new(vec!["Row 0"]),
                Row::new(vec!["Row 1"]),
                Row::new(vec!["Row 2"]),
                Row::new(vec!["Row 3"]),
            ];
            let table = Table::new(rows, [Constraint::Length(5)]).row_spacing(1);
            let mut state = TableState::new().with_selected(Some(3));
            StatefulWidget::render(table, Rect::new(0, 0, 5, 5), &mut buf, &mut state);
            assert_eq!(state.offset, 1);
            #[rustfmt::skip]
            let expected = Buffer::with_lines([
                "Row 1",
                "     ",
                "Row 2",
                "     ",
                "Row 3",
            ]);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_with_row_spacing_and_header_and_footer() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 15, 5));
            let header = Row::new(vec!["Head1", "Head2"]);
            let footer = Row::new(vec!["Foot1", "Foot2"]);
            let rows = vec![
                Row::new(vec!["Cell1", "Cell2"]),
                Row::new(vec!["Cell3", "Cell4"]),
            ];
            let table = Table::new(rows, [Constraint::Length(5); 2])
                .header(header)
                .footer(footer)
                .row_spacing(1);
            Widget::render(table, Rect::new(0, 0, 15, 5), &mut buf);
            #[rustfmt::skip]
            let expected = Buffer::with_lines([
                "Head1 Head2    ",
                "Cell1 Cell2    ",
                "               ",
                "Cell3 Cell4    ",
                "Foot1 Foot2    ",
            ]);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_with_row_spacing_and_row_margin() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 15, 4));
            let rows = vec![
                Row::new(vec!["Cell1", "Cell2"]).bottom_margin(1),
                Row::new(vec!["Cell3", "Cell4"]),
            ];
            let table = Table::new(rows, [Constraint::Length(5); 2]).row_spacing(1);
            Widget::render(table, Rect::new(0, 0, 15, 4), &mut buf);
            #[rustfmt::skip]
            let expected = Buffer::with_lines([
                "Cell1 Cell2    ",
                "               ",
                "               ",
                "Cell3 Cell4    ",
            ]);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_with_max_row_spacing_does_not_panic() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 15, 3));
            let rows = vec![
                Row::new(vec!["Cell1", "Cell2"]),
                Row::new(vec!["Cell3", "Cell4"]),
                Row::new(vec!["Cell5", "Cell6"]),
            ];
            let table = Table::new(rows, [Constraint::Length(5); 2]).row_spacing(u16::MAX);
            Widget::render(table, Rect::new(0, 0, 15, 3), &mut buf);
        }

        #[test]
        fn render_with_max_row_margin_does_not_panic() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 15, 3));
            let rows = vec![
                Row::new(vec!["Cell1", "Cell2"]),
                Row::new(vec!["Cell3", "Cell4"]).bottom_margin(u16::MAX),
                Row::new(vec!["Cell5", "Cell6"]),
            ];
            let table = Table::new(rows, [Constraint::Length(5); 2]);
            Widget::render(table, Rect::new(0, 0, 15, 3), &mut buf);
        }

        #[test]
        fn render_with_tall_row() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 23, 3));
            let rows = vec![
                Row::new(vec!["Cell1", "Cell2"]),
                Row::new(vec![
                    Text::raw("Cell3-Line1\nCell3-Line2\nCell3-Line3"),
                    Text::raw("Cell4-Line1\nCell4-Line2\nCell4-Line3"),
                ])
                .height(3),
            ];
            let table = Table::new(rows, [Constraint::Length(11); 2]);
            Widget::render(table, Rect::new(0, 0, 23, 3), &mut buf);
            #[rustfmt::skip]
            let expected = Buffer::with_lines([
                "Cell1       Cell2      ",
                "Cell3-Line1 Cell4-Line1",
                "Cell3-Line2 Cell4-Line2",
            ]);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_with_alignment() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 10, 3));
            let rows = vec![
                Row::new(vec![Line::from("Left").alignment(Alignment::Left)]),
                Row::new(vec![Line::from("Center").alignment(Alignment::Center)]),
                Row::new(vec![Line::from("Right").alignment(Alignment::Right)]),
            ];
            let table = Table::new(rows, [Percentage(100)]);
            Widget::render(table, Rect::new(0, 0, 10, 3), &mut buf);
            let expected = Buffer::with_lines(["Left      ", "  Center  ", "     Right"]);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_with_overflow_does_not_panic() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 20, 3));
            let table = Table::new(Vec::<Row>::new(), [Constraint::Min(20); 1])
                .header(Row::new([Line::from("").alignment(Alignment::Right)]))
                .footer(Row::new([Line::from("").alignment(Alignment::Right)]));
            Widget::render(table, Rect::new(0, 0, 20, 3), &mut buf);
        }

        #[test]
        fn render_with_selected_column_and_incorrect_width_count_does_not_panic() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 20, 3));
            let table = Table::new(
                vec![Row::new(vec!["Row1", "Row2", "Row3"])],
                [Constraint::Length(10); 1],
            );
            let mut state = TableState::new().with_selected_column(2);
            StatefulWidget::render(table, Rect::new(0, 0, 20, 3), &mut buf, &mut state);
        }

        #[test]
        fn render_with_selected() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 15, 3));
            let rows = vec![
                Row::new(vec!["Cell1", "Cell2"]),
                Row::new(vec!["Cell3", "Cell4"]),
            ];
            let table = Table::new(rows, [Constraint::Length(5); 2])
                .row_highlight_style(Style::new().red())
                .highlight_symbol(">>");
            let mut state = TableState::new().with_selected(Some(0));
            StatefulWidget::render(table, Rect::new(0, 0, 15, 3), &mut buf, &mut state);
            let expected = Buffer::with_lines([
                ">>Cell1 Cell2  ".red(),
                "  Cell3 Cell4  ".into(),
                "               ".into(),
            ]);
            assert_eq!(buf, expected);
        }

        /// A highlight symbol wider than the table must not be drawn over the block border.
        #[test]
        fn render_with_highlight_symbol_wider_than_table() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 5, 4));
            let rows = vec![Row::new(vec!["Cell1"]), Row::new(vec!["Cell2"])];
            let table = Table::new(rows, [Constraint::Length(5)])
                .highlight_symbol(">>>>")
                .block(Block::bordered());
            let mut state = TableState::new().with_selected(Some(0));
            StatefulWidget::render(table, buf.area, &mut buf, &mut state);
            let expected = Buffer::with_lines(["┌───┐", "│>>>│", "│   │", "└───┘"]);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_with_selected_column() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 15, 3));
            let rows = vec![
                Row::new(vec!["Cell1", "Cell2"]),
                Row::new(vec!["Cell3", "Cell4"]),
            ];
            let table = Table::new(rows, [Constraint::Length(5); 2])
                .column_highlight_style(Style::new().blue())
                .highlight_symbol(">>");
            let mut state = TableState::new().with_selected_column(Some(1));
            StatefulWidget::render(table, Rect::new(0, 0, 15, 3), &mut buf, &mut state);
            let expected = Buffer::with_lines::<[Line; 3]>([
                Line::from(vec![
                    "Cell1".into(),
                    " ".into(),
                    "Cell2".blue(),
                    "    ".into(),
                ]),
                Line::from(vec![
                    "Cell3".into(),
                    " ".into(),
                    "Cell4".blue(),
                    "    ".into(),
                ]),
                Line::from(vec!["      ".into(), "     ".blue(), "    ".into()]),
            ]);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_with_selected_cell() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 20, 4));
            let rows = vec![
                Row::new(vec!["Cell1", "Cell2", "Cell3"]),
                Row::new(vec!["Cell4", "Cell5", "Cell6"]),
                Row::new(vec!["Cell7", "Cell8", "Cell9"]),
            ];
            let table = Table::new(rows, [Constraint::Length(5); 3])
                .highlight_symbol(">>")
                .cell_highlight_style(Style::new().green());
            let mut state = TableState::new().with_selected_cell((1, 2));
            StatefulWidget::render(table, Rect::new(0, 0, 20, 4), &mut buf, &mut state);
            let expected = Buffer::with_lines::<[Line; 4]>([
                Line::from(vec!["  Cell1 ".into(), "Cell2 ".into(), "Cell3".into()]),
                Line::from(vec![">>Cell4 Cell5 ".into(), "Cell6".green(), " ".into()]),
                Line::from(vec!["  Cell7 ".into(), "Cell8 ".into(), "Cell9".into()]),
                Line::from(vec!["                    ".into()]),
            ]);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_with_selected_row_and_column() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 20, 4));
            let rows = vec![
                Row::new(vec!["Cell1", "Cell2", "Cell3"]),
                Row::new(vec!["Cell4", "Cell5", "Cell6"]),
                Row::new(vec!["Cell7", "Cell8", "Cell9"]),
            ];
            let table = Table::new(rows, [Constraint::Length(5); 3])
                .highlight_symbol(">>")
                .row_highlight_style(Style::new().red())
                .column_highlight_style(Style::new().blue());
            let mut state = TableState::new().with_selected(1).with_selected_column(2);
            StatefulWidget::render(table, Rect::new(0, 0, 20, 4), &mut buf, &mut state);
            let expected = Buffer::with_lines::<[Line; 4]>([
                Line::from(vec!["  Cell1 ".into(), "Cell2 ".into(), "Cell3".blue()]),
                Line::from(vec![">>Cell4 Cell5 ".red(), "Cell6".blue(), " ".red()]),
                Line::from(vec!["  Cell7 ".into(), "Cell8 ".into(), "Cell9".blue()]),
                Line::from(vec!["              ".into(), "     ".blue(), " ".into()]),
            ]);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_with_selected_row_and_column_and_cell() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 20, 4));
            let rows = vec![
                Row::new(vec!["Cell1", "Cell2", "Cell3"]),
                Row::new(vec!["Cell4", "Cell5", "Cell6"]),
                Row::new(vec!["Cell7", "Cell8", "Cell9"]),
            ];
            let table = Table::new(rows, [Constraint::Length(5); 3])
                .highlight_symbol(">>")
                .row_highlight_style(Style::new().red())
                .column_highlight_style(Style::new().blue())
                .cell_highlight_style(Style::new().green());
            let mut state = TableState::new().with_selected(1).with_selected_column(2);
            StatefulWidget::render(table, Rect::new(0, 0, 20, 4), &mut buf, &mut state);
            let expected = Buffer::with_lines::<[Line; 4]>([
                Line::from(vec!["  Cell1 ".into(), "Cell2 ".into(), "Cell3".blue()]),
                Line::from(vec![">>Cell4 Cell5 ".red(), "Cell6".green(), " ".red()]),
                Line::from(vec!["  Cell7 ".into(), "Cell8 ".into(), "Cell9".blue()]),
                Line::from(vec!["              ".into(), "     ".blue(), " ".into()]),
            ]);
            assert_eq!(buf, expected);
        }

        /// Note that this includes a regression test for a bug where the table would not render the
        /// correct rows when there is no selection.
        /// <https://github.com/ratatui/ratatui/issues/1179>
        #[rstest]
        #[case::no_selection(None, 50, ["50", "51", "52", "53", "54"])]
        #[case::selection_before_offset(20, 20, ["20", "21", "22", "23", "24"])]
        #[case::selection_immediately_before_offset(49, 49, ["49", "50", "51", "52", "53"])]
        #[case::selection_at_start_of_offset(50, 50, ["50", "51", "52", "53", "54"])]
        #[case::selection_at_end_of_offset(54, 50, ["50", "51", "52", "53", "54"])]
        #[case::selection_immediately_after_offset(55, 51, ["51", "52", "53", "54", "55"])]
        #[case::selection_after_offset(80, 76, ["76", "77", "78", "79", "80"])]
        fn render_with_selection_and_offset<T: Into<Option<usize>>>(
            #[case] selected_row: T,
            #[case] expected_offset: usize,
            #[case] expected_items: [&str; 5],
        ) {
            // render 100 rows offset at 50, with a selected row
            let rows = (0..100).map(|i| Row::new([i.to_string()]));
            let table = Table::new(rows, [Constraint::Length(2)]);
            let mut buf = Buffer::empty(Rect::new(0, 0, 2, 5));
            let mut state = TableState::new()
                .with_offset(50)
                .with_selected(selected_row.into());

            StatefulWidget::render(table.clone(), Rect::new(0, 0, 5, 5), &mut buf, &mut state);

            assert_eq!(buf, Buffer::with_lines(expected_items));
            assert_eq!(state.offset, expected_offset);
        }
    }

    // test how constraints interact with table column width allocation
    mod column_widths {
        use super::*;

        #[test]
        fn length_constraint() {
            // without selection, more than needed width
            let table = Table::default().widths([Length(4), Length(4)]);
            assert_eq!(
                table.get_column_widths(20, 0, 0),
                [Rect::new(0, 0, 4, 1), Rect::new(5, 0, 4, 1),]
            );

            // with selection, more than needed width
            let table = Table::default().widths([Length(4), Length(4)]);
            assert_eq!(
                table.get_column_widths(20, 3, 0),
                [Rect::new(3, 0, 4, 1), Rect::new(8, 0, 4, 1)]
            );

            // without selection, less than needed width
            let table = Table::default().widths([Length(4), Length(4)]);
            assert_eq!(
                table.get_column_widths(7, 0, 0),
                [Rect::new(0, 0, 3, 1), Rect::new(4, 0, 3, 1)]
            );

            // with selection, less than needed width
            // <--------7px-------->
            // ┌────────┐x┌────────┐
            // │ (3, 2) │x│ (6, 1) │
            // └────────┘x└────────┘
            // column spacing (i.e. `x`) is always prioritized
            let table = Table::default().widths([Length(4), Length(4)]);
            assert_eq!(
                table.get_column_widths(7, 3, 0),
                [Rect::new(3, 0, 2, 1), Rect::new(6, 0, 1, 1)]
            );
        }

        #[test]
        fn max_constraint() {
            // without selection, more than needed width
            let table = Table::default().widths([Max(4), Max(4)]);
            assert_eq!(
                table.get_column_widths(20, 0, 0),
                [Rect::new(0, 0, 4, 1), Rect::new(5, 0, 4, 1)]
            );

            // with selection, more than needed width
            let table = Table::default().widths([Max(4), Max(4)]);
            assert_eq!(
                table.get_column_widths(20, 3, 0),
                [Rect::new(3, 0, 4, 1), Rect::new(8, 0, 4, 1)]
            );

            // without selection, less than needed width
            let table = Table::default().widths([Max(4), Max(4)]);
            assert_eq!(
                table.get_column_widths(7, 0, 0),
                [Rect::new(0, 0, 3, 1), Rect::new(4, 0, 3, 1)]
            );

            // with selection, less than needed width
            let table = Table::default().widths([Max(4), Max(4)]);
            assert_eq!(
                table.get_column_widths(7, 3, 0),
                [Rect::new(3, 0, 2, 1), Rect::new(6, 0, 1, 1)]
            );
        }

        #[test]
        fn min_constraint() {
            // in its currently stage, the "Min" constraint does not grow to use the possible
            // available length and enabling "expand_to_fill" will just stretch the last
            // constraint and not split it with all available constraints

            // without selection, more than needed width
            let table = Table::default().widths([Min(4), Min(4)]);
            assert_eq!(
                table.get_column_widths(20, 0, 0),
                [Rect::new(0, 0, 10, 1), Rect::new(11, 0, 9, 1)]
            );

            // with selection, more than needed width
            let table = Table::default().widths([Min(4), Min(4)]);
            assert_eq!(
                table.get_column_widths(20, 3, 0),
                [Rect::new(3, 0, 8, 1), Rect::new(12, 0, 8, 1)]
            );

            // without selection, less than needed width
            // allocates spacer
            let table = Table::default().widths([Min(4), Min(4)]);
            assert_eq!(
                table.get_column_widths(7, 0, 0),
                [Rect::new(0, 0, 3, 1), Rect::new(4, 0, 3, 1)]
            );

            // with selection, less than needed width
            // always allocates selection and spacer
            let table = Table::default().widths([Min(4), Min(4)]);
            assert_eq!(
                table.get_column_widths(7, 3, 0),
                [Rect::new(3, 0, 2, 1), Rect::new(6, 0, 1, 1)]
            );
        }

        #[test]
        fn percentage_constraint() {
            // without selection, more than needed width
            let table = Table::default().widths([Percentage(30), Percentage(30)]);
            assert_eq!(
                table.get_column_widths(20, 0, 0),
                [Rect::new(0, 0, 6, 1), Rect::new(7, 0, 5, 1)]
            );

            // with selection, more than needed width
            let table = Table::default().widths([Percentage(30), Percentage(30)]);
            assert_eq!(
                table.get_column_widths(20, 3, 0),
                [Rect::new(3, 0, 5, 1), Rect::new(9, 0, 5, 1)]
            );

            // without selection, less than needed width
            let table = Table::default().widths([Percentage(30), Percentage(30)]);
            assert_eq!(
                table.get_column_widths(7, 0, 0),
                [Rect::new(0, 0, 2, 1), Rect::new(3, 0, 2, 1)]
            );

            // with selection, less than needed width
            let table = Table::default().widths([Percentage(30), Percentage(30)]);
            assert_eq!(
                table.get_column_widths(7, 3, 0),
                [Rect::new(3, 0, 1, 1), Rect::new(5, 0, 1, 1)]
            );
        }

        #[test]
        fn ratio_constraint() {
            // without selection, more than needed width
            let table = Table::default().widths([Ratio(1, 3), Ratio(1, 3)]);
            assert_eq!(
                table.get_column_widths(20, 0, 0),
                [Rect::new(0, 0, 6, 1), Rect::new(7, 0, 7, 1)]
            );

            // with selection, more than needed width
            let table = Table::default().widths([Ratio(1, 3), Ratio(1, 3)]);
            assert_eq!(
                table.get_column_widths(20, 3, 0),
                [Rect::new(3, 0, 5, 1), Rect::new(9, 0, 6, 1)]
            );

            // without selection, less than needed width
            let table = Table::default().widths([Ratio(1, 3), Ratio(1, 3)]);
            assert_eq!(
                table.get_column_widths(7, 0, 0),
                [Rect::new(0, 0, 2, 1), Rect::new(3, 0, 2, 1)]
            );

            // with selection, less than needed width
            let table = Table::default().widths([Ratio(1, 3), Ratio(1, 3)]);
            assert_eq!(
                table.get_column_widths(7, 3, 0),
                [Rect::new(3, 0, 1, 1), Rect::new(5, 0, 1, 1)]
            );
        }

        /// When more width is available than requested, the behavior is controlled by flex
        #[test]
        fn underconstrained_flex() {
            let table = Table::default().widths([Min(10), Min(10), Min(1)]);
            assert_eq!(
                table.get_column_widths(62, 0, 0),
                &[
                    Rect::new(0, 0, 20, 1),
                    Rect::new(21, 0, 20, 1),
                    Rect::new(42, 0, 20, 1)
                ]
            );

            let table = Table::default()
                .widths([Min(10), Min(10), Min(1)])
                .flex(Flex::Legacy);
            assert_eq!(
                table.get_column_widths(62, 0, 0),
                &[
                    Rect::new(0, 0, 10, 1),
                    Rect::new(11, 0, 10, 1),
                    Rect::new(22, 0, 40, 1)
                ]
            );

            let table = Table::default()
                .widths([Min(10), Min(10), Min(1)])
                .flex(Flex::SpaceBetween);
            assert_eq!(
                table.get_column_widths(62, 0, 0),
                &[
                    Rect::new(0, 0, 20, 1),
                    Rect::new(21, 0, 20, 1),
                    Rect::new(42, 0, 20, 1)
                ]
            );
        }

        #[test]
        fn underconstrained_segment_size() {
            let table = Table::default().widths([Min(10), Min(10), Min(1)]);
            assert_eq!(
                table.get_column_widths(62, 0, 0),
                &[
                    Rect::new(0, 0, 20, 1),
                    Rect::new(21, 0, 20, 1),
                    Rect::new(42, 0, 20, 1)
                ]
            );

            let table = Table::default()
                .widths([Min(10), Min(10), Min(1)])
                .flex(Flex::Legacy);
            assert_eq!(
                table.get_column_widths(62, 0, 0),
                &[
                    Rect::new(0, 0, 10, 1),
                    Rect::new(11, 0, 10, 1),
                    Rect::new(22, 0, 40, 1)
                ]
            );
        }

        #[test]
        fn no_constraint_with_rows() {
            let table = Table::default()
                .rows(vec![
                    Row::new(vec!["a", "b"]),
                    Row::new(vec!["c", "d", "e"]),
                ])
                // rows should get precedence over header
                .header(Row::new(vec!["f", "g"]))
                .footer(Row::new(vec!["h", "i"]))
                .column_spacing(0);
            assert_eq!(
                table.get_column_widths(30, 0, 3),
                &[
                    Rect::new(0, 0, 10, 1),
                    Rect::new(10, 0, 10, 1),
                    Rect::new(20, 0, 10, 1)
                ]
            );
        }

        #[test]
        fn no_constraint_with_header() {
            let table = Table::default()
                .rows(vec![])
                .header(Row::new(vec!["f", "g"]))
                .column_spacing(0);
            assert_eq!(
                table.get_column_widths(10, 0, 2),
                [Rect::new(0, 0, 5, 1), Rect::new(5, 0, 5, 1)]
            );
        }

        #[test]
        fn no_constraint_with_footer() {
            let table = Table::default()
                .rows(vec![])
                .footer(Row::new(vec!["h", "i"]))
                .column_spacing(0);
            assert_eq!(
                table.get_column_widths(10, 0, 2),
                [Rect::new(0, 0, 5, 1), Rect::new(5, 0, 5, 1)]
            );
        }

        #[track_caller]
        fn test_table_with_selection<'line, Lines>(
            highlight_spacing: TableHighlightSpacing,
            columns: u16,
            spacing: u16,
            selection: Option<usize>,
            expected: Lines,
        ) where
            Lines: IntoIterator,
            Lines::Item: Into<Line<'line>>,
        {
            let table = Table::default()
                .rows(vec![Row::new(vec!["ABCDE", "12345"])])
                .highlight_spacing(highlight_spacing)
                .highlight_symbol(">>>")
                .column_spacing(spacing);
            let area = Rect::new(0, 0, columns, 3);
            let mut buf = Buffer::empty(area);
            let mut state = TableState::default().with_selected(selection);
            StatefulWidget::render(table, area, &mut buf, &mut state);
            assert_eq!(buf, Buffer::with_lines(expected));
        }

        #[test]
        fn excess_area_highlight_symbol_and_column_spacing_allocation() {
            // no highlight_symbol rendered ever
            test_table_with_selection(
                TableHighlightSpacing::Never,
                15,   // width
                0,    // spacing
                None, // selection
                [
                    "ABCDE  12345   ", /* default layout is Flex::Start but columns length
                                        * constraints are calculated as `max_area / n_columns`,
                                        * i.e. they are distributed amongst available space */
                    "               ", // row 2
                    "               ", // row 3
                ],
            );

            let table = Table::default()
                .rows(vec![Row::new(vec!["ABCDE", "12345"])])
                .widths([5, 5])
                .column_spacing(0);
            let area = Rect::new(0, 0, 15, 3);
            let mut buf = Buffer::empty(area);
            Widget::render(table, area, &mut buf);
            let expected = Buffer::with_lines([
                "ABCDE12345     ", /* As reference, this is what happens when you manually
                                    * specify widths */
                "               ", // row 2
                "               ", // row 3
            ]);
            assert_eq!(buf, expected);

            // no highlight_symbol rendered ever
            test_table_with_selection(
                TableHighlightSpacing::Never,
                15,      // width
                0,       // spacing
                Some(0), // selection
                [
                    "ABCDE  12345   ", // row 1
                    "               ", // row 2
                    "               ", // row 3
                ],
            );

            // no highlight_symbol rendered because no selection is made
            test_table_with_selection(
                TableHighlightSpacing::WhenSelected,
                15,   // width
                0,    // spacing
                None, // selection
                [
                    "ABCDE  12345   ", // row 1
                    "               ", // row 2
                    "               ", // row 3
                ],
            );
            // highlight_symbol rendered because selection is made
            test_table_with_selection(
                TableHighlightSpacing::WhenSelected,
                15,      // width
                0,       // spacing
                Some(0), // selection
                [
                    ">>>ABCDE 12345 ", // row 1
                    "               ", // row 2
                    "               ", // row 3
                ],
            );

            // highlight_symbol always rendered even no selection is made
            test_table_with_selection(
                TableHighlightSpacing::Always,
                15,   // width
                0,    // spacing
                None, // selection
                [
                    "   ABCDE 12345 ", // row 1
                    "               ", // row 2
                    "               ", // row 3
                ],
            );

            // no highlight_symbol rendered because no selection is made
            test_table_with_selection(
                TableHighlightSpacing::Always,
                15,      // width
                0,       // spacing
                Some(0), // selection
                [
                    ">>>ABCDE 12345 ", // row 1
                    "               ", // row 2
                    "               ", // row 3
                ],
            );
        }

        #[expect(clippy::too_many_lines)]
        #[test]
        fn insufficient_area_highlight_symbol_and_column_spacing_allocation() {
            // column spacing is prioritized over every other constraint
            test_table_with_selection(
                TableHighlightSpacing::Never,
                10,   // width
                1,    // spacing
                None, // selection
                [
                    "ABCDE 1234", // spacing is prioritized and column is cut
                    "          ", // row 2
                    "          ", // row 3
                ],
            );
            test_table_with_selection(
                TableHighlightSpacing::WhenSelected,
                10,   // width
                1,    // spacing
                None, // selection
                [
                    "ABCDE 1234", // spacing is prioritized and column is cut
                    "          ", // row 2
                    "          ", // row 3
                ],
            );

            // this test checks that space for highlight_symbol space is always allocated.
            // this test also checks that space for column is allocated.
            //
            // Space for highlight_symbol is allocated first by splitting horizontal space
            // into highlight_symbol area and column area.
            // Then in a separate step, column widths are calculated.
            // column spacing is prioritized when column widths are calculated and last column here
            // ends up with just 1 wide
            test_table_with_selection(
                TableHighlightSpacing::Always,
                10,   // width
                1,    // spacing
                None, // selection
                [
                    "   ABC 123", // highlight_symbol and spacing are prioritized
                    "          ", // row 2
                    "          ", // row 3
                ],
            );

            // the following are specification tests
            test_table_with_selection(
                TableHighlightSpacing::Always,
                9,    // width
                1,    // spacing
                None, // selection
                [
                    "   ABC 12", // highlight_symbol and spacing are prioritized
                    "         ", // row 2
                    "         ", // row 3
                ],
            );
            test_table_with_selection(
                TableHighlightSpacing::Always,
                8,    // width
                1,    // spacing
                None, // selection
                [
                    "   AB 12", // highlight_symbol and spacing are prioritized
                    "        ", // row 2
                    "        ", // row 3
                ],
            );
            test_table_with_selection(
                TableHighlightSpacing::Always,
                7,    // width
                1,    // spacing
                None, // selection
                [
                    "   AB 1", // highlight_symbol and spacing are prioritized
                    "       ", // row 2
                    "       ", // row 3
                ],
            );

            let table = Table::default()
                .rows(vec![Row::new(vec!["ABCDE", "12345"])])
                .highlight_spacing(TableHighlightSpacing::Always)
                .flex(Flex::Legacy)
                .highlight_symbol(">>>")
                .column_spacing(1);
            let area = Rect::new(0, 0, 10, 3);
            let mut buf = Buffer::empty(area);
            Widget::render(table, area, &mut buf);
            // highlight_symbol and spacing are prioritized but columns are evenly distributed
            #[rustfmt::skip]
            let expected = Buffer::with_lines([
                "   ABCDE 1",
                "          ",
                "          ",
            ]);
            assert_eq!(buf, expected);

            let table = Table::default()
                .rows(vec![Row::new(vec!["ABCDE", "12345"])])
                .highlight_spacing(TableHighlightSpacing::Always)
                .flex(Flex::Start)
                .highlight_symbol(">>>")
                .column_spacing(1);
            let area = Rect::new(0, 0, 10, 3);
            let mut buf = Buffer::empty(area);
            Widget::render(table, area, &mut buf);
            // highlight_symbol and spacing are prioritized but columns are evenly distributed
            #[rustfmt::skip]
            let expected = Buffer::with_lines([
                "   ABC 123",
                "          ",
                "          ",
            ]);
            assert_eq!(buf, expected);

            test_table_with_selection(
                TableHighlightSpacing::Never,
                10,      // width
                1,       // spacing
                Some(0), // selection
                [
                    "ABCDE 1234", // spacing is prioritized
                    "          ",
                    "          ",
                ],
            );

            test_table_with_selection(
                TableHighlightSpacing::WhenSelected,
                10,      // width
                1,       // spacing
                Some(0), // selection
                [
                    ">>>ABC 123", // row 1
                    "          ", // row 2
                    "          ", // row 3
                ],
            );

            test_table_with_selection(
                TableHighlightSpacing::Always,
                10,      // width
                1,       // spacing
                Some(0), // selection
                [
                    ">>>ABC 123", // highlight column and spacing are prioritized
                    "          ", // row 2
                    "          ", // row 3
                ],
            );
        }

        #[test]
        fn insufficient_area_highlight_symbol_allocation_with_no_column_spacing() {
            test_table_with_selection(
                TableHighlightSpacing::Never,
                10,   // width
                0,    // spacing
                None, // selection
                [
                    "ABCDE12345", // row 1
                    "          ", // row 2
                    "          ", // row 3
                ],
            );
            test_table_with_selection(
                TableHighlightSpacing::WhenSelected,
                10,   // width
                0,    // spacing
                None, // selection
                [
                    "ABCDE12345", // row 1
                    "          ", // row 2
                    "          ", // row 3
                ],
            );
            // highlight symbol spacing is prioritized over all constraints
            // even if the constraints are fixed length
            // this is because highlight_symbol column is separated _before_ any of the constraint
            // widths are calculated
            test_table_with_selection(
                TableHighlightSpacing::Always,
                10,   // width
                0,    // spacing
                None, // selection
                [
                    "   ABCD123", // highlight column and spacing are prioritized
                    "          ", // row 2
                    "          ", // row 3
                ],
            );
            test_table_with_selection(
                TableHighlightSpacing::Never,
                10,      // width
                0,       // spacing
                Some(0), // selection
                [
                    "ABCDE12345", // row 1
                    "          ", // row 2
                    "          ", // row 3
                ],
            );
            test_table_with_selection(
                TableHighlightSpacing::WhenSelected,
                10,      // width
                0,       // spacing
                Some(0), // selection
                [
                    ">>>ABCD123", // highlight column and spacing are prioritized
                    "          ", // row 2
                    "          ", // row 3
                ],
            );
            test_table_with_selection(
                TableHighlightSpacing::Always,
                10,      // width
                0,       // spacing
                Some(0), // selection
                [
                    ">>>ABCD123", // highlight column and spacing are prioritized
                    "          ", // row 2
                    "          ", // row 3
                ],
            );
        }
    }

    #[test]
    fn stylize() {
        assert_eq!(
            Table::new(vec![Row::new(vec![Cell::from("")])], [Percentage(100)])
                .black()
                .on_white()
                .bold()
                .not_crossed_out()
                .style,
            Style::default()
                .fg(Color::Black)
                .bg(Color::White)
                .add_modifier(Modifier::BOLD)
                .remove_modifier(Modifier::CROSSED_OUT)
        );
    }

    #[rstest]
    #[case::no_columns(vec![], vec![], vec![], 0)]
    #[case::only_header(vec!["H1", "H2"], vec![], vec![], 2)]
    #[case::only_rows(
        vec![],
        vec![vec!["C1", "C2"], vec!["C1", "C2", "C3"]],
        vec![],
        3
    )]
    #[case::only_footer(vec![], vec![], vec!["F1", "F2", "F3", "F4"], 4)]
    #[case::rows_longer(
        vec!["H1", "H2", "H3", "H4"],
        vec![vec!["C1", "C2"],vec!["C1", "C2", "C3"]],
        vec!["F1", "F2"],
        4
    )]
    #[case::rows_longer(
        vec!["H1", "H2"],
        vec![vec!["C1", "C2"], vec!["C1", "C2", "C3", "C4"]],
        vec!["F1", "F2"],
        4
    )]
    #[case::footer_longer(
        vec!["H1", "H2"],
        vec![vec!["C1", "C2"], vec!["C1", "C2", "C3"]],
        vec!["F1", "F2", "F3", "F4"],
        4
    )]

    fn column_count(
        #[case] header: Vec<&str>,
        #[case] rows: Vec<Vec<&str>>,
        #[case] footer: Vec<&str>,
        #[case] expected: usize,
    ) {
        let header = Row::new(header);
        let footer = Row::new(footer);
        let rows: Vec<Row> = rows.into_iter().map(Row::new).collect();
        let table = Table::new(rows, Vec::<Constraint>::new())
            .header(header)
            .footer(footer);
        let column_count = table.column_count();
        assert_eq!(column_count, expected);
    }

    #[test]
    fn render_in_minimal_buffer() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 1, 1));
        let rows = vec![
            Row::new(vec!["Cell1", "Cell2", "Cell3"]),
            Row::new(vec!["Cell4", "Cell5", "Cell6"]),
        ];
        let table = Table::new(rows, [Constraint::Length(10); 3])
            .header(Row::new(vec!["Header1", "Header2", "Header3"]))
            .footer(Row::new(vec!["Footer1", "Footer2", "Footer3"]));
        // This should not panic, even if the buffer is too small to render the table.
        Widget::render(table, buffer.area, &mut buffer);
        assert_eq!(buffer, Buffer::with_lines([" "]));
    }

    #[test]
    fn render_in_zero_size_buffer() {
        let mut buffer = Buffer::empty(Rect::ZERO);
        let rows = vec![
            Row::new(vec!["Cell1", "Cell2", "Cell3"]),
            Row::new(vec!["Cell4", "Cell5", "Cell6"]),
        ];
        let table = Table::new(rows, [Constraint::Length(10); 3])
            .header(Row::new(vec!["Header1", "Header2", "Header3"]))
            .footer(Row::new(vec!["Footer1", "Footer2", "Footer3"]));
        // This should not panic, even if the buffer has zero size.
        Widget::render(table, buffer.area, &mut buffer);
    }

    #[test]
    fn get_area_for_column_span_one_no_more_columns() {
        let columns = [];
        let column_span = Table::get_cell_area(&mut columns.iter(), 1);
        assert!(column_span.is_none());
    }

    #[test]
    fn get_area_for_column_span_two_no_more_columns() {
        let columns = [];
        let column_span = Table::get_cell_area(&mut columns.iter(), 2);
        assert!(column_span.is_none());
    }

    #[rstest]
    #[case::one_column(1, 1, "ab XY")]
    #[case::two_columns(2, 1, "abcde XY")]
    #[case::three_columns(3, 1, "abcdefgh XY")]
    #[case::all_columns(4, 1, "abcdefghijk")]
    #[case::more_than_all_columns(5, 1, "abcdefghijk")]
    #[case::two_columns_wide_gap(2, 2, "abcdef  XY")]
    #[case::three_columns_wide_gap(3, 2, "abcdefghij  XY")]
    fn column_span_covers_gaps(#[case] span: u16, #[case] spacing: u16, #[case] expected: &str) {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 14, 1));
        let row = Row::new([
            Cell::new("abcdefghijklmn").column_span(span),
            Cell::new("XY"),
        ]);
        let table = Table::new([row], [2; 4]).column_spacing(spacing);
        Widget::render(table, buffer.area, &mut buffer);
        assert_eq!(buffer, Buffer::with_lines([format!("{expected:14}")]));
    }

    #[rstest]
    #[case(
        TableHighlightSpacing::Always,
        15,   // width
        1,    // spacing
        None, // selection
        [
            Cell::new("ABCDEFGHIJK").column_span(2),
            Cell::new("12345678901"),
            Cell::new("XYZXYZXYZXY"),
        ],
        [
            "   ABCDEFGH 123",
            "               ", // row 2
            "               ", // row 3
        ])]
    #[case(
        TableHighlightSpacing::Always,
        15,      // width
        1,       // spacing
        Some(0), // selection
        [
            Cell::new("ABCDEFGHIJK").column_span(2),
            Cell::new("12345678901"),
            Cell::new("XYZXYZXYZXY"),
        ],
        [
            ">>>ABCDEFGH 123",
            "               ", // row 2
            "               ", // row 3
        ])]
    #[case(
        TableHighlightSpacing::WhenSelected,
        15,   // width
        1,    // spacing
        None, // selection
        [
            Cell::new("ABCDEFGHIJK").column_span(2),
            Cell::new("12345678901"),
            Cell::new("XYZXYZXYZXY"),
        ],
        [
            "ABCDEFGHIJ 1234",
            "               ", // row 2
            "               ", // row 3
        ])]
    #[case(
        TableHighlightSpacing::WhenSelected,
        15,      // width
        1,       // spacing
        Some(0), // selection
        [
            Cell::new("ABCDEFGHIJK").column_span(2),
            Cell::new("12345678901"),
            Cell::new("XYZXYZXYZXY"),
        ],
        [
            ">>>ABCDEFGH 123",
            "               ", // row 2
            "               ", // row 3
        ])]
    fn test_table_with_selection_and_column_spans<'line, 'cell, Lines, Cells>(
        #[case] highlight_spacing: TableHighlightSpacing,
        #[case] columns: u16,
        #[case] spacing: u16,
        #[case] selection: Option<usize>,
        #[case] cells: Cells,
        #[case] expected: Lines,
    ) where
        Cells: IntoIterator,
        Cells::Item: Into<Cell<'cell>>,
        Lines: IntoIterator,
        Lines::Item: Into<Line<'line>>,
    {
        let table = Table::default()
            .rows(vec![Row::new(cells)])
            .highlight_spacing(highlight_spacing)
            .highlight_symbol(">>>")
            .column_spacing(spacing);
        let area = Rect::new(0, 0, columns, 3);
        let mut buf = Buffer::empty(area);
        let mut state = TableState::default().with_selected(selection);
        StatefulWidget::render(table, area, &mut buf, &mut state);
        assert_eq!(buf, Buffer::with_lines(expected));
    }

    #[cfg(test)]
    mod scroll_padding_tests {
        use ratatui_core::buffer::Buffer;
        use ratatui_core::layout::{Constraint, Rect};
        use ratatui_core::text::Line;
        use ratatui_core::widgets::StatefulWidget;
        use rstest::rstest;

        use super::*;
        use crate::table::{Row, Table, TableState};

        #[rstest]
        #[case::padding_scroll_down(
            4, // Render Area Height
            0, // Offset
            1, // Padding
            Some(3), // Selected
            1, // Expected offset
            Some(3), // Expected selected
        )]
        #[case::padding_scroll_up(
            4, // Render Area Height
            4, // Offset
            1, // Padding
            Some(2), // Selected
            1, // Expected offset
            Some(2), // Expected selected
        )]
        #[case::no_padding_offset_behavior(
            5, // Render Area Height
            2, // Offset
            0, // Padding
            Some(3), // Selected
            2, // Expected offset
            Some(3), // Expected selected
        )]
        #[case::padding_two_before(
            5, // Render Area Height
            2, // Offset
            2, // Padding
            Some(3), // Selected
            1, // Expected offset
            Some(3), // Expected selected
        )]
        #[case::padding_keep_selected_visible(
            4, // Render Area Height
            0, // Offset
            4, // Padding
            Some(1), // Selected
            0, // Expected offset
            Some(1), // Expected selected
        )]
        #[case::no_selection_no_padding(
            4, // Render Area Height
            2, // Offset
            1, // Padding
            None, // Selected
            2, // Expected offset
            None, // Expected selected
        )]
        #[case::maximum_padding_when_all_rows_fit(
            6, // Render Area Height
            0, // Offset
            usize::MAX, // Padding
            Some(3), // Selected
            0, // Expected offset
            Some(3), // Expected selected
        )]
        #[case::maximum_padding_when_rows_do_not_fit(
            4, // Render Area Height
            0, // Offset
            usize::MAX, // Padding
            Some(3), // Selected
            1, // Expected offset
            Some(3), // Expected selected
        )]
        fn with_padding(
            #[case] render_height: u16,
            #[case] offset: usize,
            #[case] padding: usize,
            #[case] selected: Option<usize>,
            #[case] expected_offset: usize,
            #[case] expected_selected: Option<usize>,
        ) {
            let rows = (0..6).map(|i| Row::new(vec![format!("Row {i}")]));
            let widths = [Constraint::Length(10)];
            let table = Table::new(rows, widths).scroll_padding(padding);
            let mut buf = Buffer::empty(Rect::new(0, 0, 10, render_height));
            let mut state = TableState::new()
                .with_offset(offset)
                .with_selected(selected);
            StatefulWidget::render(table, buf.area, &mut buf, &mut state);
            assert_eq!(state.offset, expected_offset, "offset mismatch");
            assert_eq!(state.selected, expected_selected, "selected mismatch");
        }

        /// If there isn't enough room for the selected item and the requested padding the table
        /// can jump up and down every frame if something isn't done about it. This tests to make
        /// sure that isn't happening.
        #[test]
        fn padding_flicker() {
            let rows = (0..8).map(|i| Row::new(vec![format!("Row {i}")]));
            let widths = [Constraint::Length(10)];
            let table = Table::new(rows, widths).scroll_padding(3);
            let mut buf = Buffer::empty(Rect::new(0, 0, 10, 5));
            let mut state = TableState::new().with_offset(2).with_selected(Some(4));

            StatefulWidget::render(&table, buf.area, &mut buf, &mut state);
            let offset_after_render = state.offset();

            StatefulWidget::render(&table, buf.area, &mut buf, &mut state);
            assert_eq!(
                offset_after_render,
                state.offset(),
                "offset should remain stable across renders"
            );
        }

        /// Test that scroll padding works correctly with rows of inconsistent heights
        #[test]
        fn padding_inconsistent_row_heights() {
            let rows = vec![
                Row::new(vec!["Row 0"]),
                Row::new(vec!["Row 1"]),
                Row::new(vec!["Row 2"]),
                Row::new(vec!["Row 3"]),
                Row::new(vec!["Row 4"]).height(3),
                Row::new(vec!["Row 5"]),
            ];
            let widths = [Constraint::Length(10)];
            let table = Table::new(rows, widths).scroll_padding(1);
            let mut buf = Buffer::empty(Rect::new(0, 0, 10, 3));
            let mut state = TableState::new().with_offset(0).with_selected(Some(3));

            StatefulWidget::render(table, buf.area, &mut buf, &mut state);

            // With padding=1, the padding for the tall row 4 after selected row 3 cannot
            // fit, so padding is reduced and selected row 3 should still be visible
            assert!(state.offset <= 3, "selected row should be visible");
        }

        /// Test that scroll padding works correctly with rows that have bottom margins
        #[test]
        fn padding_with_row_margins() {
            let rows = vec![
                Row::new(vec!["Row 0"]).bottom_margin(1),
                Row::new(vec!["Row 1"]).bottom_margin(1),
                Row::new(vec!["Row 2"]).bottom_margin(1),
                Row::new(vec!["Row 3"]).bottom_margin(1),
                Row::new(vec!["Row 4"]).bottom_margin(1),
                Row::new(vec!["Row 5"]),
            ];
            let widths = [Constraint::Length(10)];
            let table = Table::new(rows, widths).scroll_padding(1);
            let mut buf = Buffer::empty(Rect::new(0, 0, 10, 6));
            let mut state = TableState::new().with_offset(0).with_selected(Some(4));

            StatefulWidget::render(table, buf.area, &mut buf, &mut state);

            // Each row takes 2 lines (height=1 + bottom_margin=1), area has 6 lines
            // => 3 rows fit. With padding=1, row 3 should be visible above row 4
            assert!(state.offset <= 3, "offset should allow padding row to show");
        }

        /// Rendering test: verify the actual buffer output with scroll padding
        #[rstest]
        #[case::basic_padding(
            4,
            0,
            1,
            Some(3),
            [
                "Row 1     ",
                "Row 2     ",
                "Row 3     ",
                "Row 4     ",
            ]
        )]
        #[case::padding_at_top(
            4,
            4,
            1,
            Some(2),
            [
                "Row 1     ",
                "Row 2     ",
                "Row 3     ",
                "Row 4     ",
            ]
        )]
        #[case::no_padding(
            4,
            0,
            0,
            Some(5),
            [
                "Row 2     ",
                "Row 3     ",
                "Row 4     ",
                "Row 5     ",
            ]
        )]
        fn render_with_padding<'line, Lines>(
            #[case] render_height: u16,
            #[case] offset: usize,
            #[case] padding: usize,
            #[case] selected: Option<usize>,
            #[case] expected: Lines,
        ) where
            Lines: IntoIterator,
            Lines::Item: Into<Line<'line>>,
        {
            let rows = (0..6).map(|i| Row::new(vec![format!("Row {i}")]));
            let widths = [Constraint::Length(10)];
            let table = Table::new(rows, widths).scroll_padding(padding);
            let mut buf = Buffer::empty(Rect::new(0, 0, 10, render_height));
            let mut state = TableState::new()
                .with_offset(offset)
                .with_selected(selected);
            StatefulWidget::render(table, buf.area, &mut buf, &mut state);
            assert_eq!(buf, Buffer::with_lines(expected));
        }
    }

    #[rstest]
    fn render_table_outside_buffer_is_noop(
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
        Widget::render(
            Table::new(
                [Row::new(["one", "two"])],
                [Constraint::Length(5), Constraint::Length(5)],
            ),
            area,
            &mut buf,
        );
        assert_eq!(buf, expected, "rendering into {area:?}");
    }

    #[test]
    fn render_table_clips_to_offset_buffer() {
        let area = Rect::new(10, 10, 30, 8);
        let mut buf = Buffer::empty(area);
        let mut expected = Buffer::empty(area);
        let widget = Table::new(
            [Row::new(["one", "two"])],
            [Constraint::Length(5), Constraint::Length(5)],
        );
        Widget::render(&widget, Rect::new(9, 9, 40, 10), &mut buf);
        Widget::render(&widget, area, &mut expected);
        assert_eq!(buf, expected);
        assert_ne!(buf, Buffer::empty(area));
    }

    #[rstest]
    #[case::max_height([Row::new(["a"]).height(u16::MAX), Row::new(["b"])], ["a", " "])]
    #[case::max_height_on_partial_row([Row::new(["a"]), Row::new(["b"]).height(u16::MAX)], ["a", "b"])]
    #[case::max_top_margin([Row::new(["a"]).top_margin(u16::MAX), Row::new(["b"])], [" ", " "])]
    #[case::max_bottom_margin([Row::new(["a"]).bottom_margin(u16::MAX), Row::new(["b"])], ["a", " "])]
    #[case::max_bottom_margin_on_second_row([Row::new(["a"]), Row::new(["b"]).bottom_margin(u16::MAX)], ["a", "b"])]
    fn extreme_row_sizes(#[case] rows: [Row; 2], #[case] expected: [&str; 2]) {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 1, 3));
        let table = Table::new(rows, [1]);
        Widget::render(table, Rect::new(0, 1, 1, 2), &mut buffer);
        assert_eq!(buffer, Buffer::with_lines([" ", expected[0], expected[1]]));
    }

    /// These flex modes make the gap between columns wider than the column spacing.
    #[rstest]
    #[case::space_between(Flex::SpaceBetween, ["abc            def", "abcdefghijklmnopqr"])]
    #[case::space_around(Flex::SpaceAround, ["   abc      def   ", "   abcdefghijkl   "])]
    #[case::space_evenly(Flex::SpaceEvenly, ["    abc    def    ", "    abcdefghij    "])]
    fn column_span_covers_flex_gaps(#[case] flex: Flex, #[case] expected: [&str; 2]) {
        let spanned = Cell::new("abcdefghijklmnopqr").column_span(2);
        let rows = [Row::new(["abc", "def"]), Row::new([spanned])];
        let table = Table::new(rows, [3; 2]).flex(flex);
        let mut buffer = Buffer::empty(Rect::new(0, 0, 18, 2));
        Widget::render(table, buffer.area, &mut buffer);
        assert_eq!(buffer, Buffer::with_lines(expected));
    }

    #[test]
    fn tall_row_stays_inside_table() {
        let mut buffer = Buffer::with_lines(["x", "x", "x"]);
        let row = Row::new(["a\nb\nc"]).height(3);
        let table = Table::new([row], [1]);
        Widget::render(table, Rect::new(0, 0, 1, 2), &mut buffer);
        assert_eq!(buffer, Buffer::with_lines(["a", "b", "x"]));
    }

    #[rstest]
    fn column_span_stays_inside_table(#[values(8, u16::MAX)] spacing: u16) {
        let mut buffer = Buffer::with_lines(["xxxxxxxxxx"]);
        let row = Row::new([Cell::new("ABCDEFGHIJ").column_span(2)]);
        let table = Table::new([row], [3; 2]).column_spacing(spacing);
        Widget::render(table, Rect::new(0, 0, 5, 1), &mut buffer);
        assert_eq!(buffer, Buffer::with_lines(["ABCDExxxxx"]));
    }

    #[rstest]
    #[case::bottom_margin_may_be_cut_off([Row::new(["a"]).height(2), Row::new(["b"]).height(2).bottom_margin(1)], 0)]
    #[case::row_may_not_be_cut_off([Row::new(["a"]).height(3), Row::new(["b"]).height(2)], 1)]
    fn scrolls_only_when_selected_row_does_not_fit(#[case] rows: [Row; 2], #[case] offset: usize) {
        let table = Table::new(rows, [1]);
        let mut buffer = Buffer::empty(Rect::new(0, 0, 1, 4));
        let mut state = TableState::new().with_selected(1);
        StatefulWidget::render(table, buffer.area, &mut buffer, &mut state);
        assert_eq!(state.offset(), offset);
    }

    #[test]
    fn row_margins_inside_border() {
        let rows = [
            Row::new(["a"]).top_margin(1),
            Row::new(["b"]).bottom_margin(1),
            Row::new(["c"]).top_margin(1),
        ];
        let table = Table::new(rows, [3]).block(Block::bordered());
        let mut buffer = Buffer::empty(Rect::new(0, 0, 5, 8));
        Widget::render(table, buffer.area, &mut buffer);
        let expected = [
            "┌───┐",
            "│   │",
            "│a  │",
            "│b  │",
            "│   │",
            "│   │",
            "│c  │",
            "└───┘",
        ];
        assert_eq!(buffer, Buffer::with_lines(expected));
    }

    #[test]
    fn column_highlight_inside_border() {
        let rows = [Row::new(["a", "b"])];
        let table = Table::new(rows, [1; 2])
            .block(Block::bordered())
            .column_highlight_style(Style::new().red());
        let mut buffer = Buffer::empty(Rect::new(0, 0, 5, 4));
        let mut state = TableState::new().with_selected_column(1);
        StatefulWidget::render(table, buffer.area, &mut buffer, &mut state);

        let mut expected = Buffer::with_lines(["┌───┐", "│a b│", "│   │", "└───┘"]);
        expected.set_style(Rect::new(3, 1, 1, 2), Style::new().red());
        assert_eq!(buffer, expected);
    }

    #[test]
    fn render_highlight_symbol_wider_than_u16_max() {
        let area = Rect::new(0, 0, 5, 1);
        let mut buf = Buffer::empty(area);
        let symbol = ">".repeat(usize::from(u16::MAX) + 1);
        let rows = [Row::new(["row0"])];
        let table = Table::new(rows, [5]).highlight_symbol(symbol);
        let mut state = TableState::new().with_selected(0);
        StatefulWidget::render(table, area, &mut buf, &mut state);
        assert_eq!(buf, Buffer::with_lines([">>>>>"]));
    }

    #[test]
    fn render_table_near_u16_max_coordinates() {
        let area = Rect::new(u16::MAX - 5, u16::MAX - 2, 5, 2);
        let mut buf = Buffer::empty(area);
        let rows = [Row::new(["ab", "cd"]).height(u16::MAX)];
        let table = Table::new(rows, [2, 2]);
        let mut state = TableState::new().with_selected_cell((0, 1));
        StatefulWidget::render(table, area, &mut buf, &mut state);
        let mut expected = Buffer::empty(area);
        expected.set_string(area.x, area.y, "ab cd", Style::default());
        assert_eq!(buf, expected);
    }
}
