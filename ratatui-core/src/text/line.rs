#![deny(missing_docs)]
#![warn(clippy::pedantic, clippy::nursery, clippy::arithmetic_side_effects)]
use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use unicode_segmentation::UnicodeSegmentation;
use unicode_truncate::UnicodeTruncateStr;
use unicode_width::UnicodeWidthStr;

use crate::buffer::{Buffer, CellWidth};
use crate::layout::{Alignment, Rect};
use crate::style::{Style, Styled};
use crate::text::{Overflow, Span, StyledGrapheme, Text};
use crate::widgets::Widget;

/// A line of text, consisting of one or more [`Span`]s.
///
/// [`Line`]s are used wherever text is displayed in the terminal and represent a single line of
/// text. When a [`Line`] is rendered, it is rendered as a single line of text, with each [`Span`]
/// being rendered in order (left to right).
///
/// Any newlines in the content are removed when creating a [`Line`] using the constructor or
/// conversion methods.
///
/// Other control characters are dropped when the line is rendered, so ANSI escape sequences in a
/// string are shown as plain text rather than changing the style. See [ANSI escape sequences] for
/// how to convert them.
///
/// [ANSI escape sequences]: crate::text#ansi-escape-sequences
///
/// # Constructor Methods
///
/// - [`Line::default`] creates a line with empty content and the default style.
/// - [`Line::raw`] creates a line with the given content and the default style.
/// - [`Line::styled`] creates a line with the given content and style.
///
/// # Conversion Methods
///
/// - [`Line::from`] creates a `Line` from a [`String`].
/// - [`Line::from`] creates a `Line` from a [`&str`].
/// - [`Line::from`] creates a `Line` from a [`Vec`] of [`Span`]s.
/// - [`Line::from`] creates a `Line` from a `&[Into<Span>]`.
/// - [`Line::from`] creates a `Line` from single [`Span`].
/// - [`Line::from`] creates a `Line` that borrows the content of a `&Line`.
/// - [`String::from`] converts a line into a [`String`].
/// - [`Line::from_iter`] creates a line from an iterator of items that are convertible to [`Span`].
/// - [`Line::into_owned`] converts a line into a `Line<'static>` that owns its content.
///
/// # Setter Methods
///
/// These methods are fluent setters. They return a `Line` with the property set.
///
/// - [`Line::spans`] sets the content of the line.
/// - [`Line::style`] sets the style of the line.
/// - [`Line::alignment`] sets the alignment of the line.
/// - [`Line::left_aligned`] sets the alignment of the line to [`Alignment::Left`].
/// - [`Line::centered`] sets the alignment of the line to [`Alignment::Center`].
/// - [`Line::right_aligned`] sets the alignment of the line to [`Alignment::Right`].
/// - [`Line::overflow`] sets what the line shows where it is cut off.
///
/// # Iteration Methods
///
/// - [`Line::iter`] returns an iterator over the spans of this line.
/// - [`Line::iter_mut`] returns a mutable iterator over the spans of this line.
/// - [`Line::into_iter`] returns an iterator over the spans of this line.
///
/// # Other Methods
///
/// - [`Line::patch_style`] patches the style of the line, adding modifiers from the given style.
/// - [`Line::reset_style`] resets the style of the line.
/// - [`Line::width`] returns the unicode width of the content held by this line.
/// - [`Line::styled_graphemes`] returns an iterator over the graphemes held by this line.
/// - [`Line::push_span`] adds a span to the line.
///
/// # Compatibility Notes
///
/// Before v0.26.0, [`Line`] did not have a `style` field and instead relied on only the styles that
/// were set on each [`Span`] contained in the `spans` field. The [`Line::patch_style`] method was
/// the only way to set the overall style for individual lines. For this reason, this field may not
/// be supported yet by all widgets (outside of the `ratatui` crate itself).
///
/// # Examples
///
/// ## Creating Lines
/// [`Line`]s can be created from [`Span`]s, [`String`]s, and [`&str`]s. They can be styled with a
/// [`Style`].
///
/// ```rust
/// use ratatui_core::style::{Color, Modifier, Style, Stylize};
/// use ratatui_core::text::{Line, Span};
///
/// let style = Style::new().yellow();
/// let line = Line::raw("Hello, world!").style(style);
/// let line = Line::styled("Hello, world!", style);
/// let line = Line::styled("Hello, world!", (Color::Yellow, Modifier::BOLD));
///
/// let line = Line::from("Hello, world!");
/// let line = Line::from(String::from("Hello, world!"));
/// let line = Line::from(vec![
///     Span::styled("Hello", Style::new().blue()),
///     Span::raw(" world!"),
/// ]);
/// ```
///
/// ## Styling Lines
///
/// The line's [`Style`] is used by the rendering widget to determine how to style the line. Each
/// [`Span`] in the line will be styled with the [`Style`] of the line, and then with its own
/// [`Style`]. If the line is longer than the available space, the style is applied to the entire
/// line, and the line is truncated. `Line` also implements [`Styled`] which means you can use the
/// methods of the [`Stylize`] trait.
///
/// ```rust
/// use ratatui_core::style::{Color, Modifier, Style, Stylize};
/// use ratatui_core::text::Line;
///
/// let line = Line::from("Hello world!").style(Style::new().yellow().italic());
/// let line = Line::from("Hello world!").style(Color::Yellow);
/// let line = Line::from("Hello world!").style((Color::Yellow, Color::Black));
/// let line = Line::from("Hello world!").style((Color::Yellow, Modifier::ITALIC));
/// let line = Line::from("Hello world!").yellow().italic();
/// ```
///
/// ## Aligning Lines
///
/// The line's [`Alignment`] is used by the rendering widget to determine how to align the line
/// within the available space. If the line is longer than the available space, the alignment is
/// ignored and the line is truncated.
///
/// ```rust
/// use ratatui_core::layout::Alignment;
/// use ratatui_core::text::Line;
///
/// let line = Line::from("Hello world!").alignment(Alignment::Right);
/// let line = Line::from("Hello world!").centered();
/// let line = Line::from("Hello world!").left_aligned();
/// let line = Line::from("Hello world!").right_aligned();
/// ```
///
/// ## Truncating Lines
///
/// When a line is wider than the area it is rendered in, the alignment decides which side is cut
/// off: a left-aligned line loses its end, a right-aligned line loses its start, and a centered
/// line loses both. By default the line is cut without a marker. Set an [`Overflow`] to draw a
/// marker such as `…` where the line is cut off.
///
/// ```rust
/// use ratatui_core::text::{Line, Overflow};
///
/// let line = Line::from("Hello world!").overflow(Overflow::Ellipsis);
/// let line = Line::from("Hello world!").overflow(Overflow::Custom("...".into()));
/// ```
///
/// ## Rendering Lines
///
/// `Line` implements the [`Widget`] trait, which means it can be rendered to a [`Buffer`].
///
/// ```rust
/// use ratatui_core::buffer::Buffer;
/// use ratatui_core::layout::Rect;
/// use ratatui_core::style::{Style, Stylize};
/// use ratatui_core::text::Line;
/// use ratatui_core::widgets::Widget;
///
/// # fn render(area: Rect, buf: &mut Buffer) {
/// // in another widget's render method
/// let line = Line::from("Hello world!").style(Style::new().yellow().italic());
/// line.render(area, buf);
/// # }
/// ```
///
/// Or you can use the `render_widget` method on the `Frame` in a `Terminal::draw` closure.
///
/// ```rust,ignore
/// # use ratatui::{Frame, layout::Rect, text::Line};
/// # fn draw(frame: &mut Frame, area: Rect) {
/// let line = Line::from("Hello world!");
/// frame.render_widget(line, area);
/// # }
/// ```
/// ## Rendering Lines with a Paragraph widget
///
/// Usually apps will use the `Paragraph` widget instead of rendering a [`Line`] directly as it
/// provides more functionality.
///
/// ```rust,ignore
/// use ratatui::{
///     buffer::Buffer,
///     layout::Rect,
///     style::Stylize,
///     text::Line,
///     widgets::{Paragraph, Widget, Wrap},
/// };
///
/// # fn render(area: Rect, buf: &mut Buffer) {
/// let line = Line::from("Hello world!").yellow().italic();
/// Paragraph::new(line)
///     .wrap(Wrap { trim: true })
///     .render(area, buf);
/// # }
/// ```
///
/// [`Stylize`]: crate::style::Stylize
#[derive(Default, Clone, Eq, PartialEq, Hash)]
pub struct Line<'a> {
    /// The style of this line of text.
    pub style: Style,

    /// The alignment of this line of text.
    pub alignment: Option<Alignment>,

    /// The spans that make up this line of text.
    pub spans: Vec<Span<'a>>,

    /// What to show where the line is cut off. `None` uses the overflow of the parent widget.
    ///
    /// Boxed so that lines that don't set an overflow stay small.
    overflow: Option<Box<Overflow<'a>>>,
}

impl fmt::Debug for Line<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.spans.is_empty() {
            f.write_str("Line::default()")?;
        } else if self.spans.len() == 1 && self.spans[0].style == Style::default() {
            f.write_str(r#"Line::from(""#)?;
            f.write_str(&self.spans[0].content)?;
            f.write_str(r#"")"#)?;
        } else if self.spans.len() == 1 {
            f.write_str("Line::from(")?;
            self.spans[0].fmt(f)?;
            f.write_str(")")?;
        } else {
            f.write_str("Line::from_iter(")?;
            f.debug_list().entries(&self.spans).finish()?;
            f.write_str(")")?;
        }
        self.style.fmt_stylize(f)?;
        match self.alignment {
            Some(Alignment::Left) => f.write_str(".left_aligned()")?,
            Some(Alignment::Center) => f.write_str(".centered()")?,
            Some(Alignment::Right) => f.write_str(".right_aligned()")?,
            None => {}
        }
        if let Some(overflow) = &self.overflow {
            write!(f, ".overflow(Overflow::{overflow:?})")?;
        }
        Ok(())
    }
}

fn cow_to_spans<'a>(content: impl Into<Cow<'a, str>>) -> Vec<Span<'a>> {
    match content.into() {
        Cow::Borrowed(s) => s.lines().map(Span::raw).collect(),
        Cow::Owned(s) if s.is_empty() => Vec::new(),
        Cow::Owned(s) => match into_single_line(s) {
            Ok(line) => vec![Span::raw(line)],
            Err(s) => s.lines().map(|v| Span::raw(v.to_string())).collect(),
        },
    }
}

