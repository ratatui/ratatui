#![warn(missing_docs)]
use alloc::borrow::{Cow, ToOwned};
use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use unicode_width::UnicodeWidthStr;

use crate::buffer::Buffer;
use crate::layout::{Alignment, Rect};
use crate::style::{Style, Styled};
use crate::text::line::into_single_line;
use crate::text::{Line, Overflow, Span};
use crate::widgets::Widget;

/// A string split over one or more lines.
///
/// [`Text`] is used wherever text is displayed in the terminal and represents one or more [`Line`]s
/// of text. When a [`Text`] is rendered, each line is rendered as a single line of text from top to
/// bottom of the area. The text can be styled and aligned.
///
/// # Constructor Methods
///
/// - [`Text::raw`] creates a `Text` (potentially multiple lines) with no style.
/// - [`Text::styled`] creates a `Text` (potentially multiple lines) with a style.
/// - [`Text::default`] creates a `Text` with empty content and the default style.
///
/// # Conversion Methods
///
/// - [`Text::from`] creates a `Text` from a `String`.
/// - [`Text::from`] creates a `Text` from a `&str`.
/// - [`Text::from`] creates a `Text` from a `Cow<str>`.
/// - [`Text::from`] creates a `Text` from a [`Span`].
/// - [`Text::from`] creates a `Text` from a [`Line`].
/// - [`Text::from`] creates a `Text` from a `Vec<Line>`.
/// - [`Text::from`] creates a `Text` from a `&[Into<Line>]`.
/// - [`Text::from`] creates a `Text` that borrows the content of a `&Text`.
/// - [`Text::from_iter`] creates a `Text` from an iterator of items that can be converted into
///   `Line`.
/// - [`Text::into_owned`] converts a `Text` into a `Text<'static>` that owns its content.
///
/// To build a `Text` from a string that contains ANSI escape sequences, use the [`ansi-to-tui`]
/// crate. See [the module docs](crate::text#ansi-escape-sequences) for why the sequences are not
/// interpreted directly.
///
/// [`ansi-to-tui`]: https://crates.io/crates/ansi-to-tui
///
/// # Setter Methods
///
/// These methods are fluent setters. They return a `Text` with the property set.
///
/// - [`Text::style`] sets the style of this `Text`.
/// - [`Text::alignment`] sets the alignment for this `Text`.
/// - [`Text::left_aligned`] sets the alignment to [`Alignment::Left`].
/// - [`Text::centered`] sets the alignment to [`Alignment::Center`].
/// - [`Text::right_aligned`] sets the alignment to [`Alignment::Right`].
/// - [`Text::overflow`] sets what each line shows where it is cut off.
///
/// # Iteration Methods
///
/// - [`Text::iter`] returns an iterator over the lines of the text.
/// - [`Text::iter_mut`] returns an iterator that allows modifying each line.
/// - [`Text::into_iter`] returns an iterator over the lines of the text.
///
/// # Other Methods
///
/// - [`Text::width`] returns the max width of all the lines.
/// - [`Text::height`] returns the height.
/// - [`Text::patch_style`] patches the style of this `Text`, adding modifiers from the given style.
/// - [`Text::reset_style`] resets the style of the `Text`.
/// - [`Text::push_line`] adds a line to the text.
/// - [`Text::push_span`] adds a span to the last line of the text.
///
/// # Examples
///
/// ## Creating Text
///
/// A [`Text`], like a [`Line`], can be constructed using one of the many `From` implementations or
/// via the [`Text::raw`] and [`Text::styled`] methods. Helpfully, [`Text`] also implements
/// [`core::iter::Extend`] which enables the concatenation of several [`Text`] blocks.
///
/// ```rust
/// use std::borrow::Cow;
/// use std::iter;
///
/// use ratatui_core::style::{Color, Modifier, Style, Stylize};
/// use ratatui_core::text::{Line, Span, Text};
///
/// let style = Style::new().yellow().italic();
/// let text = Text::raw("The first line\nThe second line").style(style);
/// let text = Text::styled("The first line\nThe second line", style);
/// let text = Text::styled(
///     "The first line\nThe second line",
///     (Color::Yellow, Modifier::ITALIC),
/// );
///
/// let text = Text::from("The first line\nThe second line");
/// let text = Text::from(String::from("The first line\nThe second line"));
/// let text = Text::from(Cow::Borrowed("The first line\nThe second line"));
/// let text = Text::from(Span::styled("The first line\nThe second line", style));
/// let text = Text::from(Line::from("The first line"));
/// let text = Text::from(vec![
///     Line::from("The first line"),
///     Line::from("The second line"),
/// ]);
/// let text = Text::from_iter(iter::once("The first line").chain(iter::once("The second line")));
///
/// let mut text = Text::default();
/// text.extend(vec![
///     Line::from("The first line"),
///     Line::from("The second line"),
/// ]);
/// text.extend(Text::from("The third line\nThe fourth line"));
/// ```
///
/// ## Styling Text
///
/// The text's [`Style`] is used by the rendering widget to determine how to style the text. Each
/// [`Line`] in the text will be styled with the [`Style`] of the text, and then with its own
/// [`Style`]. `Text` also implements [`Styled`] which means you can use the methods of the
/// [`Stylize`] trait.
///
/// ```rust
/// use ratatui_core::style::{Color, Modifier, Style, Stylize};
/// use ratatui_core::text::{Line, Text};
///
/// let text = Text::from("The first line\nThe second line").style(Style::new().yellow().italic());
/// let text = Text::from("The first line\nThe second line")
///     .yellow()
///     .italic();
/// let text = Text::from(vec![
///     Line::from("The first line").yellow(),
///     Line::from("The second line").yellow(),
/// ])
/// .italic();
/// ```
///
/// ## Aligning Text
/// The text's [`Alignment`] can be set using [`Text::alignment`] or the related helper methods.
/// Lines composing the text can also be individually aligned with [`Line::alignment`].
///
/// ```rust
/// use ratatui_core::layout::Alignment;
/// use ratatui_core::text::{Line, Text};
///
/// let text = Text::from("The first line\nThe second line").alignment(Alignment::Right);
/// let text = Text::from("The first line\nThe second line").right_aligned();
/// let text = Text::from(vec![
///     Line::from("The first line").left_aligned(),
///     Line::from("The second line").right_aligned(),
///     Line::from("The third line"),
/// ])
/// .centered();
/// ```
///
/// ## Truncating Text
/// Lines that are wider than the area are cut off. [`Text::overflow`] sets an [`Overflow`] marker
/// such as `…` to draw where each line is cut off. Lines can override it with [`Line::overflow`].
///
/// ```rust
/// use ratatui_core::text::{Line, Overflow, Text};
///
/// let text = Text::from("The first line\nThe second line").overflow(Overflow::Ellipsis);
/// let text = Text::from(vec![
///     Line::from("The first line"),
///     Line::from("The second line").overflow(Overflow::Clip),
/// ])
/// .overflow(Overflow::Ellipsis);
/// ```
///
/// ## Rendering Text
/// `Text` implements the [`Widget`] trait, which means it can be rendered to a [`Buffer`] or to a
/// `Frame`.
///
/// ```rust
/// # use ratatui_core::{buffer::Buffer, layout::Rect};
/// use ratatui_core::text::Text;
/// use ratatui_core::widgets::Widget;
///
/// // within another widget's `render` method:
/// # fn render(area: Rect, buf: &mut Buffer) {
/// let text = Text::from("The first line\nThe second line");
/// text.render(area, buf);
/// # }
/// ```
///
/// Or you can use the `render_widget` method on a `Frame` within a `Terminal::draw` closure.
///
/// ```rust,ignore
/// # use ratatui::{Frame, layout::Rect, text::Text};
/// # fn draw(frame: &mut Frame, area: Rect) {
/// let text = Text::from("The first line\nThe second line");
/// frame.render_widget(text, area);
/// # }
/// ```
///
/// ## Rendering Text with a Paragraph Widget
///
/// Usually apps will use the `Paragraph` widget instead of rendering a `Text` directly as it
/// provides more functionality.
///
/// ```rust,ignore
/// use ratatui::{
///     buffer::Buffer,
///     layout::Rect,
///     text::Text,
///     widgets::{Paragraph, Widget, Wrap},
/// };
///
/// # fn render(area: Rect, buf: &mut Buffer) {
/// let text = Text::from("The first line\nThe second line");
/// let paragraph = Paragraph::new(text)
///     .wrap(Wrap { trim: true })
///     .scroll((1, 1))
///     .render(area, buf);
/// # }
/// ```
///
/// [`Stylize`]: crate::style::Stylize
#[derive(Default, Clone, Eq, PartialEq, Hash)]
pub struct Text<'a> {
    /// The alignment of this text.
    pub alignment: Option<Alignment>,
    /// The style of this text.
    pub style: Style,
    /// The lines that make up this piece of text.
    pub lines: Vec<Line<'a>>,
    /// What each line shows where it is cut off, unless the line sets its own overflow. `None`
    /// means [`Overflow::Clip`], and the box keeps text that doesn't set an overflow small.
    overflow: Option<Box<Overflow<'a>>>,
}