/// Converts an owned string that [`str::lines`] would split into exactly one line into that line,
/// reusing the allocation.
///
/// Strips a single trailing `\n` or `\r\n`, as [`str::lines`] does. Returns the string unchanged
/// in `Err` if it contains any other newline.
pub fn into_single_line(mut s: String) -> Result<String, String> {
    let line_len = match s.strip_suffix('\n') {
        Some(rest) if rest.contains('\n') => return Err(s),
        Some(rest) => rest.strip_suffix('\r').unwrap_or(rest).len(),
        None if s.contains('\n') => return Err(s),
        None => return Ok(s),
    };
    s.truncate(line_len);
    Ok(s)
}

impl<'a> Line<'a> {
    /// Create a line with the default style.
    ///
    /// `content` can be any type that is convertible to [`Cow<str>`] (e.g. [`&str`], [`String`],
    /// [`Cow<str>`], or your own type that implements [`Into<Cow<str>>`]).
    ///
    /// A [`Line`] can specify a [`Style`], which will be applied before the style of each [`Span`]
    /// in the line.
    ///
    /// Any newlines in the content are removed.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use std::borrow::Cow;
    ///
    /// use ratatui_core::text::Line;
    ///
    /// Line::raw("test content");
    /// Line::raw(String::from("test content"));
    /// Line::raw(Cow::from("test content"));
    /// ```
    pub fn raw<T>(content: T) -> Self
    where
        T: Into<Cow<'a, str>>,
    {
        Self {
            spans: cow_to_spans(content),
            ..Default::default()
        }
    }

    /// Create a line with the given style.
    ///
    /// `content` can be any type that is convertible to [`Cow<str>`] (e.g. [`&str`], [`String`],
    /// [`Cow<str>`], or your own type that implements [`Into<Cow<str>>`]).
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// # Examples
    ///
    /// Any newlines in the content are removed.
    ///
    /// ```rust
    /// use std::borrow::Cow;
    ///
    /// use ratatui_core::style::{Style, Stylize};
    /// use ratatui_core::text::Line;
    ///
    /// let style = Style::new().yellow().italic();
    /// Line::styled("My text", style);
    /// Line::styled(String::from("My text"), style);
    /// Line::styled(Cow::from("test content"), style);
    /// ```
    ///
    /// [`Color`]: crate::style::Color
    pub fn styled<T, S>(content: T, style: S) -> Self
    where
        T: Into<Cow<'a, str>>,
        S: Into<Style>,
    {
        Self {
            spans: cow_to_spans(content),
            style: style.into(),
            ..Default::default()
        }
    }

    /// Sets the spans of this line of text.
    ///
    /// `spans` accepts any iterator that yields items that are convertible to [`Span`] (e.g.
    /// [`&str`], [`String`], [`Span`], or your own type that implements [`Into<Span>`]).
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::style::Stylize;
    /// use ratatui_core::text::Line;
    ///
    /// let line = Line::default().spans(vec!["Hello".blue(), " world!".green()]);
    /// let line = Line::default().spans([1, 2, 3].iter().map(|i| format!("Item {}", i)));
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn spans<I>(mut self, spans: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<Span<'a>>,
    {
        self.spans = spans.into_iter().map(Into::into).collect();
        self
    }

    /// Sets the style of this line of text.
    ///
    /// Defaults to [`Style::default()`].
    ///
    /// Note: This field was added in v0.26.0. Prior to that, the style of a line was determined
    /// only by the style of each [`Span`] contained in the line. For this reason, this field may
    /// not be supported by all widgets (outside of the `ratatui` crate itself).
    ///
    /// When rendered as part of a [`Text`], this style is patched on top of the text's style. Each
    /// [`Span`] style is then patched on top, so fields set by a span take precedence.
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// # Examples
    /// ```rust
    /// use ratatui_core::style::{Style, Stylize};
    /// use ratatui_core::text::Line;
    ///
    /// let mut line = Line::from("foo").style(Style::new().red());
    /// ```
    ///
    /// [`Color`]: crate::style::Color
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn style<S: Into<Style>>(mut self, style: S) -> Self {
        self.style = style.into();
        self
    }

    /// Sets the target alignment for this line of text.
    ///
    /// Defaults to: [`None`], meaning the alignment is determined by the rendering widget.
    /// Setting the alignment of a Line generally overrides the alignment of its
    /// parent Text or Widget.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::layout::Alignment;
    /// use ratatui_core::text::Line;
    ///
    /// let mut line = Line::from("Hi, what's up?");
    /// assert_eq!(None, line.alignment);
    /// assert_eq!(
    ///     Some(Alignment::Right),
    ///     line.alignment(Alignment::Right).alignment
    /// )
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn alignment(self, alignment: Alignment) -> Self {
        Self {
            alignment: Some(alignment),
            ..self
        }
    }

    /// Left-aligns this line of text.
    ///
    /// Convenience shortcut for `Line::alignment(Alignment::Left)`.
    /// Setting the alignment of a Line generally overrides the alignment of its
    /// parent Text or Widget, with the default alignment being inherited from the parent.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::text::Line;
    ///
    /// let line = Line::from("Hi, what's up?").left_aligned();
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn left_aligned(self) -> Self {
        self.alignment(Alignment::Left)
    }

    /// Center-aligns this line of text.
    ///
    /// Convenience shortcut for `Line::alignment(Alignment::Center)`.
    /// Setting the alignment of a Line generally overrides the alignment of its
    /// parent Text or Widget, with the default alignment being inherited from the parent.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::text::Line;
    ///
    /// let line = Line::from("Hi, what's up?").centered();
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn centered(self) -> Self {
        self.alignment(Alignment::Center)
    }

    /// Right-aligns this line of text.
    ///
    /// Convenience shortcut for `Line::alignment(Alignment::Right)`.
    /// Setting the alignment of a Line generally overrides the alignment of its
    /// parent Text or Widget, with the default alignment being inherited from the parent.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::text::Line;
    ///
    /// let line = Line::from("Hi, what's up?").right_aligned();
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn right_aligned(self) -> Self {
        self.alignment(Alignment::Right)
    }

    /// Sets what this line shows where it is cut off because it is wider than its area.
    ///
    /// The alignment decides which side is cut off: a left-aligned line loses its end, a
    /// right-aligned line loses its start, and a centered line loses both. See [`Overflow`] for the
    /// available markers and how they are styled.
    ///
    /// Defaults to the overflow of the parent [`Text`], which is [`Overflow::Clip`] unless set with
    /// [`Text::overflow`]. A line rendered on its own is clipped by default.
    ///
    /// The overflow applies when the line is rendered with its [`Widget`] implementation, on its
    /// own or as part of a [`Text`]. Widgets that lay out text themselves, such as `Paragraph`,
    /// ignore it.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::buffer::Buffer;
    /// use ratatui_core::layout::Rect;
    /// use ratatui_core::text::{Line, Overflow};
    /// use ratatui_core::widgets::Widget;
    ///
    /// let line = Line::from("Hello world!").overflow(Overflow::Ellipsis);
    /// let mut buf = Buffer::empty(Rect::new(0, 0, 8, 3));
    /// line.clone()
    ///     .left_aligned()
    ///     .render(Rect::new(0, 0, 8, 1), &mut buf);
    /// line.clone()
    ///     .centered()
    ///     .render(Rect::new(0, 1, 8, 1), &mut buf);
    /// line.right_aligned().render(Rect::new(0, 2, 8, 1), &mut buf);
    /// assert_eq!(
    ///     buf,
    ///     Buffer::with_lines(["Hello w…", "…lo wor…", "… world!"])
    /// );
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn overflow(self, overflow: Overflow<'a>) -> Self {
        Self {
            overflow: Some(Box::new(overflow)),
            ..self
        }
    }

    /// Returns the width of the underlying string.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::style::Stylize;
    /// use ratatui_core::text::Line;
    ///
    /// let line = Line::from(vec!["Hello".blue(), " world!".green()]);
    /// assert_eq!(12, line.width());
    /// ```
    #[must_use]
    pub fn width(&self) -> usize {
        UnicodeWidthStr::width(self)
    }

    /// Returns an iterator over the graphemes held by this line.
    ///
    /// `base_style` is the [`Style`] that will be patched with each grapheme [`Style`] to get
    /// the resulting [`Style`].
    ///
    /// `base_style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`],
    /// or your own type that implements [`Into<Style>`]).
    ///
    /// # Examples
    ///
    /// ```rust
    /// use std::iter::Iterator;
    ///
    /// use ratatui_core::style::{Color, Style};
    /// use ratatui_core::text::{Line, StyledGrapheme};
    ///
    /// let line = Line::styled("Text", Style::default().fg(Color::Yellow));
    /// let style = Style::default().fg(Color::Green).bg(Color::Black);
    /// assert_eq!(
    ///     line.styled_graphemes(style)
    ///         .collect::<Vec<StyledGrapheme>>(),
    ///     vec![
    ///         StyledGrapheme::new("T", Style::default().fg(Color::Yellow).bg(Color::Black)),
    ///         StyledGrapheme::new("e", Style::default().fg(Color::Yellow).bg(Color::Black)),
    ///         StyledGrapheme::new("x", Style::default().fg(Color::Yellow).bg(Color::Black)),
    ///         StyledGrapheme::new("t", Style::default().fg(Color::Yellow).bg(Color::Black)),
    ///     ]
    /// );
    /// ```
    ///
    /// [`Color`]: crate::style::Color
    pub fn styled_graphemes<S: Into<Style>>(
        &'a self,
        base_style: S,
    ) -> impl Iterator<Item = StyledGrapheme<'a>> {
        let style = base_style.into().patch(self.style);
        self.spans
            .iter()
            .flat_map(move |span| span.styled_graphemes(style))
    }

    /// Patches the style of this Line, adding modifiers from the given style.
    ///
    /// This is useful for when you want to apply a style to a line that already has some styling.
    /// In contrast to [`Line::style`], this method will not overwrite the existing style, but
    /// instead will add the given style's modifiers to this Line's style.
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
    /// use ratatui_core::text::Line;
    ///
    /// let line = Line::styled("My text", Modifier::ITALIC);
    ///
    /// let styled_line = Line::styled("My text", (Color::Yellow, Modifier::ITALIC));
    ///
    /// assert_eq!(styled_line, line.patch_style(Color::Yellow));
    /// ```
    ///
    /// [`Color`]: crate::style::Color
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn patch_style<S: Into<Style>>(mut self, style: S) -> Self {
        self.style = self.style.patch(style);
        self
    }

    /// Resets the style of this Line.
    ///
    /// Equivalent to calling `patch_style(Style::reset())`.
    ///
    /// This is a fluent setter method which must be chained or used as it consumes self
    ///
    /// # Examples
    ///
    /// ```rust
    /// # let style = Style::default().yellow();
    /// use ratatui_core::style::{Style, Stylize};
    /// use ratatui_core::text::Line;
    ///
    /// let line = Line::styled("My text", style);
    ///
    /// assert_eq!(Style::reset(), line.reset_style().style);
    /// ```
    #[must_use = "method moves the value of self and returns the modified value"]
    pub fn reset_style(self) -> Self {
        self.patch_style(Style::reset())
    }

    /// Returns an iterator over the spans of this line.
    pub fn iter(&self) -> core::slice::Iter<'_, Span<'a>> {
        self.spans.iter()
    }

    /// Returns a mutable iterator over the spans of this line.
    pub fn iter_mut(&mut self) -> core::slice::IterMut<'_, Span<'a>> {
        self.spans.iter_mut()
    }

    /// Adds a span to the line.
    ///
    /// `span` can be any type that is convertible into a `Span`. For example, you can pass a
    /// `&str`, a `String`, or a `Span`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::text::{Line, Span};
    ///
    /// let mut line = Line::from("Hello, ");
    /// line.push_span(Span::raw("world!"));
    /// line.push_span(" How are you?");
    /// ```
    pub fn push_span<T: Into<Span<'a>>>(&mut self, span: T) {
        self.spans.push(span.into());
    }

    /// Converts this `Line` into a `Line<'static>` that owns all of its content, cloning content
    /// only where it is borrowed.
    ///
    /// Use this when a line needs to outlive the data it borrows from, for example to store styled
    /// text in your app state without adding a lifetime parameter, or to send it to another
    /// thread. Each span is converted with [`Span::into_owned`]. The style, alignment, and
    /// overflow of the line and the style of each span are kept.
    ///
    /// [`Clone`] does not do this: a cloned `Line<'a>` still borrows its content and keeps the
    /// `'a` lifetime.
    ///
    /// # Example
    ///
    /// ```rust
    /// use ratatui_core::style::Stylize;
    /// use ratatui_core::text::Line;
    ///
    /// struct App {
    ///     title: Line<'static>,
    /// }
    ///
    /// let name = String::from("inbox");
    /// let line = Line::from(vec!["Folder: ".bold(), name.as_str().into()]).centered();
    /// let app = App {
    ///     title: line.into_owned(),
    /// };
    /// drop(name);
    ///
    /// assert_eq!(app.title.to_string(), "Folder: inbox");
    /// ```
    #[must_use]
    pub fn into_owned(self) -> Line<'static> {
        Line {
            style: self.style,
            alignment: self.alignment,
            spans: self.spans.into_iter().map(Span::into_owned).collect(),
            overflow: self
                .overflow
                .map(|overflow| Box::new(overflow.into_owned())),
        }
    }
}

impl UnicodeWidthStr for Line<'_> {
    fn width(&self) -> usize {
        self.spans.iter().map(UnicodeWidthStr::width).sum()
    }

    fn width_cjk(&self) -> usize {
        self.spans.iter().map(UnicodeWidthStr::width_cjk).sum()
    }
}

impl<'a> IntoIterator for Line<'a> {
    type Item = Span<'a>;
    type IntoIter = alloc::vec::IntoIter<Span<'a>>;

    fn into_iter(self) -> Self::IntoIter {
        self.spans.into_iter()
    }
}

impl<'a> IntoIterator for &'a Line<'a> {
    type Item = &'a Span<'a>;
    type IntoIter = core::slice::Iter<'a, Span<'a>>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a> IntoIterator for &'a mut Line<'a> {
    type Item = &'a mut Span<'a>;
    type IntoIter = core::slice::IterMut<'a, Span<'a>>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

impl From<String> for Line<'_> {
    fn from(s: String) -> Self {
        Self::raw(s)
    }
}

impl<'a> From<&'a str> for Line<'a> {
    fn from(s: &'a str) -> Self {
        Self::raw(s)
    }
}

impl<'a> From<&'a String> for Line<'a> {
    fn from(s: &'a String) -> Self {
        Self::raw(s)
    }
}

impl<'a> From<Cow<'a, str>> for Line<'a> {
    fn from(s: Cow<'a, str>) -> Self {
        Self::raw(s)
    }
}

impl<'a> From<Vec<Span<'a>>> for Line<'a> {
    fn from(spans: Vec<Span<'a>>) -> Self {
        Self {
            spans,
            ..Default::default()
        }
    }
}

impl<'a, 'b, T> From<&'b [T]> for Line<'a>
where
    T: Into<Span<'a>> + Clone,
{
    fn from(value: &'b [T]) -> Self {
        Self {
            spans: value.iter().cloned().map(Into::into).collect(),
            ..Default::default()
        }
    }
}

/// Creates a `Line` that borrows its content from another `Line`.
///
/// The new line keeps the style, alignment, and overflow of the original line. It allocates a new
/// `Vec` of spans, but each span borrows its content from the original (see the `From<&Span>` impl
/// on [`Span`]), so no string data is copied. This is cheaper than [`Clone::clone`] when the
/// original line owns its span strings.
///
/// # Examples
///
/// ```rust
/// use std::borrow::Cow;
///
/// use ratatui_core::style::Stylize;
/// use ratatui_core::text::Line;
///
/// let stored = Line::from(vec![
///     String::from("hello ").red(),
///     String::from("world").bold(),
/// ])
/// .centered();
/// let borrowed = Line::from(&stored);
/// assert_eq!(borrowed, stored);
/// assert!(
///     borrowed
///         .spans
///         .iter()
///         .all(|span| matches!(span.content, Cow::Borrowed(_)))
/// );
/// ```
impl<'b, 'a: 'b> From<&'b Line<'a>> for Line<'b> {
    fn from(line: &'b Line<'a>) -> Self {
        Self {
            style: line.style,
            alignment: line.alignment,
            spans: line.spans.iter().map(Span::from).collect(),
            overflow: line
                .overflow
                .as_deref()
                .map(|overflow| Box::new(overflow.into())),
        }
    }
}

impl<'a> From<Span<'a>> for Line<'a> {
    fn from(span: Span<'a>) -> Self {
        Self::from(vec![span])
    }
}

impl<'a> From<Line<'a>> for String {
    fn from(line: Line<'a>) -> Self {
        line.iter().fold(Self::new(), |mut acc, s| {
            acc.push_str(s.content.as_ref());
            acc
        })
    }
}

impl<'a, T> FromIterator<T> for Line<'a>
where
    T: Into<Span<'a>>,
{
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Self::from(iter.into_iter().map(Into::into).collect::<Vec<_>>())
    }
}

/// Adds a `Span` to a `Line`, returning a new `Line` with the `Span` added.
impl<'a> core::ops::Add<Span<'a>> for Line<'a> {
    type Output = Self;

    fn add(mut self, rhs: Span<'a>) -> Self::Output {
        self.spans.push(rhs);
        self
    }
}

/// Adds two `Line`s together, returning a new `Text` with the contents of the two `Line`s.
impl<'a> core::ops::Add<Self> for Line<'a> {
    type Output = Text<'a>;

    fn add(self, rhs: Self) -> Self::Output {
        Text::from(vec![self, rhs])
    }
}

impl<'a> core::ops::AddAssign<Span<'a>> for Line<'a> {
    fn add_assign(&mut self, rhs: Span<'a>) {
        self.spans.push(rhs);
    }
}

impl<'a> Extend<Span<'a>> for Line<'a> {
    fn extend<T: IntoIterator<Item = Span<'a>>>(&mut self, iter: T) {
        self.spans.extend(iter);
    }
}

impl Widget for Line<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Widget::render(&self, area, buf);
    }
}

impl Widget for &Line<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        self.render_with_alignment(area, buf, None, &Overflow::Clip);
    }
}

impl Line<'_> {
    /// An internal implementation method for `Widget::render` that allows the parent widget to
    /// define a default alignment and overflow, to be used if the line does not set its own.
    pub(crate) fn render_with_alignment(
        &self,
        area: Rect,
        buf: &mut Buffer,
        parent_alignment: Option<Alignment>,
        parent_overflow: &Overflow,
    ) {
        let area = area.intersection(buf.area);
        if area.is_empty() {
            return;
        }
        let area = Rect { height: 1, ..area };
        let line_width = self.width();
        if line_width == 0 {
            return;
        }

        buf.set_style(area, self.style);

        let alignment = self.alignment.or(parent_alignment);

        let area_width = usize::from(area.width);
        let can_render_complete_line = line_width <= area_width;
        if can_render_complete_line {
            let indent_width = match alignment {
                Some(Alignment::Center) => (area_width.saturating_sub(line_width)) / 2,
                Some(Alignment::Right) => area_width.saturating_sub(line_width),
                Some(Alignment::Left) | None => 0,
            };
            let indent_width = u16::try_from(indent_width).unwrap_or(u16::MAX);
            let area = area.indent_x(indent_width);
            render_spans(&self.spans, area, buf, 0, None, None);
        } else {
            // There is not enough space to render the whole line. The alignment decides how many
            // columns to skip at the start, and the area width cuts off the end.
            let skip_width = match alignment {
                Some(Alignment::Center) => (line_width.saturating_sub(area_width)) / 2,
                Some(Alignment::Right) => line_width.saturating_sub(area_width),
                Some(Alignment::Left) | None => 0,
            };
            let window_end = skip_width.saturating_add(area_width);
            let marker = self.overflow.as_deref().unwrap_or(parent_overflow).marker();
            let marker_width = marker.as_ref().map_or(0, Span::width);
            // Each marker takes the style of the column it covers next to the visible text.
            let start_column = skip_width.saturating_add(marker_width.saturating_sub(1));
            let end_column = window_end.saturating_sub(marker_width.max(1));
            let start_marker = marker
                .as_ref()
                .filter(|_| skip_width > 0)
                .map(|marker| marker_over(marker, &self.spans, start_column));
            let end_marker = marker
                .as_ref()
                .filter(|_| window_end < line_width)
                .map(|marker| marker_over(marker, &self.spans, end_column));
            render_spans(&self.spans, area, buf, skip_width, start_marker, end_marker);
        }
    }
}