impl fmt::Debug for Text<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.lines.is_empty() {
            f.write_str("Text::default()")?;
        } else if self.lines.len() == 1 {
            write!(f, "Text::from({:?})", self.lines[0])?;
        } else {
            f.write_str("Text::from_iter(")?;
            f.debug_list().entries(self.lines.iter()).finish()?;
            f.write_str(")")?;
        }
        self.style.fmt_stylize(f)?;
        match self.alignment {
            Some(Alignment::Left) => f.write_str(".left_aligned()")?,
            Some(Alignment::Center) => f.write_str(".centered()")?,
            Some(Alignment::Right) => f.write_str(".right_aligned()")?,
            _ => (),
        }
        if let Some(overflow) = &self.overflow {
            write!(f, ".overflow(Overflow::{overflow:?})")?;
        }
        Ok(())
    }
}

impl<'a> Text<'a> {
    /// Create some text (potentially multiple lines) with no style.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::text::Text;
    ///
    /// Text::raw("The first line\nThe second line");
    /// Text::raw(String::from("The first line\nThe second line"));
    /// ```
    pub fn raw<T>(content: T) -> Self
    where
        T: Into<Cow<'a, str>>,
    {
        let lines: Vec<_> = match content.into() {
            Cow::Borrowed("") => vec![Line::from("")],
            Cow::Borrowed(s) => s.lines().map(Line::from).collect(),
            Cow::Owned(s) if s.is_empty() => vec![Line::from("")],
            Cow::Owned(s) => match into_single_line(s) {
                Ok(line) => vec![Line::from(line)],
                Err(s) => s.lines().map(|l| Line::from(l.to_owned())).collect(),
            },
        };
        Self::from(lines)
    }

    /// Create some text (potentially multiple lines) with a style.
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::style::{Color, Modifier, Style};
    /// use ratatui_core::text::Text;
    ///
    /// let style = Style::default()
    ///     .fg(Color::Yellow)
    ///     .add_modifier(Modifier::ITALIC);
    /// Text::styled("The first line\nThe second line", style);
    /// Text::styled(String::from("The first line\nThe second line"), style);
    /// ```
    ///
    /// [`Color`]: crate::style::Color
    pub fn styled<T, S>(content: T, style: S) -> Self
    where
        T: Into<Cow<'a, str>>,
        S: Into<Style>,
    {
        Self::raw(content).patch_style(style)
    }

    /// Returns the max width of all the lines.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::text::Text;
    ///
    /// let text = Text::from("The first line\nThe second line");
    /// assert_eq!(15, text.width());
    /// ```
    pub fn width(&self) -> usize {
        UnicodeWidthStr::width(self)
    }

    /// Returns the height.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::text::Text;
    ///
    /// let text = Text::from("The first line\nThe second line");
    /// assert_eq!(2, text.height());
    /// ```
    pub const fn height(&self) -> usize {
        self.lines.len()
    }

    /// Sets the style of this text.
    ///
    /// Defaults to [`Style::default()`].
    ///
    /// Note: This field was added in v0.26.0. Prior to that, the style of a text was determined
    /// only by the style of each [`Line`] contained in the line. For this reason, this field may
    /// not be supported by all widgets (outside of the `ratatui` crate itself).
    ///
    /// When rendered, this style is the base for the text. Each [`Line`] style, and then each
    /// [`Span`] style, is patched on top, so fields set by the more specific style take precedence.
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// # Examples
    /// ```rust
    /// use ratatui_core::style::{Style, Stylize};
    /// use ratatui_core::text::Text;
    ///
    /// let mut line = Text::from("foo").style(Style::new().red());
    /// ```
    ///
    /// [`Color`]: crate::style::Color
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn style<S: Into<Style>>(mut self, style: S) -> Self {
        self.style = style.into();
        self
    }

    /// Patches the style of this Text, adding modifiers from the given style.
    ///
    /// This is useful for when you want to apply a style to a text that already has some styling.
    /// In contrast to [`Text::style`], this method will not overwrite the existing style, but
    /// instead will add the given style's modifiers to this text's style.
    ///
    /// `Text` also implements [`Styled`] which means you can use the methods of the [`Stylize`]
    /// trait.
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::style::{Color, Modifier};
    /// use ratatui_core::text::Text;
    ///
    /// let raw_text = Text::styled("The first line\nThe second line", Modifier::ITALIC);
    /// let styled_text = Text::styled(
    ///     String::from("The first line\nThe second line"),
    ///     (Color::Yellow, Modifier::ITALIC),
    /// );
    /// assert_ne!(raw_text, styled_text);
    ///
    /// let raw_text = raw_text.patch_style(Color::Yellow);
    /// assert_eq!(raw_text, styled_text);
    /// ```
    ///
    /// [`Color`]: crate::style::Color
    /// [`Stylize`]: crate::style::Stylize
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn patch_style<S: Into<Style>>(mut self, style: S) -> Self {
        self.style = self.style.patch(style);
        self
    }

    /// Resets the style of the Text.
    ///
    /// Equivalent to calling [`patch_style(Style::reset())`](Text::patch_style).
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::style::{Color, Modifier, Style};
    /// use ratatui_core::text::Text;
    ///
    /// let text = Text::styled(
    ///     "The first line\nThe second line",
    ///     (Color::Yellow, Modifier::ITALIC),
    /// );
    ///
    /// let text = text.reset_style();
    /// assert_eq!(Style::reset(), text.style);
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn reset_style(self) -> Self {
        self.patch_style(Style::reset())
    }