/// Styles an overflow marker that is drawn over the given column of the line, so that it takes the
/// style of the text it replaces.
fn marker_over<'a>(marker: &'a Span, spans: &[Span], column: usize) -> Span<'a> {
    let mut span_end = 0usize;
    let replaced_style = spans
        .iter()
        .find(|span| {
            span_end = span_end.saturating_add(span.width());
            span_end > column
        })
        .map_or_else(Style::default, |span| span.style);
    Span::styled(marker.content.as_ref(), replaced_style.patch(marker.style))
}

/// Renders the part of the line that starts `skip_width` columns in and fits in `area`, with an
/// optional marker before and after it.
///
/// The markers take the place of the outermost columns of the area. When a wide grapheme next to a
/// marker does not fit, it is left out and the marker stays next to the remaining text, so the
/// empty columns end up between the marker and the edge of the area.
fn render_spans(
    spans: &[Span],
    area: Rect,
    buf: &mut Buffer,
    skip_width: usize,
    start_marker: Option<Span>,
    end_marker: Option<Span>,
) {
    let start_width = start_marker.as_ref().map_or(0, Span::width);
    let end_width = end_marker.as_ref().map_or(0, Span::width);
    // Without an end marker, the edge of the area cuts off the end of the text.
    let text_width = end_marker
        .as_ref()
        .map(|_| usize::from(area.width).saturating_sub(start_width.saturating_add(end_width)));
    let mut visible =
        spans_in_window(spans, skip_width.saturating_add(start_width), text_width).peekable();
    let gap = visible.peek().map_or(0, |&(_, _, gap)| gap);

    let mut area = area.indent_x(u16::try_from(gap).unwrap_or(u16::MAX));
    let start = start_marker.map(|marker| (marker, start_width));
    let text = visible.map(|(span, width, _)| (span, width));
    let end = end_marker.map(|marker| (marker, end_width));
    for (span, width) in start.into_iter().chain(text).chain(end) {
        if area.is_empty() {
            break;
        }
        span.render(area, buf);
        area = area.indent_x(u16::try_from(width).unwrap_or(u16::MAX));
    }
}

/// Returns the spans that are visible in a window that starts `skip_width` columns into the line
/// and is `max_width` columns wide, or unbounded if `max_width` is `None`.
///
/// Each item holds a span, its width, and the number of columns to leave empty before it. A wide
/// grapheme that is only partly inside the window is left out. At the start of the window, this
/// leaves empty columns before the first span. At the end, the window is left partly empty.
fn spans_in_window<'a>(
    spans: &'a [Span],
    skip_width: usize,
    max_width: Option<usize>,
) -> impl Iterator<Item = (Span<'a>, usize, usize)> {
    spans
        .iter()
        .scan((skip_width, max_width), |(skip_width, room), span| {
            if *room == Some(0) {
                return None;
            }
            let span_width = span.width();
            if *skip_width >= span_width {
                *skip_width = skip_width.saturating_sub(span_width);
                return Some(None);
            }

            let mut content = span.content.as_ref();
            let mut width = span_width;
            let mut gap = 0;
            if *skip_width > 0 {
                let visible_width = span_width.saturating_sub(*skip_width);
                (content, width) = content.unicode_truncate_start(visible_width);
                gap = visible_width.saturating_sub(width);
                *skip_width = 0;
            }
            if let Some(room) = room {
                let (visible, visible_width) = truncate_end(content, room.saturating_sub(gap));
                *room = if visible.len() < content.len() {
                    0
                } else {
                    room.saturating_sub(gap.saturating_add(visible_width))
                };
                (content, width) = (visible, visible_width);
            }
            Some(Some((Span::styled(content, span.style), width, gap)))
        })
        .flatten()
}

/// Cuts `content` after the last grapheme that fits in `max_width` columns, returning the kept
/// content and the columns it covers.
///
/// Graphemes are measured the way [`Span`] renders them: control characters take no space and
/// other graphemes take their cell width.
fn truncate_end(content: &str, max_width: usize) -> (&str, usize) {
    let mut width = 0usize;
    for (index, grapheme) in content.grapheme_indices(true) {
        if grapheme.contains(char::is_control) {
            continue;
        }
        let next_width = width.saturating_add(usize::from(grapheme.cell_width()));
        if next_width > max_width {
            return (content.get(..index).unwrap_or_default(), width);
        }
        width = next_width;
    }
    (content, width)
}

/// A trait for converting a value to a [`Line`].
///
/// This trait is automatically implemented for any type that implements the [`Display`] trait. As
/// such, `ToLine` shouldn't be implemented directly: [`Display`] should be implemented instead, and
/// you get the `ToLine` implementation for free.
///
/// [`Display`]: std::fmt::Display
pub trait ToLine {
    /// Converts the value to a [`Line`].
    fn to_line(&self) -> Line<'_>;
}

/// # Panics
///
/// In this implementation, the `to_line` method panics if the `Display` implementation returns an
/// error. This indicates an incorrect `Display` implementation since `fmt::Write for String` never
/// returns an error itself.
impl<T: fmt::Display> ToLine for T {
    fn to_line(&self) -> Line<'_> {
        Line::from(self.to_string())
    }
}

impl fmt::Display for Line<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for span in &self.spans {
            write!(f, "{span}")?;
        }
        Ok(())
    }
}

impl Styled for Line<'_> {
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
    #[cfg(not(feature = "std"))]
    extern crate std;

    use alloc::format;
    use core::iter;
    use std::dbg;

    use rstest::{fixture, rstest};

    use super::*;
    use crate::style::{Color, Modifier, Stylize};

    #[fixture]
    fn small_buf() -> Buffer {
        Buffer::empty(Rect::new(0, 0, 10, 1))
    }

    #[test]
    fn raw_str() {
        let line = Line::raw("test content");
        assert_eq!(line.spans, [Span::raw("test content")]);
        assert_eq!(line.alignment, None);

        let line = Line::raw("a\nb");
        assert_eq!(line.spans, [Span::raw("a"), Span::raw("b")]);
        assert_eq!(line.alignment, None);
    }

    #[test]
    fn styled_str() {
        let style = Style::new().yellow();
        let content = "Hello, world!";
        let line = Line::styled(content, style);
        assert_eq!(line.spans, [Span::raw(content)]);
        assert_eq!(line.style, style);
    }

    #[test]
    fn styled_string() {
        let style = Style::new().yellow();
        let content = String::from("Hello, world!");
        let line = Line::styled(content.clone(), style);
        assert_eq!(line.spans, [Span::raw(content)]);
        assert_eq!(line.style, style);
    }

    #[test]
    fn styled_cow() {
        let style = Style::new().yellow();
        let content = Cow::from("Hello, world!");
        let line = Line::styled(content.clone(), style);
        assert_eq!(line.spans, [Span::raw(content)]);
        assert_eq!(line.style, style);
    }

    #[test]
    fn spans_vec() {
        let line = Line::default().spans(vec!["Hello".blue(), " world!".green()]);
        assert_eq!(
            line.spans,
            vec![
                Span::styled("Hello", Style::new().blue()),
                Span::styled(" world!", Style::new().green()),
            ]
        );
    }

    #[test]
    fn spans_iter() {
        let line = Line::default().spans([1, 2, 3].iter().map(|i| format!("Item {i}")));
        assert_eq!(
            line.spans,
            vec![
                Span::raw("Item 1"),
                Span::raw("Item 2"),
                Span::raw("Item 3"),
            ]
        );
    }

    #[test]
    fn alignment() {
        let line = Line::from("This is left").alignment(Alignment::Left);
        assert_eq!(Some(Alignment::Left), line.alignment);

        let line = Line::from("This is default");
        assert_eq!(None, line.alignment);
    }

    #[test]
    fn width() {
        let line = Line::from(vec![
            Span::styled("My", Style::default().fg(Color::Yellow)),
            Span::raw(" text"),
        ]);
        assert_eq!(7, line.width());

        let empty_line = Line::default();
        assert_eq!(0, empty_line.width());
    }

    #[test]
    fn from_string() {
        let s = String::from("Hello, world!");
        let line = Line::from(s);
        assert_eq!(line.spans, [Span::from("Hello, world!")]);

        let s = String::from("Hello\nworld!");
        let line = Line::from(s);
        assert_eq!(line.spans, [Span::from("Hello"), Span::from("world!")]);
    }

    #[test]
    fn from_string_ref() {
        let s = String::from("Hello, world!");
        let line = Line::from(&s);
        assert_eq!(line.spans, [Span::from("Hello, world!")]);
    }

    #[test]
    fn from_str() {
        let s = "Hello, world!";
        let line = Line::from(s);
        assert_eq!(line.spans, [Span::from("Hello, world!")]);

        let s = "Hello\nworld!";
        let line = Line::from(s);
        assert_eq!(line.spans, [Span::from("Hello"), Span::from("world!")]);
    }

    #[test]
    fn to_line() {
        let line = 42.to_line();
        assert_eq!(line.spans, [Span::from("42")]);
    }

    #[test]
    fn from_vec() {
        let spans = vec![
            Span::styled("Hello,", Style::default().fg(Color::Red)),
            Span::styled(" world!", Style::default().fg(Color::Green)),
        ];
        let line = Line::from(spans.clone());
        assert_eq!(line.spans, spans);
    }

    #[test]
    fn from_slice_of_spans() {
        let slice = [
            Span::from("Hello"),
            Span::from("world!"),
            Span::from("Extra"),
        ];
        let line = Line::from(&slice[0..2]);
        let line2 = Line::from(&slice[1..]);
        assert_eq!(line.spans, vec![Span::from("Hello"), Span::from("world!")]);
        assert_eq!(line2.spans, vec![Span::from("world!"), Span::from("Extra")]);
    }

    #[test]
    fn from_ref_line_borrows_owned_content() {
        let stored = Line::from(vec![
            Span::from(String::from("Hello ")).red(),
            Span::from(String::from("world!")).bold(),
        ])
        .style(Style::new().on_blue())
        .right_aligned();
        let line = Line::from(&stored);
        assert_eq!(line, stored);
        assert_eq!(line.style, Style::new().on_blue());
        assert_eq!(line.alignment, Some(Alignment::Right));
        for (span, stored_span) in line.iter().zip(&stored) {
            let Cow::Borrowed(content) = span.content else {
                panic!("expected borrowed content, got {:?}", span.content);
            };
            assert!(core::ptr::eq(content, stored_span.content.as_ref()));
        }
    }

    #[test]
    fn from_slice_of_strs() {
        let slice = ["Hello", "world!", "Extra"];
        let line = Line::from(&slice[0..2]);
        let line2 = Line::from(&slice[1..]);
        assert_eq!(line.spans, vec![Span::from("Hello"), Span::from("world!")]);
        assert_eq!(line2.spans, vec![Span::from("world!"), Span::from("Extra")]);
    }

    #[test]
    fn from_slice_of_strings() {
        let slice = [
            "Hello".to_string(),
            "world!".to_string(),
            "Extra".to_string(),
        ];
        let line = Line::from(&slice[0..2]);
        let line2 = Line::from(&slice[1..]);
        assert_eq!(line.spans, vec![Span::from("Hello"), Span::from("world!")]);
        assert_eq!(line2.spans, vec![Span::from("world!"), Span::from("Extra")]);
    }

    #[test]
    fn from_iter() {
        let line = Line::from_iter(vec!["Hello".blue(), " world!".green()]);
        assert_eq!(
            line.spans,
            vec![
                Span::styled("Hello", Style::new().blue()),
                Span::styled(" world!", Style::new().green()),
            ]
        );
    }

    #[test]
    fn collect() {
        let line: Line = iter::once("Hello".blue())
            .chain(iter::once(" world!".green()))
            .collect();
        assert_eq!(
            line.spans,
            vec![
                Span::styled("Hello", Style::new().blue()),
                Span::styled(" world!", Style::new().green()),
            ]
        );
    }

    #[test]
    fn from_span() {
        let span = Span::styled("Hello, world!", Style::default().fg(Color::Yellow));
        let line = Line::from(span.clone());
        assert_eq!(line.spans, [span]);
    }

    #[test]
    fn add_span() {
        assert_eq!(
            Line::raw("Red").red() + Span::raw("blue").blue(),
            Line {
                spans: vec![Span::raw("Red"), Span::raw("blue").blue()],
                style: Style::new().red(),
                alignment: None,
                overflow: None,
            },
        );
    }

    #[test]
    fn add_line() {
        assert_eq!(
            Line::raw("Red").red() + Line::raw("Blue").blue(),
            Text::from(vec![Line::raw("Red").red(), Line::raw("Blue").blue()])
        );
    }

    #[test]
    fn add_assign_span() {
        let mut line = Line::raw("Red").red();
        line += Span::raw("Blue").blue();
        assert_eq!(
            line,
            Line {
                spans: vec![Span::raw("Red"), Span::raw("Blue").blue()],
                style: Style::new().red(),
                alignment: None,
                overflow: None,
            },
        );
    }

    #[test]
    fn extend() {
        let mut line = Line::from("Hello, ");
        line.extend([Span::raw("world!")]);
        assert_eq!(line.spans, [Span::raw("Hello, "), Span::raw("world!")]);

        let mut line = Line::from("Hello, ");
        line.extend([Span::raw("world! "), Span::raw("How are you?")]);
        assert_eq!(
            line.spans,
            [
                Span::raw("Hello, "),
                Span::raw("world! "),
                Span::raw("How are you?")
            ]
        );
    }

    #[test]
    fn into_string() {
        let line = Line::from(vec![
            Span::styled("Hello,", Style::default().fg(Color::Red)),
            Span::styled(" world!", Style::default().fg(Color::Green)),
        ]);
        let s: String = line.into();
        assert_eq!(s, "Hello, world!");
    }

    #[test]
    fn styled_graphemes() {
        const RED: Style = Style::new().red();
        const GREEN: Style = Style::new().green();
        const BLUE: Style = Style::new().blue();
        const RED_ON_WHITE: Style = Style::new().red().on_white();
        const GREEN_ON_WHITE: Style = Style::new().green().on_white();
        const BLUE_ON_WHITE: Style = Style::new().blue().on_white();

        let line = Line::from(vec![
            Span::styled("He", RED),
            Span::styled("ll", GREEN),
            Span::styled("o!", BLUE),
        ]);
        let styled_graphemes = line
            .styled_graphemes(Style::new().bg(Color::White))
            .collect::<Vec<StyledGrapheme>>();
        assert_eq!(
            styled_graphemes,
            vec![
                StyledGrapheme::new("H", RED_ON_WHITE),
                StyledGrapheme::new("e", RED_ON_WHITE),
                StyledGrapheme::new("l", GREEN_ON_WHITE),
                StyledGrapheme::new("l", GREEN_ON_WHITE),
                StyledGrapheme::new("o", BLUE_ON_WHITE),
                StyledGrapheme::new("!", BLUE_ON_WHITE),
            ],
        );
    }

    #[test]
    fn display_line_from_vec() {
        let line_from_vec = Line::from(vec![Span::raw("Hello,"), Span::raw(" world!")]);

        assert_eq!(format!("{line_from_vec}"), "Hello, world!");
    }

    #[test]
    fn display_styled_line() {
        let styled_line = Line::styled("Hello, world!", Style::new().green().italic());

        assert_eq!(format!("{styled_line}"), "Hello, world!");
    }

    #[test]
    fn display_line_from_styled_span() {
        let styled_span = Span::styled("Hello, world!", Style::new().green().italic());
        let line_from_styled_span = Line::from(styled_span);

        assert_eq!(format!("{line_from_styled_span}"), "Hello, world!");
    }

    #[test]
    fn left_aligned() {
        let line = Line::from("Hello, world!").left_aligned();
        assert_eq!(line.alignment, Some(Alignment::Left));
    }

    #[test]
    fn centered() {
        let line = Line::from("Hello, world!").centered();
        assert_eq!(line.alignment, Some(Alignment::Center));
    }

    #[test]
    fn right_aligned() {
        let line = Line::from("Hello, world!").right_aligned();
        assert_eq!(line.alignment, Some(Alignment::Right));
    }

    #[test]
    pub fn push_span() {
        let mut line = Line::from("A");
        line.push_span(Span::raw("B"));
        line.push_span("C");
        assert_eq!(
            line.spans,
            vec![Span::raw("A"), Span::raw("B"), Span::raw("C")]
        );
    }

    #[test]
    fn into_owned() {
        let hello = String::from("hello");
        let line = Line::from(vec![hello.as_str().red(), Span::raw(" world")])
            .style(Style::new().on_blue())
            .centered();

        let owned: Line<'static> = line.into_owned();
        drop(hello);

        assert!(
            owned
                .spans
                .iter()
                .all(|span| matches!(span.content, Cow::Owned(_)))
        );
        assert_eq!(
            owned,
            Line::from(vec!["hello".red(), Span::raw(" world")])
                .style(Style::new().on_blue())
                .centered()
        );
    }

    #[test]
    fn into_owned_reuses_owned_content() {
        let content = String::from("hello");
        let ptr = content.as_ptr();

        let owned = Line::from(Span::raw(content)).into_owned();

        assert_eq!(owned.spans[0].content.as_ptr(), ptr);
    }

    #[test]
    fn overflow() {
        assert_eq!(Line::from("Hello").overflow, None);
        let line = Line::from("Hello").overflow(Overflow::Ellipsis);
        assert_eq!(line.overflow.as_deref(), Some(&Overflow::Ellipsis));
    }

    #[test]
    fn into_owned_keeps_overflow() {
        let marker = String::from(">");
        let line = Line::from("Hello").overflow(Overflow::Custom(marker.as_str().red()));

        let owned: Line<'static> = line.into_owned();
        drop(marker);

        assert_eq!(
            owned.overflow.as_deref(),
            Some(&Overflow::Custom(">".red()))
        );
    }

    #[test]
    fn from_ref_line_borrows_overflow() {
        let stored =
            Line::from("Hello").overflow(Overflow::Custom(Span::raw(String::from(">")).red()));
        let line = Line::from(&stored);
        assert_eq!(line, stored);
        let Some(Overflow::Custom(marker)) = line.overflow.as_deref() else {
            panic!("expected a custom marker, got {:?}", line.overflow);
        };
        assert!(matches!(marker.content, Cow::Borrowed(_)));
    }

    mod style {
        use super::*;

        #[test]
        fn style() {
            let line = Line::default().style(Style::new().red());
            assert_eq!(line.style, Style::new().red());
        }

        #[test]
        fn patch_style() {
            let raw_line = Line::styled("foobar", Color::Yellow);
            let styled_line = Line::styled("foobar", (Color::Yellow, Modifier::ITALIC));

            assert_ne!(raw_line, styled_line);

            let raw_line = raw_line.patch_style(Modifier::ITALIC);
            assert_eq!(raw_line, styled_line);
        }

        #[test]
        fn reset_style() {
            let line =
                Line::styled("foobar", Style::default().yellow().on_red().italic()).reset_style();

            assert_eq!(Style::reset(), line.style);
        }

        #[test]
        fn stylize() {
            assert_eq!(Line::default().green().style, Color::Green.into());
            assert_eq!(
                Line::default().on_green().style,
                Style::new().bg(Color::Green)
            );
            assert_eq!(Line::default().italic().style, Modifier::ITALIC.into());
        }

        #[test]
        fn render_span_style_overrides_line_style() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 4, 1));
            Line::from(Span::from("hi").blue())
                .red()
                .on_green()
                .render(buf.area, &mut buf);
            let expected = Buffer::with_lines([Line::from(vec![
                "hi".blue().on_green(),
                "  ".red().on_green(),
            ])]);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_overrides_prerendered_style() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 4, 1));
            buf.set_style(buf.area, Style::new().red().on_green().italic());
            Line::from("hi").blue().render(buf.area, &mut buf);
            let mut expected = Buffer::with_lines(["hi  "]);
            expected.set_style(expected.area, Style::new().blue().on_green().italic());
            assert_eq!(buf, expected);
        }
    }

    mod widget {
        use unicode_segmentation::UnicodeSegmentation;
        use unicode_width::UnicodeWidthStr;

        use super::*;
        use crate::buffer::Cell;

        const BLUE: Style = Style::new().blue();
        const GREEN: Style = Style::new().green();
        const ITALIC: Style = Style::new().italic();

        #[fixture]
        fn hello_world() -> Line<'static> {
            Line::from(vec![
                Span::styled("Hello ", BLUE),
                Span::styled("world!", GREEN),
            ])
            .style(ITALIC)
        }

        #[test]
        fn spans_in_window_borrows_owned_content() {
            let line = Line::from(vec![
                Span::from(String::from("Hello ")).red(),
                Span::from(String::from("world!")).bold(),
            ]);
            let visible: Vec<_> = spans_in_window(&line.spans, 0, Some(line.width())).collect();
            assert_eq!(visible.len(), line.spans.len());
            for ((span, _, _), stored_span) in visible.iter().zip(&line.spans) {
                let Cow::Borrowed(content) = span.content else {
                    panic!("expected borrowed content, got {:?}", span.content);
                };
                assert!(core::ptr::eq(content, stored_span.content.as_ref()));
                assert_eq!(span.style, stored_span.style);
            }
        }

        #[test]
        fn render() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 15, 1));
            hello_world().render(Rect::new(0, 0, 15, 1), &mut buf);
            let mut expected = Buffer::with_lines(["Hello world!   "]);
            expected.set_style(Rect::new(0, 0, 15, 1), ITALIC);
            expected.set_style(Rect::new(0, 0, 6, 1), BLUE);
            expected.set_style(Rect::new(6, 0, 6, 1), GREEN);
            assert_eq!(buf, expected);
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
            Line::raw("Hello, world!").render(render_area, &mut buf);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_only_styles_line_area() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 20, 1));
            hello_world().render(Rect::new(0, 0, 15, 1), &mut buf);
            let mut expected = Buffer::with_lines(["Hello world!        "]);
            expected.set_style(Rect::new(0, 0, 15, 1), ITALIC);
            expected.set_style(Rect::new(0, 0, 6, 1), BLUE);
            expected.set_style(Rect::new(6, 0, 6, 1), GREEN);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_only_styles_first_line() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 20, 2));
            hello_world().render(buf.area, &mut buf);
            let mut expected = Buffer::with_lines(["Hello world!        ", "                    "]);
            expected.set_style(Rect::new(0, 0, 20, 1), ITALIC);
            expected.set_style(Rect::new(0, 0, 6, 1), BLUE);
            expected.set_style(Rect::new(6, 0, 6, 1), GREEN);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_truncates() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 10, 1));
            Line::from("Hello world!").render(Rect::new(0, 0, 5, 1), &mut buf);
            assert_eq!(buf, Buffer::with_lines(["Hello     "]));
        }

        #[test]
        fn render_centered() {
            let line = hello_world().alignment(Alignment::Center);
            let mut buf = Buffer::empty(Rect::new(0, 0, 15, 1));
            line.render(Rect::new(0, 0, 15, 1), &mut buf);
            let mut expected = Buffer::with_lines([" Hello world!  "]);
            expected.set_style(Rect::new(0, 0, 15, 1), ITALIC);
            expected.set_style(Rect::new(1, 0, 6, 1), BLUE);
            expected.set_style(Rect::new(7, 0, 6, 1), GREEN);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_right_aligned() {
            let line = hello_world().alignment(Alignment::Right);
            let mut buf = Buffer::empty(Rect::new(0, 0, 15, 1));
            line.render(Rect::new(0, 0, 15, 1), &mut buf);
            let mut expected = Buffer::with_lines(["   Hello world!"]);
            expected.set_style(Rect::new(0, 0, 15, 1), ITALIC);
            expected.set_style(Rect::new(3, 0, 6, 1), BLUE);
            expected.set_style(Rect::new(9, 0, 6, 1), GREEN);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_truncates_left() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 5, 1));
            Line::from("Hello world")
                .left_aligned()
                .render(buf.area, &mut buf);
            assert_eq!(buf, Buffer::with_lines(["Hello"]));
        }

        #[test]
        fn render_truncates_right() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 5, 1));
            Line::from("Hello world")
                .right_aligned()
                .render(buf.area, &mut buf);
            assert_eq!(buf, Buffer::with_lines(["world"]));
        }

        #[test]
        fn render_truncates_center() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 5, 1));
            Line::from("Hello world")
                .centered()
                .render(buf.area, &mut buf);
            assert_eq!(buf, Buffer::with_lines(["lo wo"]));
        }

        /// Part of a regression test for <https://github.com/ratatui/ratatui/issues/1032> which
        /// found panics with truncating lines that contained multi-byte characters.
        #[test]
        fn regression_1032() {
            let line = Line::from(
                "🦀 RFC8628 OAuth 2.0 Device Authorization GrantでCLIからGithubのaccess tokenを取得する",
            );
            let mut buf = Buffer::empty(Rect::new(0, 0, 83, 1));
            line.render(buf.area, &mut buf);
            assert_eq!(
                buf,
                Buffer::with_lines([
                    "🦀 RFC8628 OAuth 2.0 Device Authorization GrantでCLIからGithubのaccess tokenを取得 "
                ])
            );
        }

        /// Documentary test to highlight the crab emoji width / length discrepancy
        ///
        /// Part of a regression test for <https://github.com/ratatui/ratatui/issues/1032> which
        /// found panics with truncating lines that contained multi-byte characters.
        #[test]
        fn crab_emoji_width() {
            let crab = "🦀";
            assert_eq!(crab.len(), 4); // bytes
            assert_eq!(crab.chars().count(), 1);
            assert_eq!(crab.graphemes(true).count(), 1);
            assert_eq!(crab.width(), 2); // display width
        }

        /// Part of a regression test for <https://github.com/ratatui/ratatui/issues/1032> which
        /// found panics with truncating lines that contained multi-byte characters.
        #[rstest]
        #[case::left_4(Alignment::Left, 4, "1234")]
        #[case::left_5(Alignment::Left, 5, "1234 ")]
        #[case::left_6(Alignment::Left, 6, "1234🦀")]
        #[case::left_7(Alignment::Left, 7, "1234🦀7")]
        #[case::right_4(Alignment::Right, 4, "7890")]
        #[case::right_5(Alignment::Right, 5, " 7890")]
        #[case::right_6(Alignment::Right, 6, "🦀7890")]
        #[case::right_7(Alignment::Right, 7, "4🦀7890")]
        fn render_truncates_emoji(
            #[case] alignment: Alignment,
            #[case] buf_width: u16,
            #[case] expected: &str,
        ) {
            let line = Line::from("1234🦀7890").alignment(alignment);
            let mut buf = Buffer::empty(Rect::new(0, 0, buf_width, 1));
            line.render(buf.area, &mut buf);
            assert_eq!(buf, Buffer::with_lines([expected]));
        }

        /// Part of a regression test for <https://github.com/ratatui/ratatui/issues/1032> which
        /// found panics with truncating lines that contained multi-byte characters.
        ///
        /// centering is tricky because there's an ambiguity about whether to take one more char
        /// from the left or the right when the line width is odd. This interacts with the width of
        /// the crab emoji, which is 2 characters wide by hitting the left or right side of the
        /// emoji.
        #[rstest]
        #[case::center_6_0(6, 0, "")]
        #[case::center_6_1(6, 1, " ")] // lef side of "🦀"
        #[case::center_6_2(6, 2, "🦀")]
        #[case::center_6_3(6, 3, "b🦀")]
        #[case::center_6_4(6, 4, "b🦀c")]
        #[case::center_7_0(7, 0, "")]
        #[case::center_7_1(7, 1, " ")] // right side of "🦀"
        #[case::center_7_2(7, 2, "🦀")]
        #[case::center_7_3(7, 3, "🦀c")]
        #[case::center_7_4(7, 4, "b🦀c")]
        #[case::center_8_0(8, 0, "")]
        #[case::center_8_1(8, 1, " ")] // right side of "🦀"
        #[case::center_8_2(8, 2, " c")] // right side of "🦀c"
        #[case::center_8_3(8, 3, "🦀c")]
        #[case::center_8_4(8, 4, "🦀cd")]
        #[case::center_8_5(8, 5, "b🦀cd")]
        #[case::center_9_0(9, 0, "")]
        #[case::center_9_1(9, 1, "c")]
        #[case::center_9_2(9, 2, " c")] // right side of "🦀c"
        #[case::center_9_3(9, 3, " cd")]
        #[case::center_9_4(9, 4, "🦀cd")]
        #[case::center_9_5(9, 5, "🦀cde")]
        #[case::center_9_6(9, 6, "b🦀cde")]
        fn render_truncates_emoji_center(
            #[case] line_width: u16,
            #[case] buf_width: u16,
            #[case] expected: &str,
        ) {
            // because the crab emoji is 2 characters wide, it will can cause the centering tests
            // intersect with either the left or right part of the emoji, which causes the emoji to
            // be not rendered. Checking for four different widths of the line is enough to cover
            // all the possible cases.
            let value = match line_width {
                6 => "ab🦀cd",
                7 => "ab🦀cde",
                8 => "ab🦀cdef",
                9 => "ab🦀cdefg",
                _ => unreachable!(),
            };
            let line = Line::from(value).centered();
            let mut buf = Buffer::empty(Rect::new(0, 0, buf_width, 1));
            line.render(buf.area, &mut buf);
            assert_eq!(buf, Buffer::with_lines([expected]));
        }

        /// Ensures the rendering also works away from the 0x0 position.
        ///
        /// Particularly of note is that an emoji that is truncated will not overwrite the
        /// characters that are already in the buffer. This is inentional (consider how a line
        /// that is rendered on a border should not overwrite the border with a partial emoji).
        #[rstest]
        #[case::left(Alignment::Left, "XXa🦀bcXXX")]
        #[case::center(Alignment::Center, "XX🦀bc🦀XX")]
        #[case::right(Alignment::Right, "XXXbc🦀dXX")]
        fn render_truncates_away_from_0x0(#[case] alignment: Alignment, #[case] expected: &str) {
            let line = Line::from(vec![Span::raw("a🦀b"), Span::raw("c🦀d")]).alignment(alignment);
            // Fill buffer with stuff to ensure the output is indeed padded
            let mut buf = Buffer::filled(Rect::new(0, 0, 10, 1), Cell::new("X"));
            let area = Rect::new(2, 0, 6, 1);
            line.render(area, &mut buf);
            assert_eq!(buf, Buffer::with_lines([expected]));
        }

        /// When two spans are rendered after each other the first needs to be padded in accordance
        /// to the skipped unicode width. In this case the first crab does not fit at width 6 which
        /// takes a front white space.
        #[rstest]
        #[case::right_4(4, "c🦀d")]
        #[case::right_5(5, "bc🦀d")]
        #[case::right_6(6, "Xbc🦀d")]
        #[case::right_7(7, "🦀bc🦀d")]
        #[case::right_8(8, "a🦀bc🦀d")]
        fn render_right_aligned_multi_span(#[case] buf_width: u16, #[case] expected: &str) {
            let line = Line::from(vec![Span::raw("a🦀b"), Span::raw("c🦀d")]).right_aligned();
            let area = Rect::new(0, 0, buf_width, 1);
            // Fill buffer with stuff to ensure the output is indeed padded
            let mut buf = Buffer::filled(area, Cell::new("X"));
            line.render(buf.area, &mut buf);
            assert_eq!(buf, Buffer::with_lines([expected]));
        }

        /// Part of a regression test for <https://github.com/ratatui/ratatui/issues/1032> which
        /// found panics with truncating lines that contained multi-byte characters.
        ///
        /// Flag emoji are actually two independent characters, so they can be truncated in the
        /// middle of the emoji. This test documents just the emoji part of the test.
        #[test]
        fn flag_emoji() {
            let str = "🇺🇸1234";
            assert_eq!(str.len(), 12); // flag is 4 bytes
            assert_eq!(str.chars().count(), 6); // flag is 2 chars
            assert_eq!(str.graphemes(true).count(), 5); // flag is 1 grapheme
            assert_eq!(str.width(), 6); // flag is 2 display width
        }

        /// Part of a regression test for <https://github.com/ratatui/ratatui/issues/1032> which
        /// found panics with truncating lines that contained multi-byte characters.
        #[rstest]
        #[case::flag_1(1, " ")]
        #[case::flag_2(2, "🇺🇸")]
        #[case::flag_3(3, "🇺🇸1")]
        #[case::flag_4(4, "🇺🇸12")]
        #[case::flag_5(5, "🇺🇸123")]
        #[case::flag_6(6, "🇺🇸1234")]
        #[case::flag_7(7, "🇺🇸1234 ")]
        fn render_truncates_flag(#[case] buf_width: u16, #[case] expected: &str) {
            let line = Line::from("🇺🇸1234");
            let mut buf = Buffer::empty(Rect::new(0, 0, buf_width, 1));
            line.render(buf.area, &mut buf);
            assert_eq!(buf, Buffer::with_lines([expected]));
        }

        // Buffer width is `u16`. A line can be longer.
        #[rstest]
        #[case::left(Alignment::Left, "This is some content with a some")]
        #[case::right(Alignment::Right, "horribly long Line over u16::MAX")]
        fn render_truncates_very_long_line_of_many_spans(
            #[case] alignment: Alignment,
            #[case] expected: &str,
        ) {
            let part = "This is some content with a somewhat long width to be repeated over and over again to create horribly long Line over u16::MAX";
            let min_width = usize::from(u16::MAX).saturating_add(1);

            // width == len as only ASCII is used here
            let factor = min_width.div_ceil(part.len());

            let line = Line::from(vec![Span::raw(part); factor]).alignment(alignment);

            dbg!(line.width());
            assert!(line.width() >= min_width);

            let mut buf = Buffer::empty(Rect::new(0, 0, 32, 1));
            line.render(buf.area, &mut buf);
            assert_eq!(buf, Buffer::with_lines([expected]));
        }

        // Buffer width is `u16`. A single span inside a line can be longer.
        #[rstest]
        #[case::left(Alignment::Left, "This is some content with a some")]
        #[case::right(Alignment::Right, "horribly long Line over u16::MAX")]
        fn render_truncates_very_long_single_span_line(
            #[case] alignment: Alignment,
            #[case] expected: &str,
        ) {
            let part = "This is some content with a somewhat long width to be repeated over and over again to create horribly long Line over u16::MAX";
            let min_width = usize::from(u16::MAX).saturating_add(1);

            // width == len as only ASCII is used here
            let factor = min_width.div_ceil(part.len());

            let line = Line::from(vec![Span::raw(part.repeat(factor))]).alignment(alignment);

            dbg!(line.width());
            assert!(line.width() >= min_width);

            let mut buf = Buffer::empty(Rect::new(0, 0, 32, 1));
            line.render(buf.area, &mut buf);
            assert_eq!(buf, Buffer::with_lines([expected]));
        }

        #[test]
        fn render_with_newlines() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 11, 1));
            Line::from("Hello\nworld!").render(Rect::new(0, 0, 11, 1), &mut buf);
            assert_eq!(buf, Buffer::with_lines(["Helloworld!"]));
        }

        #[rstest]
        #[case::clip_left(Overflow::Clip, Alignment::Left, "Hello ")]
        #[case::clip_center(Overflow::Clip, Alignment::Center, "llo wo")]
        #[case::clip_right(Overflow::Clip, Alignment::Right, " world")]
        #[case::ellipsis_left(Overflow::Ellipsis, Alignment::Left, "Hello…")]
        #[case::ellipsis_center(Overflow::Ellipsis, Alignment::Center, "…lo w…")]
        #[case::ellipsis_right(Overflow::Ellipsis, Alignment::Right, "…world")]
        #[case::custom_left(Overflow::Custom("..".into()), Alignment::Left, "Hell..")]
        #[case::custom_center(Overflow::Custom("..".into()), Alignment::Center, "..o ..")]
        #[case::custom_right(Overflow::Custom("..".into()), Alignment::Right, "..orld")]
        fn render_overflow(
            #[case] overflow: Overflow,
            #[case] alignment: Alignment,
            #[case] expected: &str,
        ) {
            let line = Line::from("Hello world")
                .alignment(alignment)
                .overflow(overflow);
            let mut buf = Buffer::empty(Rect::new(0, 0, 6, 1));
            line.render(buf.area, &mut buf);
            assert_eq!(buf, Buffer::with_lines([expected]));
        }

        #[rstest]
        fn render_overflow_when_line_fits(
            #[values(Alignment::Left, Alignment::Center, Alignment::Right)] alignment: Alignment,
        ) {
            let line = Line::from("Hello")
                .alignment(alignment)
                .overflow(Overflow::Ellipsis);
            let mut buf = Buffer::empty(Rect::new(0, 0, 5, 1));
            line.render(buf.area, &mut buf);
            assert_eq!(buf, Buffer::with_lines(["Hello"]));
        }

        #[rstest]
        #[case::left_1(Alignment::Left, 1, "…")]
        #[case::center_1(Alignment::Center, 1, "…")]
        #[case::right_1(Alignment::Right, 1, "…")]
        #[case::left_2(Alignment::Left, 2, "H…")]
        #[case::center_2(Alignment::Center, 2, "……")]
        #[case::right_2(Alignment::Right, 2, "…d")]
        fn render_overflow_in_narrow_area(
            #[case] alignment: Alignment,
            #[case] buf_width: u16,
            #[case] expected: &str,
        ) {
            let line = Line::from("Hello world")
                .alignment(alignment)
                .overflow(Overflow::Ellipsis);
            let mut buf = Buffer::empty(Rect::new(0, 0, buf_width, 1));
            line.render(buf.area, &mut buf);
            assert_eq!(buf, Buffer::with_lines([expected]));
        }

        #[rstest]
        fn render_overflow_cuts_marker_wider_than_area(
            #[values(Alignment::Left, Alignment::Center, Alignment::Right)] alignment: Alignment,
        ) {
            let line = Line::from("Hello world")
                .alignment(alignment)
                .overflow(Overflow::Custom(">>>".into()));
            let mut buf = Buffer::empty(Rect::new(0, 0, 2, 1));
            line.render(buf.area, &mut buf);
            assert_eq!(buf, Buffer::with_lines([">>"]));
        }

        #[test]
        fn render_overflow_takes_style_of_replaced_text() {
            let line = hello_world().overflow(Overflow::Ellipsis);
            let mut buf = Buffer::empty(Rect::new(0, 0, 8, 3));
            line.clone().render(Rect::new(0, 0, 8, 1), &mut buf);
            line.clone()
                .right_aligned()
                .render(Rect::new(0, 1, 8, 1), &mut buf);
            line.render(Rect::new(0, 2, 7, 1), &mut buf);
            let mut expected = Buffer::with_lines(["Hello w…", "… world!", "Hello … "]);
            expected.set_style(Rect::new(0, 0, 8, 2), ITALIC);
            expected.set_style(Rect::new(0, 2, 7, 1), ITALIC);
            expected.set_style(Rect::new(0, 0, 6, 1), BLUE);
            expected.set_style(Rect::new(6, 0, 2, 1), GREEN);
            expected.set_style(Rect::new(0, 1, 2, 1), BLUE);
            expected.set_style(Rect::new(2, 1, 6, 1), GREEN);
            expected.set_style(Rect::new(0, 2, 6, 1), BLUE);
            expected.set_style(Rect::new(6, 2, 1, 1), GREEN);
            assert_eq!(buf, expected);
        }

        #[test]
        fn render_overflow_patches_custom_marker_style() {
            let marker = Span::styled("…", Style::new().red().bold());
            let line = hello_world().overflow(Overflow::Custom(marker));
            let mut buf = Buffer::empty(Rect::new(0, 0, 8, 1));
            line.render(buf.area, &mut buf);
            let mut expected = Buffer::with_lines(["Hello w…"]);
            expected.set_style(expected.area, ITALIC);
            expected.set_style(Rect::new(0, 0, 6, 1), BLUE);
            expected.set_style(Rect::new(6, 0, 2, 1), GREEN);
            expected.set_style(Rect::new(7, 0, 1, 1), Style::new().red().bold());
            assert_eq!(buf, expected);
        }

        /// A wide grapheme that does not fit next to the marker is left out. The marker stays next
        /// to the text, and the empty column ends up between the marker and the edge of the area.
        #[rstest]
        #[case::left_5(Alignment::Left, 5, "1234…")]
        #[case::left_6(Alignment::Left, 6, "1234… ")]
        #[case::left_7(Alignment::Left, 7, "1234🦀…")]
        #[case::right_5(Alignment::Right, 5, "…7890")]
        #[case::right_6(Alignment::Right, 6, " …7890")]
        #[case::right_7(Alignment::Right, 7, "…🦀7890")]
        fn render_overflow_next_to_emoji(
            #[case] alignment: Alignment,
            #[case] buf_width: u16,
            #[case] expected: &str,
        ) {
            let line = Line::from("1234🦀7890")
                .alignment(alignment)
                .overflow(Overflow::Ellipsis);
            let mut buf = Buffer::empty(Rect::new(0, 0, buf_width, 1));
            line.render(buf.area, &mut buf);
            assert_eq!(buf, Buffer::with_lines([expected]));
        }

        #[rstest]
        #[case::center_4(4, " …c…")]
        #[case::center_5(5, "…🦀c…")]
        #[case::center_6(6, "…🦀cd…")]
        fn render_overflow_centered_next_to_emoji(#[case] buf_width: u16, #[case] expected: &str) {
            let line = Line::from("ab🦀cdef")
                .centered()
                .overflow(Overflow::Ellipsis);
            let mut buf = Buffer::empty(Rect::new(0, 0, buf_width, 1));
            line.render(buf.area, &mut buf);
            assert_eq!(buf, Buffer::with_lines([expected]));
        }

        /// The columns left empty by a wide grapheme that does not fit keep their previous content.
        #[rstest]
        #[case::left(Alignment::Left, "Xa…XX")]
        #[case::center(Alignment::Center, "X…b…X")]
        #[case::right(Alignment::Right, "XX…dX")]
        fn render_overflow_away_from_0x0(#[case] alignment: Alignment, #[case] expected: &str) {
            let line = Line::from(vec![Span::raw("a🦀b"), Span::raw("c🦀d")])
                .alignment(alignment)
                .overflow(Overflow::Ellipsis);
            let mut buf = Buffer::filled(Rect::new(0, 0, 5, 1), Cell::new("X"));
            line.render(Rect::new(1, 0, 3, 1), &mut buf);
            assert_eq!(buf, Buffer::with_lines([expected]));
        }

        /// Lines without a marker are cut by the edge of the area, the same way `Span` renders
        /// them, so control characters take no space.
        #[test]
        fn render_truncates_line_with_control_characters() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 8, 1));
            Line::from("Hi:\tworld!").render(buf.area, &mut buf);
            assert_eq!(buf, Buffer::with_lines(["Hi:world"]));
        }

        #[test]
        fn render_overflow_with_control_characters() {
            let mut buf = Buffer::empty(Rect::new(0, 0, 5, 1));
            Line::from("a\tbcdefg")
                .overflow(Overflow::Ellipsis)
                .render(buf.area, &mut buf);
            assert_eq!(buf, Buffer::with_lines(["abcd…"]));
        }

        /// Lam-alef is one column as a string but two as graphemes. Cutting it must not panic.
        #[rstest]
        fn render_truncates_lam_alef(
            #[values(Overflow::Clip, Overflow::Ellipsis)] overflow: Overflow,
        ) {
            let mut buf = Buffer::empty(Rect::new(0, 0, 2, 1));
            Line::from("لالالا")
                .overflow(overflow)
                .render(buf.area, &mut buf);
        }

        #[test]
        fn render_overflow_wide_marker_takes_style_next_to_text() {
            let line = Line::from(vec!["Hello".blue(), " world".green()])
                .overflow(Overflow::Custom("..".into()));
            let mut buf = Buffer::empty(Rect::new(0, 0, 6, 1));
            line.render(buf.area, &mut buf);
            let mut expected = Buffer::with_lines(["Hell.."]);
            expected.set_style(expected.area, Style::new().blue());
            assert_eq!(buf, expected);
        }

        #[rstest]
        #[case::left(Alignment::Left, 33, "This is some content with a some…")]
        #[case::right(Alignment::Right, 32, "…orribly long Line over u16::MAX")]
        fn render_overflow_very_long_line(
            #[case] alignment: Alignment,
            #[case] buf_width: u16,
            #[case] expected: &str,
        ) {
            let part = "This is some content with a somewhat long width to be repeated over and over again to create horribly long Line over u16::MAX";
            let factor = usize::from(u16::MAX).div_ceil(part.len()).saturating_add(1);
            let line = Line::from(vec![Span::raw(part); factor])
                .alignment(alignment)
                .overflow(Overflow::Ellipsis);
            assert!(line.width() > usize::from(u16::MAX));

            let mut buf = Buffer::empty(Rect::new(0, 0, buf_width, 1));
            line.render(buf.area, &mut buf);
            assert_eq!(buf, Buffer::with_lines([expected]));
        }
    }

    mod iterators {
        use super::*;

        /// a fixture used in the tests below to avoid repeating the same setup
        #[fixture]
        fn hello_world() -> Line<'static> {
            Line::from(vec![
                Span::styled("Hello ", Color::Blue),
                Span::styled("world!", Color::Green),
            ])
        }

        #[rstest]
        fn iter(hello_world: Line<'_>) {
            let mut iter = hello_world.iter();
            assert_eq!(iter.next(), Some(&Span::styled("Hello ", Color::Blue)));
            assert_eq!(iter.next(), Some(&Span::styled("world!", Color::Green)));
            assert_eq!(iter.next(), None);
        }

        #[rstest]
        fn iter_mut(mut hello_world: Line<'_>) {
            let mut iter = hello_world.iter_mut();
            assert_eq!(iter.next(), Some(&mut Span::styled("Hello ", Color::Blue)));
            assert_eq!(iter.next(), Some(&mut Span::styled("world!", Color::Green)));
            assert_eq!(iter.next(), None);
        }

        #[rstest]
        fn into_iter(hello_world: Line<'_>) {
            let mut iter = hello_world.into_iter();
            assert_eq!(iter.next(), Some(Span::styled("Hello ", Color::Blue)));
            assert_eq!(iter.next(), Some(Span::styled("world!", Color::Green)));
            assert_eq!(iter.next(), None);
        }

        #[rstest]
        fn into_iter_ref(hello_world: Line<'_>) {
            let mut iter = (&hello_world).into_iter();
            assert_eq!(iter.next(), Some(&Span::styled("Hello ", Color::Blue)));
            assert_eq!(iter.next(), Some(&Span::styled("world!", Color::Green)));
            assert_eq!(iter.next(), None);
        }

        #[test]
        fn into_iter_mut_ref() {
            let mut hello_world = Line::from(vec![
                Span::styled("Hello ", Color::Blue),
                Span::styled("world!", Color::Green),
            ]);
            let mut iter = (&mut hello_world).into_iter();
            assert_eq!(iter.next(), Some(&mut Span::styled("Hello ", Color::Blue)));
            assert_eq!(iter.next(), Some(&mut Span::styled("world!", Color::Green)));
            assert_eq!(iter.next(), None);
        }

        #[rstest]
        fn for_loop_ref(hello_world: Line<'_>) {
            let mut result = String::new();
            for span in &hello_world {
                result.push_str(span.content.as_ref());
            }
            assert_eq!(result, "Hello world!");
        }

        #[rstest]
        fn for_loop_mut_ref() {
            let mut hello_world = Line::from(vec![
                Span::styled("Hello ", Color::Blue),
                Span::styled("world!", Color::Green),
            ]);
            let mut result = String::new();
            for span in &mut hello_world {
                result.push_str(span.content.as_ref());
            }
            assert_eq!(result, "Hello world!");
        }

        #[rstest]
        fn for_loop_into(hello_world: Line<'_>) {
            let mut result = String::new();
            for span in hello_world {
                result.push_str(span.content.as_ref());
            }
            assert_eq!(result, "Hello world!");
        }
    }

    #[rstest]
    #[case::empty(Line::default(), "Line::default()")]
    #[case::raw(Line::raw("Hello, world!"), r#"Line::from("Hello, world!")"#)]
    #[case::styled(
        Line::styled("Hello, world!", Color::Yellow),
        r#"Line::from("Hello, world!").yellow()"#
    )]
    #[case::styled_complex(
        Line::from(String::from("Hello, world!")).green().on_blue().bold().italic().not_dim(),
        r#"Line::from("Hello, world!").green().on_blue().bold().italic().not_dim()"#
    )]
    #[case::styled_span(
        Line::from(Span::styled("Hello, world!", Color::Yellow)),
        r#"Line::from(Span::from("Hello, world!").yellow())"#
    )]
    #[case::styled_line_and_span(
        Line::from(vec![
            Span::styled("Hello", Color::Yellow),
            Span::styled(" world!", Color::Green),
        ]).italic(),
        r#"Line::from_iter([Span::from("Hello").yellow(), Span::from(" world!").green()]).italic()"#
    )]
    #[case::spans_vec(
        Line::from(vec![
            Span::styled("Hello", Color::Blue),
            Span::styled(" world!", Color::Green),
        ]),
        r#"Line::from_iter([Span::from("Hello").blue(), Span::from(" world!").green()])"#,
    )]
    #[case::left_aligned(
        Line::from("Hello, world!").left_aligned(),
        r#"Line::from("Hello, world!").left_aligned()"#
    )]
    #[case::centered(
        Line::from("Hello, world!").centered(),
        r#"Line::from("Hello, world!").centered()"#
    )]
    #[case::right_aligned(
        Line::from("Hello, world!").right_aligned(),
        r#"Line::from("Hello, world!").right_aligned()"#
    )]
    #[case::overflow(
        Line::from("Hello, world!").overflow(Overflow::Ellipsis),
        r#"Line::from("Hello, world!").overflow(Overflow::Ellipsis)"#
    )]
    #[case::centered_custom_overflow(
        Line::from("Hello, world!").centered().overflow(Overflow::Custom(">".red())),
        r#"Line::from("Hello, world!").centered().overflow(Overflow::Custom(Span::from(">").red()))"#
    )]
    fn debug(#[case] line: Line, #[case] expected: &str) {
        assert_eq!(format!("{line:?}"), expected);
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
    #[case::multiple("abc\ndef")]
    fn from_string_matches_from_str(#[case] content: &str) {
        assert_eq!(Line::from(String::from(content)), Line::from(content));
    }

    #[test]
    fn from_string_reuses_allocation() {
        let content = String::from("abc");
        let ptr = content.as_ptr();
        let line = Line::from(content);
        assert_eq!(line.spans[0].content.as_ptr(), ptr);

        let content = String::from("abc\r\n");
        let ptr = content.as_ptr();
        let line = Line::from(content);
        assert_eq!(line.spans[0].content, "abc");
        assert_eq!(line.spans[0].content.as_ptr(), ptr);
    }
}