    /// Sets the alignment for this text.
    ///
    /// Defaults to: [`None`], meaning the alignment is determined by the rendering widget.
    /// Setting the alignment of a Text generally overrides the alignment of its
    /// parent Widget.
    ///
    /// Alignment can be set individually on each line to override this text's alignment.
    ///
    /// # Examples
    ///
    /// Set alignment to the whole text.
    ///
    /// ```rust
    /// use ratatui_core::layout::Alignment;
    /// use ratatui_core::text::Text;
    ///
    /// let mut text = Text::from("Hi, what's up?");
    /// assert_eq!(None, text.alignment);
    /// assert_eq!(
    ///     Some(Alignment::Right),
    ///     text.alignment(Alignment::Right).alignment
    /// )
    /// ```
    ///
    /// Set a default alignment and override it on a per line basis.
    ///
    /// ```rust
    /// use ratatui_core::layout::Alignment;
    /// use ratatui_core::text::{Line, Text};
    ///
    /// let text = Text::from(vec![
    ///     Line::from("left").alignment(Alignment::Left),
    ///     Line::from("default"),
    ///     Line::from("default"),
    ///     Line::from("right").alignment(Alignment::Right),
    /// ])
    /// .alignment(Alignment::Center);
    /// ```
    ///
    /// Will render the following
    ///
    /// ```plain
    /// left
    ///   default
    ///   default
    ///       right
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn alignment(self, alignment: Alignment) -> Self {
        Self {
            alignment: Some(alignment),
            ..self
        }
    }

    /// Left-aligns the whole text.
    ///
    /// Convenience shortcut for `Text::alignment(Alignment::Left)`.
    /// Setting the alignment of a Text generally overrides the alignment of its
    /// parent Widget, with the default alignment being inherited from the parent.
    ///
    /// Alignment can be set individually on each line to override this text's alignment.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::text::Text;
    ///
    /// let text = Text::from("Hi, what's up?").left_aligned();
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn left_aligned(self) -> Self {
        self.alignment(Alignment::Left)
    }

    /// Center-aligns the whole text.
    ///
    /// Convenience shortcut for `Text::alignment(Alignment::Center)`.
    /// Setting the alignment of a Text generally overrides the alignment of its
    /// parent Widget, with the default alignment being inherited from the parent.
    ///
    /// Alignment can be set individually on each line to override this text's alignment.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::text::Text;
    ///
    /// let text = Text::from("Hi, what's up?").centered();
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn centered(self) -> Self {
        self.alignment(Alignment::Center)
    }

    /// Right-aligns the whole text.
    ///
    /// Convenience shortcut for `Text::alignment(Alignment::Right)`.
    /// Setting the alignment of a Text generally overrides the alignment of its
    /// parent Widget, with the default alignment being inherited from the parent.
    ///
    /// Alignment can be set individually on each line to override this text's alignment.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::text::Text;
    ///
    /// let text = Text::from("Hi, what's up?").right_aligned();
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn right_aligned(self) -> Self {
        self.alignment(Alignment::Right)
    }

    /// Sets what each line of this text shows where it is cut off because it is wider than the
    /// area.
    ///
    /// Defaults to [`Overflow::Clip`]. A line that sets its own overflow with [`Line::overflow`]
    /// keeps it. See [`Overflow`] for the available markers and how they are styled.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::buffer::Buffer;
    /// use ratatui_core::layout::Rect;
    /// use ratatui_core::text::{Line, Overflow, Text};
    /// use ratatui_core::widgets::Widget;
    ///
    /// let text = Text::from(vec![
    ///     Line::from("Hello world!"),
    ///     Line::from("Hello world!").right_aligned(),
    ///     Line::from("Hello world!").overflow(Overflow::Clip),
    /// ])
    /// .overflow(Overflow::Ellipsis);
    /// let mut buf = Buffer::empty(Rect::new(0, 0, 8, 3));
    /// text.render(buf.area, &mut buf);
    /// assert_eq!(
    ///     buf,
    ///     Buffer::with_lines(["Hello w…", "… world!", "Hello wo"])
    /// );
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn overflow(self, overflow: Overflow<'a>) -> Self {
        let overflow = (overflow != Overflow::Clip).then(|| Box::new(overflow));
        Self { overflow, ..self }
    }

    /// Returns an iterator over the lines of the text.
    pub fn iter(&self) -> core::slice::Iter<'_, Line<'a>> {
        self.lines.iter()
    }

    /// Returns an iterator that allows modifying each line.
    pub fn iter_mut(&mut self) -> core::slice::IterMut<'_, Line<'a>> {
        self.lines.iter_mut()
    }

    /// Adds a line to the text.
    ///
    /// `line` can be any type that can be converted into a `Line`. For example, you can pass a
    /// `&str`, a `String`, a `Span`, or a `Line`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::text::{Line, Span, Text};
    ///
    /// let mut text = Text::from("Hello, world!");
    /// text.push_line(Line::from("How are you?"));
    /// text.push_line(Span::from("How are you?"));
    /// text.push_line("How are you?");
    /// ```
    pub fn push_line<T: Into<Line<'a>>>(&mut self, line: T) {
        self.lines.push(line.into());
    }

    /// Adds a span to the last line of the text.
    ///
    /// `span` can be any type that is convertible into a `Span`. For example, you can pass a
    /// `&str`, a `String`, or a `Span`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::text::{Span, Text};
    ///
    /// let mut text = Text::from("Hello, world!");
    /// text.push_span(Span::from("How are you?"));
    /// text.push_span("How are you?");
    /// ```
    pub fn push_span<T: Into<Span<'a>>>(&mut self, span: T) {
        let span = span.into();
        if let Some(last) = self.lines.last_mut() {
            last.push_span(span);
        } else {
            self.lines.push(Line::from(span));
        }
    }

    /// Converts this `Text` into a `Text<'static>` that owns all of its content, cloning content
    /// only where it is borrowed.
    ///
    /// Use this when text needs to outlive the data it borrows from, for example to store styled
    /// text in your app state without adding a lifetime parameter, or to send it to another
    /// thread. Each line is converted with [`Line::into_owned`]. The style, alignment, and
    /// overflow of the text and of each line, and the style of each span, are kept.
    ///
    /// [`Clone`] does not do this: a cloned `Text<'a>` still borrows its content and keeps the
    /// `'a` lifetime.
    ///
    /// # Example
    ///
    /// ```rust
    /// use ratatui_core::layout::Alignment;
    /// use ratatui_core::style::{Style, Stylize};
    /// use ratatui_core::text::Text;
    ///
    /// struct App {
    ///     help: Text<'static>,
    /// }
    ///
    /// let contents = String::from("q: quit\n?: help");
    /// let text = Text::styled(contents.as_str(), Style::new().dim()).centered();
    /// let app = App {
    ///     help: text.into_owned(),
    /// };
    /// drop(contents);
    ///
    /// assert_eq!(app.help.height(), 2);
    /// assert_eq!(app.help.style, Style::new().dim());
    /// assert_eq!(app.help.alignment, Some(Alignment::Center));
    /// ```
    #[must_use]
    pub fn into_owned(self) -> Text<'static> {
        Text {
            alignment: self.alignment,
            style: self.style,
            lines: self.lines.into_iter().map(Line::into_owned).collect(),
            overflow: self
                .overflow
                .map(|overflow| Box::new(overflow.into_owned())),
        }
    }
}

impl UnicodeWidthStr for Text<'_> {
    /// Returns the max width of all the lines.
    fn width(&self) -> usize {
        self.lines
            .iter()
            .map(UnicodeWidthStr::width)
            .max()
            .unwrap_or_default()
    }

    fn width_cjk(&self) -> usize {
        self.lines
            .iter()
            .map(UnicodeWidthStr::width_cjk)
            .max()
            .unwrap_or_default()
    }
}

impl<'a> IntoIterator for Text<'a> {
    type Item = Line<'a>;
    type IntoIter = alloc::vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.lines.into_iter()
    }
}

impl<'a> IntoIterator for &'a Text<'a> {
    type Item = &'a Line<'a>;
    type IntoIter = core::slice::Iter<'a, Line<'a>>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a> IntoIterator for &'a mut Text<'a> {
    type Item = &'a mut Line<'a>;
    type IntoIter = core::slice::IterMut<'a, Line<'a>>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

impl From<String> for Text<'_> {
    fn from(s: String) -> Self {
        Self::raw(s)
    }
}

impl<'a> From<&'a str> for Text<'a> {
    fn from(s: &'a str) -> Self {
        Self::raw(s)
    }
}

impl<'a> From<&'a String> for Text<'a> {
    fn from(s: &'a String) -> Self {
        Self::raw(s)
    }
}

impl<'a> From<Cow<'a, str>> for Text<'a> {
    fn from(s: Cow<'a, str>) -> Self {
        Self::raw(s)
    }
}

impl<'a> From<Span<'a>> for Text<'a> {
    fn from(span: Span<'a>) -> Self {
        Self {
            lines: vec![Line::from(span)],
            ..Default::default()
        }
    }
}

impl<'a> From<Line<'a>> for Text<'a> {
    fn from(line: Line<'a>) -> Self {
        Self {
            lines: vec![line],
            ..Default::default()
        }
    }
}

impl<'a> From<Vec<Line<'a>>> for Text<'a> {
    fn from(lines: Vec<Line<'a>>) -> Self {
        Self {
            lines,
            ..Default::default()
        }
    }
}

impl<'a, 'b, T> From<&'b [T]> for Text<'a>
where
    T: Into<Line<'a>> + Clone,
{
    fn from(value: &'b [T]) -> Self {
        Self {
            lines: value.iter().cloned().map(Into::into).collect(),
            ..Default::default()
        }
    }
}

/// Creates a `Text` that borrows its content from another `Text`.
///
/// The new text keeps the style, alignment, and overflow of the original text and of each of its
/// lines. It allocates new `Vec`s for the lines and spans, but each span borrows its content from
/// the original, so no string data is copied. This is cheaper than [`Clone::clone`] when the
/// original text owns its span strings.
///
/// This is useful when an app stores a `Text` and renders it every frame with a widget that takes
/// `impl Into<Text>`, such as `Paragraph::new(&stored_text)`.
///
/// # Examples
///
/// ```rust
/// use std::borrow::Cow;
///
/// use ratatui_core::style::Stylize;
/// use ratatui_core::text::Text;
///
/// let stored = Text::from(String::from("first line\nsecond line"))
///     .yellow()
///     .centered();
/// let borrowed = Text::from(&stored);
/// assert_eq!(borrowed, stored);
/// assert!(
///     borrowed
///         .iter()
///         .flat_map(|line| line.iter())
///         .all(|span| matches!(span.content, Cow::Borrowed(_)))
/// );
/// ```
impl<'b, 'a: 'b> From<&'b Text<'a>> for Text<'b> {
    fn from(text: &'b Text<'a>) -> Self {
        Self {
            alignment: text.alignment,
            style: text.style,
            lines: text.lines.iter().map(Line::from).collect(),
            overflow: text
                .overflow
                .as_deref()
                .map(|overflow| Box::new(overflow.into())),
        }
    }
}

impl<'a, T> FromIterator<T> for Text<'a>
where
    T: Into<Line<'a>>,
{
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let lines = iter.into_iter().map(Into::into).collect();
        Self {
            lines,
            ..Default::default()
        }
    }
}

impl<'a> core::ops::Add<Line<'a>> for Text<'a> {
    type Output = Self;

    fn add(mut self, line: Line<'a>) -> Self::Output {
        self.push_line(line);
        self
    }
}

/// Adds two `Text` together.
///
/// This ignores the style, alignment, and overflow of the second `Text`.
impl core::ops::Add<Self> for Text<'_> {
    type Output = Self;

    fn add(mut self, text: Self) -> Self::Output {
        self.lines.extend(text.lines);
        self
    }
}

/// Adds two `Text` together.
///
/// This ignores the style, alignment, and overflow of the second `Text`.
impl core::ops::AddAssign for Text<'_> {
    fn add_assign(&mut self, rhs: Self) {
        self.lines.extend(rhs.lines);
    }
}

impl<'a> core::ops::AddAssign<Line<'a>> for Text<'a> {
    fn add_assign(&mut self, line: Line<'a>) {
        self.push_line(line);
    }
}

impl<'a, T> Extend<T> for Text<'a>
where
    T: Into<Line<'a>>,
{
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        let lines = iter.into_iter().map(Into::into);
        self.lines.extend(lines);
    }
}

/// A trait for converting a value to a [`Text`].
///
/// This trait is automatically implemented for any type that implements the [`Display`] trait. As
/// such, `ToText` shouldn't be implemented directly: [`Display`] should be implemented instead, and
/// you get the `ToText` implementation for free.
///
/// [`Display`]: std::fmt::Display
pub trait ToText {
    /// Converts the value to a [`Text`].
    fn to_text(&self) -> Text<'_>;
}

/// # Panics
///
/// In this implementation, the `to_text` method panics if the `Display` implementation returns an
/// error. This indicates an incorrect `Display` implementation since `fmt::Write for String` never
/// returns an error itself.
impl<T: fmt::Display> ToText for T {
    fn to_text(&self) -> Text<'_> {
        Text::raw(self.to_string())
    }
}

impl fmt::Display for Text<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some((last, rest)) = self.lines.split_last() {
            for line in rest {
                writeln!(f, "{line}")?;
            }
            write!(f, "{last}")?;
        }
        Ok(())
    }
}

impl Widget for Text<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Widget::render(&self, area, buf);
    }
}

impl Widget for &Text<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        buf.set_style(area, self.style);
        for (line, line_area) in self.iter().zip(area.rows()) {
            let overflow = self.overflow.as_deref().unwrap_or(&Overflow::Clip);
            line.render_with_alignment(line_area, buf, self.alignment, overflow);
        }
    }
}

impl Styled for Text<'_> {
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
    use core::iter;

    use rstest::{fixture, rstest};

    use super::*;
    use crate::style::{Color, Modifier, Stylize};

    #[fixture]
    fn small_buf() -> Buffer {
        Buffer::empty(Rect::new(0, 0, 10, 1))
    }

    #[test]
    fn raw() {
        let text = Text::raw("The first line\nThe second line");
        assert_eq!(
            text.lines,
            vec![Line::from("The first line"), Line::from("The second line")]
        );
    }

    #[test]
    fn styled() {
        let style = Style::new().yellow().italic();
        let styled_text = Text::styled("The first line\nThe second line", style);

        let mut text = Text::raw("The first line\nThe second line");
        text.style = style;

        assert_eq!(styled_text, text);
    }

    #[test]
    fn width() {
        let text = Text::from("The first line\nThe second line");
        assert_eq!(15, text.width());
    }

    #[test]
    fn height() {
        let text = Text::from("The first line\nThe second line");
        assert_eq!(2, text.height());
    }

    #[test]
    fn from_string() {
        let text = Text::from(String::from("The first line\nThe second line"));
        assert_eq!(
            text.lines,
            vec![Line::from("The first line"), Line::from("The second line")]
        );
    }

    #[test]
    fn from_string_ref() {
        let s = String::from("The first line\nThe second line");
        let text = Text::from(&s);
        assert_eq!(
            text.lines,
            vec![Line::from("The first line"), Line::from("The second line")]
        );
    }

    #[test]
    fn from_str() {
        let text = Text::from("The first line\nThe second line");
        assert_eq!(
            text.lines,
            vec![Line::from("The first line"), Line::from("The second line")]
        );
    }

    #[test]
    fn from_cow() {
        let text = Text::from(Cow::Borrowed("The first line\nThe second line"));
        assert_eq!(
            text.lines,
            vec![Line::from("The first line"), Line::from("The second line")]
        );
    }

    #[test]
    fn from_span() {
        let style = Style::new().yellow().italic();
        let text = Text::from(Span::styled("The first line\nThe second line", style));
        assert_eq!(
            text.lines,
            vec![Line::from(Span::styled(
                "The first line\nThe second line",
                style
            ))]
        );
    }

    #[test]
    fn from_line() {
        let text = Text::from(Line::from("The first line"));
        assert_eq!(text.lines, [Line::from("The first line")]);
    }

    #[test]
    fn from_slice_of_spans() {
        let slice = [
            Span::from("Hello"),
            Span::from("world!"),
            Span::from("Extra"),
        ];
        let text = Text::from(&slice[0..1]);
        let text2 = Text::from(&slice[1..]);
        assert_eq!(text.lines, [Line::from("Hello")]);
        assert_eq!(text2.lines, [Line::from("world!"), Line::from("Extra")]);
    }

    #[test]
    fn from_ref_text_borrows_owned_content() {
        let stored = Text::from(vec![
            Line::from(String::from("first line")).centered().red(),
            Line::from(vec![
                Span::from(String::from("second ")).bold(),
                Span::from(String::from("line")).italic(),
            ]),
        ])
        .style(Style::new().on_blue())
        .right_aligned();
        let text = Text::from(&stored);
        assert_eq!(text, stored);
        assert_eq!(text.style, Style::new().on_blue());
        assert_eq!(text.alignment, Some(Alignment::Right));
        assert_eq!(text.lines[0].alignment, Some(Alignment::Center));
        assert_eq!(text.lines[0].style, Style::new().red());
        let spans = text.iter().flat_map(|line| line.iter());
        let stored_spans = stored.iter().flat_map(|line| line.iter());
        for (span, stored_span) in spans.zip(stored_spans) {
            let Cow::Borrowed(content) = span.content else {
                panic!("expected borrowed content, got {:?}", span.content);
            };
            assert!(core::ptr::eq(content, stored_span.content.as_ref()));
        }
    }

    #[test]
    fn from_slice_of_lines() {
        let slice = [
            Line::from("Hello"),
            Line::from("world!"),
            Line::from("Extra"),
        ];
        let text = Text::from(&slice[0..1]);
        let text2 = Text::from(&slice[1..]);
        assert_eq!(text.lines, [Line::from("Hello")]);
        assert_eq!(text2.lines, [Line::from("world!"), Line::from("Extra")]);
    }

    #[test]
    fn from_slice_of_strs() {
        let slice = ["Hello", "world!", "Extra"];
        let text = Text::from(&slice[0..1]);
        let text2 = Text::from(&slice[1..]);
        assert_eq!(text.lines, [Line::from("Hello")]);
        assert_eq!(text2.lines, [Line::from("world!"), Line::from("Extra")]);
    }

    #[test]
    fn from_slice_of_strings() {
        let slice = [
            "Hello".to_string(),
            "world!".to_string(),
            "Extra".to_string(),
        ];
        let text = Text::from(&slice[0..1]);
        let text2 = Text::from(&slice[1..]);
        assert_eq!(text.lines, [Line::from("Hello")]);
        assert_eq!(text2.lines, [Line::from("world!"), Line::from("Extra")]);
    }

    #[rstest]
    #[case(42, Text::from("42"))]
    #[case("just\ntesting", Text::from("just\ntesting"))]
    #[case(true, Text::from("true"))]
    #[case(6.66, Text::from("6.66"))]
    #[case('a', Text::from("a"))]
    #[case(String::from("hello"), Text::from("hello"))]
    #[case(-1, Text::from("-1"))]
    #[case("line1\nline2", Text::from("line1\nline2"))]
    #[case(
        "first line\nsecond line\nthird line",
        Text::from("first line\nsecond line\nthird line")
    )]
    #[case("trailing newline\n", Text::from("trailing newline\n"))]
    fn to_text(#[case] value: impl fmt::Display, #[case] expected: Text) {
        assert_eq!(value.to_text(), expected);
    }

    #[test]
    fn from_vec_line() {
        let text = Text::from(vec![
            Line::from("The first line"),
            Line::from("The second line"),
        ]);
        assert_eq!(
            text.lines,
            vec![Line::from("The first line"), Line::from("The second line")]
        );
    }

    #[test]
    fn from_iterator() {
        let text = Text::from_iter(vec!["The first line", "The second line"]);
        assert_eq!(
            text.lines,
            vec![Line::from("The first line"), Line::from("The second line")]
        );
    }

    #[test]
    fn collect() {
        let text: Text = iter::once("The first line")
            .chain(iter::once("The second line"))
            .collect();
        assert_eq!(
            text.lines,
            vec![Line::from("The first line"), Line::from("The second line")]
        );
    }

    #[test]
    fn into_iter() {
        let text = Text::from("The first line\nThe second line");
        let mut iter = text.into_iter();
        assert_eq!(iter.next(), Some(Line::from("The first line")));
        assert_eq!(iter.next(), Some(Line::from("The second line")));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn add_line() {
        assert_eq!(
            Text::raw("Red").red() + Line::raw("Blue").blue(),
            Text {
                lines: vec![Line::raw("Red"), Line::raw("Blue").blue()],
                style: Style::new().red(),
                alignment: None,
                overflow: None,
            }
        );
    }

    #[test]
    fn add_text() {
        assert_eq!(
            Text::raw("Red").red() + Text::raw("Blue").blue(),
            Text {
                lines: vec![Line::raw("Red"), Line::raw("Blue")],
                style: Style::new().red(),
                alignment: None,
                overflow: None,
            }
        );
    }

    #[test]
    fn add_assign_text() {
        let mut text = Text::raw("Red").red();
        text += Text::raw("Blue").blue();
        assert_eq!(
            text,
            Text {
                lines: vec![Line::raw("Red"), Line::raw("Blue")],
                style: Style::new().red(),
                alignment: None,
                overflow: None,
            }
        );
    }

    #[test]
    fn add_assign_line() {
        let mut text = Text::raw("Red").red();
        text += Line::raw("Blue").blue();
        assert_eq!(
            text,
            Text {
                lines: vec![Line::raw("Red"), Line::raw("Blue").blue()],
                style: Style::new().red(),
                alignment: None,
                overflow: None,
            }
        );
    }

    #[test]
    fn extend() {
        let mut text = Text::from("The first line\nThe second line");
        text.extend(vec![
            Line::from("The third line"),
            Line::from("The fourth line"),
        ]);
        assert_eq!(
            text.lines,
            vec![
                Line::from("The first line"),
                Line::from("The second line"),
                Line::from("The third line"),
                Line::from("The fourth line"),
            ]
        );
    }

    #[test]
    fn extend_from_iter() {
        let mut text = Text::from("The first line\nThe second line");
        text.extend(vec![
            Line::from("The third line"),
            Line::from("The fourth line"),
        ]);
        assert_eq!(
            text.lines,
            vec![
                Line::from("The first line"),
                Line::from("The second line"),
                Line::from("The third line"),
                Line::from("The fourth line"),
            ]
        );
    }

    #[test]
    fn extend_from_iter_str() {
        let mut text = Text::from("The first line\nThe second line");
        text.extend(vec!["The third line", "The fourth line"]);
        assert_eq!(
            text.lines,
            vec![
                Line::from("The first line"),
                Line::from("The second line"),
                Line::from("The third line"),
                Line::from("The fourth line"),
            ]
        );
    }

    #[rstest]
    #[case::one_line("The first line")]
    #[case::multiple_lines("The first line\nThe second line")]
    fn display_raw_text(#[case] value: &str) {
        let text = Text::raw(value);
        assert_eq!(format!("{text}"), value);
    }

    #[test]
    fn display_styled_text() {
        let styled_text = Text::styled(
            "The first line\nThe second line",
            Style::new().yellow().italic(),
        );

        assert_eq!(format!("{styled_text}"), "The first line\nThe second line");
    }

    #[test]
    fn display_text_from_vec() {
        let text_from_vec = Text::from(vec![
            Line::from("The first line"),
            Line::from("The second line"),
        ]);

        assert_eq!(
            format!("{text_from_vec}"),
            "The first line\nThe second line"
        );
    }

    #[test]
    fn display_extended_text() {
        let mut text = Text::from("The first line\nThe second line");

        assert_eq!(format!("{text}"), "The first line\nThe second line");

        text.extend(vec![
            Line::from("The third line"),
            Line::from("The fourth line"),
        ]);

        assert_eq!(
            format!("{text}"),
            "The first line\nThe second line\nThe third line\nThe fourth line"
        );
    }

    #[test]
    fn left_aligned() {
        let text = Text::from("Hello, world!").left_aligned();
        assert_eq!(text.alignment, Some(Alignment::Left));
    }

    #[test]
    fn centered() {
        let text = Text::from("Hello, world!").centered();
        assert_eq!(text.alignment, Some(Alignment::Center));
    }

    #[test]
    fn right_aligned() {
        let text = Text::from("Hello, world!").right_aligned();
        assert_eq!(text.alignment, Some(Alignment::Right));
    }

    #[test]
    fn push_line() {
        let mut text = Text::from("A");
        text.push_line(Line::from("B"));
        text.push_line(Span::from("C"));
        text.push_line("D");
        assert_eq!(
            text.lines,
            vec![
                Line::raw("A"),
                Line::raw("B"),
                Line::raw("C"),
                Line::raw("D")
            ]
        );
    }

    #[test]
    fn push_line_empty() {
        let mut text = Text::default();
        text.push_line(Line::from("Hello, world!"));
        assert_eq!(text.lines, [Line::from("Hello, world!")]);
    }

    #[test]
    fn push_span() {
        let mut text = Text::from("A");
        text.push_span(Span::raw("B"));
        text.push_span("C");
        assert_eq!(
            text.lines,
            vec![Line::from(vec![
                Span::raw("A"),
                Span::raw("B"),
                Span::raw("C")
            ])],
        );
    }

    #[test]
    fn push_span_empty() {
        let mut text = Text::default();
        text.push_span(Span::raw("Hello, world!"));
        assert_eq!(text.lines, [Line::from(Span::raw("Hello, world!"))]);
    }

    #[test]
    fn into_owned() {
        let first = String::from("first");
        let second = String::from("second");
        let text = Text::from(vec![
            Line::from(first.as_str()).centered(),
            Line::from(second.as_str().red()).style(Style::new().bold()),
        ])
        .style(Style::new().on_blue())
        .right_aligned();

        let owned: Text<'static> = text.into_owned();
        drop(first);
        drop(second);

        assert!(
            owned
                .iter()
                .flat_map(Line::iter)
                .all(|span| matches!(span.content, Cow::Owned(_)))
        );
        assert_eq!(
            owned,
            Text::from(vec![
                Line::from("first").centered(),
                Line::from("second".red()).style(Style::new().bold()),
            ])
            .style(Style::new().on_blue())
            .right_aligned()
        );
    }

    #[test]
    fn overflow() {
        assert_eq!(Text::from("Hello").overflow, None);
        assert_eq!(
            Text::from("Hello").overflow(Overflow::Clip),
            Text::from("Hello")
        );
        let text = Text::from("Hello").overflow(Overflow::Ellipsis);
        assert_eq!(text.overflow.as_deref(), Some(&Overflow::Ellipsis));
    }

    #[test]
    fn into_owned_keeps_overflow() {
        let marker = String::from(">");
        let text = Text::from("Hello").overflow(Overflow::Custom(marker.as_str().red()));

        let owned: Text<'static> = text.into_owned();
        drop(marker);

        assert_eq!(
            owned.overflow.as_deref(),
            Some(&Overflow::Custom(">".red()))
        );
    }

    #[test]
    fn from_ref_text_borrows_overflow() {
        let stored =
            Text::from("Hello").overflow(Overflow::Custom(Span::raw(String::from(">")).red()));
        let text = Text::from(&stored);
        assert_eq!(text, stored);
        let Some(Overflow::Custom(marker)) = text.overflow.as_deref() else {
            panic!("expected a custom marker, got {:?}", text.overflow);
        };
        assert!(matches!(marker.content, Cow::Borrowed(_)));
    }

    #[test]
    fn into_owned_reuses_owned_content() {
        let content = String::from("hello");
        let ptr = content.as_ptr();

        let owned = Text::from(Span::raw(content)).into_owned();

        assert_eq!(owned.lines[0].spans[0].content.as_ptr(), ptr);
    }

    mod style {
        use super::*;

        #[test]
        fn style() {
            let text = Text::default().style(Style::new().red());
            assert_eq!(text.style, Style::new().red());
        }

        #[test]
        fn patch_style() {
            let style = Style::new().yellow().italic();
            let style2 = Style::new().red().underlined();
            let text = Text::styled("The first line\nThe second line", style).patch_style(style2);

            let expected_style = Style::new().red().italic().underlined();
            let expected_text = Text::styled("The first line\nThe second line", expected_style);

            assert_eq!(text, expected_text);
        }

        #[test]
        fn reset_style() {
            let style = Style::new().yellow().italic();
            let text = Text::styled("The first line\nThe second line", style).reset_style();

            assert_eq!(text.style, Style::reset());
        }

        #[test]
        fn stylize() {
            assert_eq!(Text::default().green().style, Color::Green.into());
            assert_eq!(
                Text::default().on_green().style,
                Style::new().bg(Color::Green)
            );
            assert_eq!(Text::default().italic().style, Modifier::ITALIC.into());
        }

        #[test]
        fn render_line_style_overrides_text_style() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 4, 2));
            Text::from(Line::from("hi").blue())
                .red()
                .on_green()
                .render(buf.area, &mut buf);
            let mut expected = Buffer::with_lines(["hi  ", "    "]);
            expected.set_style(Rect::new(0, 0, 4, 1), Style::new().blue().on_green());
            expected.set_style(Rect::new(0, 1, 4, 1), Style::new().red().on_green());
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_overrides_prerendered_style() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 4, 1));
            buf.set_style(buf.area, Style::new().red().on_green().italic());
            Text::from("hi").blue().render(buf.area, &mut buf);
            let mut expected = Buffer::with_lines(["hi  "]);
            expected.set_style(expected.area, Style::new().blue().on_green().italic());
            assert_eq!(buf, expected);
        }
    }

    mod widget {
        use super::*;

        #[test]
        fn render() {
            let text = Text::from("foo");
            let area = Rect::new(0, 0, 5, 1);
            let mut buf = Buffer::empty(area);
            text.render(area, &mut buf);
            assert_eq!(buf, Buffer::with_lines(["foo  "]));
        }

        #[rstest]
        #[case::right(Rect::new(0, 0, 15, 1), Rect::new(20, 0, 10, 1))]
        #[case::bottom(Rect::new(0, 0, 15, 1), Rect::new(0, 20, 10, 1))]
        #[case::both(Rect::new(0, 0, 15, 1), Rect::new(20, 20, 10, 1))]
        #[case::single_row(Rect::new(0, 0, 57, 1), Rect::new(1, 1, 10, 1))]
        #[case::zero_width_buffer(Rect::new(10, 10, 0, 1), Rect::new(10, 10, 10, 1))]
        #[case::zero_height_buffer(Rect::new(10, 10, 10, 0), Rect::new(10, 10, 10, 1))]
        #[case::empty_buffer(Rect::ZERO, Rect::new(0, 0, 10, 1))]
        #[case::zero_width_area(Rect::new(0, 0, 15, 1), Rect::new(0, 0, 0, 1))]
        #[case::zero_height_area(Rect::new(0, 0, 15, 1), Rect::new(0, 0, 10, 0))]
        fn render_out_of_bounds(#[case] buffer_area: Rect, #[case] render_area: Rect) {
            let mut buf = Buffer::empty(buffer_area);
            let expected = buf.clone();
            Text::raw("Hello, world!").render(render_area, &mut buf);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_right_aligned() {
            let text = Text::from("foo").alignment(Alignment::Right);
            let area = Rect::new(0, 0, 5, 1);
            let mut buf = Buffer::empty(area);
            text.render(area, &mut buf);
            assert_eq!(buf, Buffer::with_lines(["  foo"]));
        }

        #[test]
        fn render_centered_odd() {
            let text = Text::from("foo").alignment(Alignment::Center);
            let area = Rect::new(0, 0, 5, 1);
            let mut buf = Buffer::empty(area);
            text.render(area, &mut buf);
            assert_eq!(buf, Buffer::with_lines([" foo "]));
        }

        #[test]
        fn render_centered_even() {
            let text = Text::from("foo").alignment(Alignment::Center);
            let area = Rect::new(0, 0, 6, 1);
            let mut buf = Buffer::empty(area);
            text.render(area, &mut buf);
            assert_eq!(buf, Buffer::with_lines([" foo  "]));
        }

        #[test]
        fn render_right_aligned_with_truncation() {
            let text = Text::from("123456789").alignment(Alignment::Right);
            let area = Rect::new(0, 0, 5, 1);
            let mut buf = Buffer::empty(area);
            text.render(area, &mut buf);
            assert_eq!(buf, Buffer::with_lines(["56789"]));
        }

        #[test]
        fn render_centered_odd_with_truncation() {
            let text = Text::from("123456789").alignment(Alignment::Center);
            let area = Rect::new(0, 0, 5, 1);
            let mut buf = Buffer::empty(area);
            text.render(area, &mut buf);
            assert_eq!(buf, Buffer::with_lines(["34567"]));
        }

        #[test]
        fn render_centered_even_with_truncation() {
            let text = Text::from("123456789").alignment(Alignment::Center);
            let area = Rect::new(0, 0, 6, 1);
            let mut buf = Buffer::empty(area);
            text.render(area, &mut buf);
            assert_eq!(buf, Buffer::with_lines(["234567"]));
        }

        #[test]
        fn render_one_line_right() {
            let text = Text::from(vec![
                "foo".into(),
                Line::from("bar").alignment(Alignment::Center),
            ])
            .alignment(Alignment::Right);
            let area = Rect::new(0, 0, 5, 2);
            let mut buf = Buffer::empty(area);
            text.render(area, &mut buf);
            assert_eq!(buf, Buffer::with_lines(["  foo", " bar "]));
        }

        #[test]
        fn render_only_styles_line_area() {
            let area = Rect::new(0, 0, 5, 1);
            let mut buf = Buffer::empty(area);
            Text::from("foo".on_blue()).render(area, &mut buf);

            let mut expected = Buffer::with_lines(["foo  "]);
            expected.set_style(Rect::new(0, 0, 3, 1), Style::new().bg(Color::Blue));
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_truncates() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 6, 1));
            Text::from("foobar".on_blue()).render(Rect::new(0, 0, 3, 1), &mut buf);

            let mut expected = Buffer::with_lines(["foo   "]);
            expected.set_style(Rect::new(0, 0, 3, 1), Style::new().bg(Color::Blue));
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_overflow_applies_to_lines_without_their_own() {
            let text = Text::from(vec![
                Line::from("Hello world!"),
                Line::from("Hello world!").overflow(Overflow::Clip),
                Line::from("Hello world!").left_aligned(),
                Line::from("Hello world!").overflow(Overflow::Custom(">".into())),
                Line::from("Hi"),
            ])
            .right_aligned()
            .overflow(Overflow::Ellipsis);
            let mut buf = Buffer::empty(Rect::new(0, 0, 8, 5));
            text.render(buf.area, &mut buf);
            assert_eq!(
                buf,
                Buffer::with_lines(["… world!", "o world!", "Hello w…", "> world!", "      Hi"])
            );
        }

        #[test]
        fn render_overflow_marker_keeps_text_and_line_styles() {
            let line = Line::from(vec!["Hello ".blue(), "world!".green()]).italic();
            let text = Text::from(line).on_black().overflow(Overflow::Ellipsis);
            let mut buf = Buffer::empty(Rect::new(0, 0, 8, 1));
            text.render(buf.area, &mut buf);

            let mut expected = Buffer::with_lines(["Hello w…"]);
            expected.set_style(expected.area, Style::new().on_black().italic());
            expected.set_style(Rect::new(0, 0, 6, 1), Style::new().blue());
            expected.set_style(Rect::new(6, 0, 2, 1), Style::new().green());
            assert_eq!(buf, expected);
        }
    }

    mod iterators {
        use super::*;

        /// a fixture used in the tests below to avoid repeating the same setup
        #[fixture]
        fn hello_world() -> Text<'static> {
            Text::from(vec![
                Line::styled("Hello ", Color::Blue),
                Line::styled("world!", Color::Green),
            ])
        }

        #[rstest]
        fn iter(hello_world: Text<'_>) {
            let mut iter = hello_world.iter();
            assert_eq!(iter.next(), Some(&Line::styled("Hello ", Color::Blue)));
            assert_eq!(iter.next(), Some(&Line::styled("world!", Color::Green)));
            assert_eq!(iter.next(), None);
        }

        #[rstest]
        fn iter_mut(mut hello_world: Text<'_>) {
            let mut iter = hello_world.iter_mut();
            assert_eq!(iter.next(), Some(&mut Line::styled("Hello ", Color::Blue)));
            assert_eq!(iter.next(), Some(&mut Line::styled("world!", Color::Green)));
            assert_eq!(iter.next(), None);
        }

        #[rstest]
        fn into_iter(hello_world: Text<'_>) {
            let mut iter = hello_world.into_iter();
            assert_eq!(iter.next(), Some(Line::styled("Hello ", Color::Blue)));
            assert_eq!(iter.next(), Some(Line::styled("world!", Color::Green)));
            assert_eq!(iter.next(), None);
        }

        #[rstest]
        fn into_iter_ref(hello_world: Text<'_>) {
            let mut iter = (&hello_world).into_iter();
            assert_eq!(iter.next(), Some(&Line::styled("Hello ", Color::Blue)));
            assert_eq!(iter.next(), Some(&Line::styled("world!", Color::Green)));
            assert_eq!(iter.next(), None);
        }

        #[test]
        fn into_iter_mut_ref() {
            let mut hello_world = Text::from(vec![
                Line::styled("Hello ", Color::Blue),
                Line::styled("world!", Color::Green),
            ]);
            let mut iter = (&mut hello_world).into_iter();
            assert_eq!(iter.next(), Some(&mut Line::styled("Hello ", Color::Blue)));
            assert_eq!(iter.next(), Some(&mut Line::styled("world!", Color::Green)));
            assert_eq!(iter.next(), None);
        }

        #[rstest]
        fn for_loop_ref(hello_world: Text<'_>) {
            let mut result = String::new();
            for line in &hello_world {
                result.push_str(line.to_string().as_ref());
            }
            assert_eq!(result, "Hello world!");
        }

        #[rstest]
        fn for_loop_mut_ref() {
            let mut hello_world = Text::from(vec![
                Line::styled("Hello ", Color::Blue),
                Line::styled("world!", Color::Green),
            ]);
            let mut result = String::new();
            for line in &mut hello_world {
                result.push_str(line.to_string().as_ref());
            }
            assert_eq!(result, "Hello world!");
        }

        #[rstest]
        fn for_loop_into(hello_world: Text<'_>) {
            let mut result = String::new();
            for line in hello_world {
                result.push_str(line.to_string().as_ref());
            }
            assert_eq!(result, "Hello world!");
        }
    }

    #[rstest]
    #[case::default(Text::default(), "Text::default()")]
    // TODO jm: these could be improved to inspect the line / span if there's only one. e.g.
    // Text::from("Hello, world!") and Text::from("Hello, world!".blue()) but the current
    // implementation is good enough for now.
    #[case::raw(
        Text::raw("Hello, world!"),
        r#"Text::from(Line::from("Hello, world!"))"#
    )]
    #[case::styled(
        Text::styled("Hello, world!", Color::Yellow),
        r#"Text::from(Line::from("Hello, world!")).yellow()"#
    )]
    #[case::complex_styled(
        Text::from("Hello, world!").yellow().on_blue().bold().italic().not_dim().not_hidden(),
        r#"Text::from(Line::from("Hello, world!")).yellow().on_blue().bold().italic().not_dim().not_hidden()"#
    )]
    #[case::alignment(
        Text::from("Hello, world!").centered(),
        r#"Text::from(Line::from("Hello, world!")).centered()"#
    )]
    #[case::styled_alignment(
        Text::styled("Hello, world!", Color::Yellow).centered(),
        r#"Text::from(Line::from("Hello, world!")).yellow().centered()"#
    )]
    #[case::multiple_lines(
        Text::from(vec![
            Line::from("Hello, world!"),
            Line::from("How are you?")
        ]),
        r#"Text::from_iter([Line::from("Hello, world!"), Line::from("How are you?")])"#
    )]
    #[case::overflow(
        Text::from("Hello, world!").centered().overflow(Overflow::Ellipsis),
        r#"Text::from(Line::from("Hello, world!")).centered().overflow(Overflow::Ellipsis)"#
    )]
    #[case::line_overflow(
        Text::from(Line::from("Hello, world!").overflow(Overflow::Clip)),
        r#"Text::from(Line::from("Hello, world!").overflow(Overflow::Clip))"#
    )]
    fn debug(#[case] text: Text, #[case] expected: &str) {
        assert_eq!(format!("{text:?}"), expected);
    }

    #[test]
    fn debug_alternate() {
        let text = Text::from_iter([
            Line::from("Hello, world!"),
            Line::from("How are you?").bold().left_aligned(),
            Line::from_iter([
                Span::from("I'm "),
                Span::from("doing ").italic(),
                Span::from("great!").bold(),
            ]),
        ])
        .on_blue()
        .italic()
        .centered();
        assert_eq!(
            format!("{text:#?}"),
            indoc::indoc! {r#"
            Text::from_iter([
                Line::from("Hello, world!"),
                Line::from("How are you?").bold().left_aligned(),
                Line::from_iter([
                    Span::from("I'm "),
                    Span::from("doing ").italic(),
                    Span::from("great!").bold(),
                ]),
            ]).on_blue().italic().centered()"#}
        );
    }

    #[rstest]
    #[case::empty("")]
    #[case::single("abc")]
    #[case::trailing_lf("abc\n")]
    #[case::trailing_crlf("abc\r\n")]
    #[case::trailing_cr("abc\r")]
    #[case::only_lf("\n")]
    #[case::only_crlf("\r\n")]
    #[case::double_lf("abc\n\n")]
    #[case::multiple("abc\r\ndef\n")]
    fn raw_string_matches_raw_str(#[case] content: &str) {
        assert_eq!(Text::raw(String::from(content)), Text::raw(content));
        assert_eq!(Text::from(String::from(content)), Text::from(content));
    }

    #[test]
    fn raw_string_reuses_allocation() {
        let content = String::from("abc\n");
        let ptr = content.as_ptr();
        let text = Text::raw(content);
        assert_eq!(text.lines[0].spans[0].content, "abc");
        assert_eq!(text.lines[0].spans[0].content.as_ptr(), ptr);
    }
}
