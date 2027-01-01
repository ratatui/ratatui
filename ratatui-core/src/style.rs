//! `style` contains the primitives used to control how your user interface will look.
//!
//! There are two ways to set styles:
//! - Creating and using the [`Style`] struct. (e.g. `Style::new().fg(Color::Red)`).
//! - Using style shorthands. (e.g. `"hello".red()`).
//!
//! # Using the `Style` struct
//!
//! This is the original approach to styling and likely the most common. This is useful when
//! creating style variables to reuse, however the shorthands are often more convenient and
//! readable for most use cases.
//!
//! ## Example
//!
//! ```
//! use ratatui_core::style::{Color, Modifier, Style};
//! use ratatui_core::text::Span;
//!
//! let heading_style = Style::new()
//!     .fg(Color::Black)
//!     .bg(Color::Green)
//!     .add_modifier(Modifier::ITALIC | Modifier::BOLD);
//! let span = Span::styled("hello", heading_style);
//! ```
//!
//! # Using style shorthands
//!
//! Originally Ratatui only had the ability to set styles using the `Style` struct. This is still
//! supported, but there are now shorthands for all the styles that can be set. These save you from
//! having to create a `Style` struct every time you want to set a style.
//!
//! The shorthands are implemented in the [`Stylize`] trait which is automatically implemented for
//! many types via the [`Styled`] trait. This means that you can use the shorthands on any type
//! that implements [`Styled`]. E.g.:
//! - Strings and string slices when styled return a [`Span`]
//! - [`Span`]s can be styled again, which will merge the styles.
//! - Many widget types can be styled directly rather than calling their `style()` method.
//!
//! See the [`Stylize`] and [`Styled`] traits for more information.
//!
//! ## Example
//!
//! ```
//! use ratatui_core::style::{Color, Modifier, Style, Stylize};
//! use ratatui_core::text::{Span, Text};
//!
//! assert_eq!(
//!     "hello".red().on_blue().bold(),
//!     Span::styled(
//!         "hello",
//!         Style::default()
//!             .fg(Color::Red)
//!             .bg(Color::Blue)
//!             .add_modifier(Modifier::BOLD)
//!     )
//! );
//!
//! assert_eq!(
//!     Text::from("hello").red().on_blue().bold(),
//!     Text::from("hello").style(
//!         Style::default()
//!             .fg(Color::Red)
//!             .bg(Color::Blue)
//!             .add_modifier(Modifier::BOLD)
//!     )
//! );
//! ```
//!
//! # How styles combine
//!
//! A [`Style`] describes a change, not a final appearance. When a style is applied to a cell in
//! the [`Buffer`], only the parts the style sets are changed:
//!
//! - [`fg`], [`bg`] and [`underline_color`] replace the cell's color when they are [`Some`], and
//!   leave it alone when they are [`None`].
//! - Modifiers in [`add_modifier`] are turned on, modifiers in [`sub_modifier`] are turned off, and
//!   every other modifier keeps whatever value the cell already had.
//!
//! Widgets rely on this to layer styles. A widget usually sets its own style on its whole area
//! first, then renders its contents with their styles on top. For example a [`Line`] applies its
//! style to its area and then each [`Span`] patches its style over the line's, a [`Block`] applies
//! its style, then its border and title styles, and a [`List`] applies its style, then each item's
//! style, then the highlight style on the selected row. Whatever is rendered later wins for the
//! parts it sets, and inherits the rest.
//!
//! Because modifiers can be removed as well as added, a later style can turn a modifier off in
//! part of an area that has already been rendered. Here the whole line is bold, and one span opts
//! out with [`not_bold`](Stylize::not_bold) (shorthand for [`Style::remove_modifier`] with
//! [`Modifier::BOLD`]) while keeping the line's color:
//!
//! ```
//! use ratatui_core::buffer::Buffer;
//! use ratatui_core::layout::Rect;
//! use ratatui_core::style::{Color, Modifier, Stylize};
//! use ratatui_core::text::Line;
//! use ratatui_core::widgets::Widget;
//!
//! let line = Line::from(vec!["hello ".into(), "world".not_bold()])
//!     .red()
//!     .bold();
//! let mut buffer = Buffer::empty(Rect::new(0, 0, 11, 1));
//! line.render(buffer.area, &mut buffer);
//!
//! let hello = &buffer[(0, 0)];
//! let world = &buffer[(6, 0)];
//! assert!(hello.modifier.contains(Modifier::BOLD));
//! assert!(!world.modifier.contains(Modifier::BOLD));
//! assert_eq!(world.fg, Color::Red);
//! ```
//!
//! If a style only had a single set of modifiers there would be no way to say "turn bold off
//! here", because a missing bit would also have to mean "leave bold as it is". This is the same
//! model terminals use: ANSI escape sequences turn each attribute on or off independently, and
//! anything not mentioned stays as it was.
//!
//! To clear everything that came before instead of layering on top of it, use [`Style::reset`].
//! Each [`Cell`] in the buffer stores the result of all the styles applied to it as a single
//! resolved [`modifier`](crate::buffer::Cell::modifier) set.
//!
//! [`Span`]: crate::text::Span
//! [`Buffer`]: crate::buffer::Buffer
//! [`Line`]: crate::text::Line
//! [`Block`]: https://docs.rs/ratatui/latest/ratatui/widgets/struct.Block.html
//! [`List`]: https://docs.rs/ratatui/latest/ratatui/widgets/struct.List.html
//! [`fg`]: field@Style::fg
//! [`bg`]: field@Style::bg
//! [`add_modifier`]: field@Style::add_modifier
//! [`sub_modifier`]: field@Style::sub_modifier
//! [`Cell`]: crate::buffer::Cell

#![cfg_attr(
    feature = "underline-color",
    doc = "[`underline_color`]: field@Style::underline_color"
)]
#![cfg_attr(
    not(feature = "underline-color"),
    doc = "[`underline_color`]: https://docs.rs/ratatui-core/latest/ratatui_core/style/struct.Style.html#structfield.underline_color"
)]

use core::fmt;

use bitflags::bitflags;
pub use color::{Color, ParseColorError};
use stylize::ColorDebugKind;
pub use stylize::{Styled, Stylize};

#[cfg(feature = "anstyle")]
mod anstyle;
mod color;
pub mod palette;
#[cfg(feature = "palette")]
mod palette_conversion;
#[macro_use]
mod stylize;

bitflags! {
    /// Modifier changes the way a piece of text is displayed.
    ///
    /// They are bitflags so they can easily be composed.
    ///
    /// `From<Modifier> for Style` is implemented so you can use `Modifier` anywhere that accepts
    /// `Into<Style>`.
    ///
    /// ## Examples
    ///
    /// ```rust
    /// use ratatui_core::style::Modifier;
    ///
    /// let m = Modifier::BOLD | Modifier::ITALIC;
    /// ```
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[derive(Default, Clone, Copy, Eq, PartialEq, Hash)]
    pub struct Modifier: u16 {
        const BOLD              = 0b0000_0000_0000_0001;
        const DIM               = 0b0000_0000_0000_0010;
        const ITALIC            = 0b0000_0000_0000_0100;
        const UNDERLINED        = 0b0000_0000_0000_1000;
        const SLOW_BLINK        = 0b0000_0000_0001_0000;
        const RAPID_BLINK       = 0b0000_0000_0010_0000;
        const REVERSED          = 0b0000_0000_0100_0000;
        const HIDDEN            = 0b0000_0000_1000_0000;
        const CROSSED_OUT       = 0b0000_0001_0000_0000;
        /// Not supported in termion
        const UNDER_CURLED      = 0b0000_0010_0000_0000;
        /// Not supported in termion
        const DOUBLE_UNDERLINED = 0b0000_0100_0000_0000;
        /// Not supported in termion
        const UNDER_DOTTED      = 0b0000_1000_0000_0000;
        /// Not supported in termion
        const UNDER_DASHED      = 0b0001_0000_0000_0000;
    }
}

impl Modifier {
    /// All underline types. Adding an underline replaces any other underline type.
    pub const ALL_UNDERLINES: Self = Self::UNDERLINED
        .union(Self::UNDER_CURLED)
        .union(Self::DOUBLE_UNDERLINED)
        .union(Self::UNDER_DOTTED)
        .union(Self::UNDER_DASHED);
}

/// Implement the `Debug` trait for `Modifier` manually.
///
/// This will avoid printing the empty modifier as 'Borders(0x0)' and instead print it as 'NONE'.
impl fmt::Debug for Modifier {
    /// Format the modifier as `NONE` if the modifier is empty or as a list of flags separated by
    /// `|` otherwise.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.is_empty() {
            return write!(f, "NONE");
        }
        write!(f, "{}", self.0)
    }
}

/// Style lets you control the main characteristics of the displayed elements.
///
/// ```rust
/// use ratatui_core::style::{Color, Modifier, Style};
///
/// Style::default()
///     .fg(Color::Black)
///     .bg(Color::Green)
///     .add_modifier(Modifier::ITALIC | Modifier::BOLD);
/// ```
///
/// Styles can also be created with a [shorthand notation](crate::style#using-style-shorthands).
///
/// ```rust
/// use ratatui_core::style::{Style, Stylize};
///
/// Style::new().black().on_green().italic().bold();
/// ```
///
/// For more information about the style shorthands, see the [`Stylize`] trait.
///
/// We implement conversions from [`Color`] and [`Modifier`] to [`Style`] so you can use them
/// anywhere that accepts `Into<Style>`.
///
/// ```rust
/// use ratatui_core::style::{Color, Modifier, Style};
/// use ratatui_core::text::Line;
///
/// Line::styled("hello", Style::new().fg(Color::Red));
/// // simplifies to
/// Line::styled("hello", Color::Red);
///
/// Line::styled("hello", Style::new().add_modifier(Modifier::BOLD));
/// // simplifies to
/// Line::styled("hello", Modifier::BOLD);
/// ```
///
/// Styles represents an incremental change. If you apply the styles S1, S2, S3 to a cell of the
/// terminal buffer, the style of this cell will be the result of the merge of S1, S2 and S3, not
/// just S3.
///
/// This is why a style has both [`add_modifier`](field@Style::add_modifier) and
/// [`sub_modifier`](field@Style::sub_modifier) rather than a single set of modifiers: a style needs
/// to be able to turn a modifier off in an area that an earlier style turned it on, as well as
/// leave it untouched. See [How styles combine](crate::style#how-styles-combine) for how widgets
/// layer styles and an example.
///
/// ```rust
/// use ratatui_core::buffer::Buffer;
/// use ratatui_core::layout::Rect;
/// use ratatui_core::style::{Color, Modifier, Style};
///
/// let styles = [
///     Style::default()
///         .fg(Color::Blue)
///         .add_modifier(Modifier::BOLD | Modifier::ITALIC),
///     Style::default()
///         .bg(Color::Red)
///         .add_modifier(Modifier::UNDERLINED),
///     #[cfg(feature = "underline-color")]
///     Style::default().underline_color(Color::Green),
///     Style::default()
///         .fg(Color::Yellow)
///         .remove_modifier(Modifier::ITALIC),
/// ];
/// let mut buffer = Buffer::empty(Rect::new(0, 0, 1, 1));
/// for style in &styles {
///     buffer[(0, 0)].set_style(*style);
/// }
/// assert_eq!(
///     Style {
///         fg: Some(Color::Yellow),
///         bg: Some(Color::Red),
///         #[cfg(feature = "underline-color")]
///         underline_color: Some(Color::Green),
///         add_modifier: Modifier::BOLD | Modifier::UNDERLINED,
///         sub_modifier: Modifier::empty(),
///     },
///     buffer[(0, 0)].style(),
/// );
/// ```
///
/// The default implementation returns a `Style` that does not modify anything. If you wish to
/// reset all properties until that point use [`Style::reset`].
///
/// ```
/// use ratatui_core::buffer::Buffer;
/// use ratatui_core::layout::Rect;
/// use ratatui_core::style::{Color, Modifier, Style};
///
/// let styles = [
///     Style::default()
///         .fg(Color::Blue)
///         .add_modifier(Modifier::BOLD | Modifier::ITALIC),
///     Style::reset().fg(Color::Yellow),
/// ];
/// let mut buffer = Buffer::empty(Rect::new(0, 0, 1, 1));
/// for style in &styles {
///     buffer[(0, 0)].set_style(*style);
/// }
/// assert_eq!(
///     Style {
///         fg: Some(Color::Yellow),
///         bg: Some(Color::Reset),
///         #[cfg(feature = "underline-color")]
///         underline_color: Some(Color::Reset),
///         add_modifier: Modifier::empty(),
///         sub_modifier: Modifier::empty(),
///     },
///     buffer[(0, 0)].style(),
/// );
/// ```
#[derive(Default, Clone, Copy, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Style {
    /// The foreground color.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub fg: Option<Color>,
    /// The background color.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub bg: Option<Color>,
    /// The underline color.
    #[cfg(feature = "underline-color")]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub underline_color: Option<Color>,
    /// The modifiers this style turns on.
    ///
    /// Modifiers in neither [`add_modifier`](field@Style::add_modifier) nor
    /// [`sub_modifier`](field@Style::sub_modifier) are left as they were.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            skip_serializing_if = "Modifier::is_empty",
            deserialize_with = "deserialize_modifier"
        )
    )]
    pub add_modifier: Modifier,
    /// The modifiers this style turns off.
    ///
    /// Modifiers in neither [`add_modifier`](field@Style::add_modifier) nor
    /// [`sub_modifier`](field@Style::sub_modifier) are left as they were.
    #[cfg_attr(
        feature = "serde",
        serde(
            default,
            skip_serializing_if = "Modifier::is_empty",
            deserialize_with = "deserialize_modifier"
        )
    )]
    pub sub_modifier: Modifier,
}

#[cfg(feature = "serde")]
/// Deserialize a [`Modifier`] while treating missing or `null` values as empty.
///
/// This helper is used with serde to coerce absent or `null` modifier fields to
/// [`Modifier::empty`], allowing configuration files to omit these fields
/// without triggering deserialization errors.
fn deserialize_modifier<'de, D>(deserializer: D) -> Result<Modifier, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::Deserialize;

    Option::<Modifier>::deserialize(deserializer)
        .map(|modifier| modifier.unwrap_or_else(Modifier::empty))
}

/// A custom debug implementation that prints only the fields that are not the default, and unwraps
/// the `Option`s.
impl fmt::Debug for Style {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("Style::new()")?;
        self.fmt_stylize(f)?;
        Ok(())
    }
}

impl Style {
    /// Returns a `Style` with default properties.
    pub const fn new() -> Self {
        Self {
            fg: None,
            bg: None,
            #[cfg(feature = "underline-color")]
            underline_color: None,
            add_modifier: Modifier::empty(),
            sub_modifier: Modifier::empty(),
        }
    }

    /// Returns a `Style` resetting all properties.
    pub const fn reset() -> Self {
        Self {
            fg: Some(Color::Reset),
            bg: Some(Color::Reset),
            #[cfg(feature = "underline-color")]
            underline_color: Some(Color::Reset),
            add_modifier: Modifier::empty(),
            sub_modifier: Modifier::all(),
        }
    }

    /// Changes the foreground color.
    ///
    /// ## Examples
    ///
    /// ```rust
    /// use ratatui_core::style::{Color, Style};
    ///
    /// let style = Style::default().fg(Color::Blue);
    /// let diff = Style::default().fg(Color::Red);
    /// assert_eq!(style.patch(diff), Style::default().fg(Color::Red));
    /// ```
    #[must_use = "`fg` returns the modified style without modifying the original"]
    pub const fn fg(mut self, color: Color) -> Self {
        self.fg = Some(color);
        self
    }

    /// Changes the background color.
    ///
    /// ## Examples
    ///
    /// ```rust
    /// use ratatui_core::style::{Color, Style};
    ///
    /// let style = Style::default().bg(Color::Blue);
    /// let diff = Style::default().bg(Color::Red);
    /// assert_eq!(style.patch(diff), Style::default().bg(Color::Red));
    /// ```
    #[must_use = "`bg` returns the modified style without modifying the original"]
    pub const fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }

    /// Changes the underline color. The text must be underlined with a modifier for this to work.
    ///
    /// This uses a non-standard ANSI escape sequence. It is supported by most terminal emulators,
    /// but is only implemented in the crossterm backend and enabled by the `underline-color`
    /// feature flag.
    ///
    /// Some versions of macOS Terminal.app [blink instead of displaying the underline color].
    /// If this happens, omit the call to `underline_color` and keep [`Modifier::UNDERLINED`]
    /// for a plain underline.
    ///
    /// [blink instead of displaying the underline color]: https://github.com/ratatui/ratatui/issues/1346
    ///
    /// See
    /// [Wikipedia](https://en.wikipedia.org/wiki/ANSI_escape_code#SGR_(Select_Graphic_Rendition)_parameters)
    /// code `58` and `59` for more information.
    ///
    /// ## Examples
    ///
    /// ```rust
    /// use ratatui_core::style::{Color, Modifier, Style};
    ///
    /// let style = Style::default()
    ///     .underline_color(Color::Blue)
    ///     .add_modifier(Modifier::UNDERLINED);
    /// let diff = Style::default()
    ///     .underline_color(Color::Red)
    ///     .add_modifier(Modifier::UNDERLINED);
    /// assert_eq!(
    ///     style.patch(diff),
    ///     Style::default()
    ///         .underline_color(Color::Red)
    ///         .add_modifier(Modifier::UNDERLINED)
    /// );
    /// ```
    #[cfg(feature = "underline-color")]
    #[must_use = "`underline_color` returns the modified style without modifying the original"]
    pub const fn underline_color(mut self, color: Color) -> Self {
        self.underline_color = Some(color);
        self
    }

    /// Turns the given modifiers on.
    ///
    /// When this style is applied, the given modifiers are turned on and all other modifiers keep
    /// the value they already had. If this style previously removed any of the given modifiers,
    /// that removal is replaced, so the last call wins.
    ///
    /// The [`Stylize`] shorthands such as [`bold`](Stylize::bold) and [`italic`](Stylize::italic)
    /// call this method.
    ///
    /// See [How styles combine](crate::style#how-styles-combine) for how this interacts with
    /// styles rendered earlier.
    ///
    /// Adding an underline replaces any other underline type. If multiple underline types are
    /// supplied together, the first in this order takes precedence: [`Modifier::UNDERLINED`],
    /// [`Modifier::UNDER_CURLED`], [`Modifier::DOUBLE_UNDERLINED`], [`Modifier::UNDER_DOTTED`],
    /// [`Modifier::UNDER_DASHED`].
    ///
    /// ## Examples
    ///
    /// ```rust
    /// use ratatui_core::style::{Modifier, Style};
    ///
    /// let style = Style::default().add_modifier(Modifier::BOLD);
    /// let diff = Style::default().add_modifier(Modifier::ITALIC);
    /// let patched = style.patch(diff);
    /// assert_eq!(patched.add_modifier, Modifier::BOLD | Modifier::ITALIC);
    /// assert_eq!(patched.sub_modifier, Modifier::empty());
    /// ```
    #[must_use = "`add_modifier` returns the modified style without modifying the original"]
    pub const fn add_modifier(mut self, modifier: Modifier) -> Self {
        let underline_type = if modifier.contains(Modifier::UNDERLINED) {
            Modifier::UNDERLINED
        } else if modifier.contains(Modifier::UNDER_CURLED) {
            Modifier::UNDER_CURLED
        } else if modifier.contains(Modifier::DOUBLE_UNDERLINED) {
            Modifier::DOUBLE_UNDERLINED
        } else if modifier.contains(Modifier::UNDER_DOTTED) {
            Modifier::UNDER_DOTTED
        } else if modifier.contains(Modifier::UNDER_DASHED) {
            Modifier::UNDER_DASHED
        } else {
            Modifier::empty()
        };
        let modifier = modifier
            .difference(Modifier::ALL_UNDERLINES)
            .union(underline_type);

        if !underline_type.is_empty() {
            self.sub_modifier = self.sub_modifier.union(Modifier::ALL_UNDERLINES);
            self.add_modifier = self.add_modifier.difference(Modifier::ALL_UNDERLINES);
        }

        self.sub_modifier = self.sub_modifier.difference(modifier);
        self.add_modifier = self.add_modifier.union(modifier);
        self
    }

    /// Turns the given modifiers off.
    ///
    /// When this style is applied, the given modifiers are turned off and all other modifiers keep
    /// the value they already had. If this style previously added any of the given modifiers, that
    /// addition is replaced, so the last call wins.
    ///
    /// Use this to opt part of an area out of a modifier that an earlier style turned on, such as
    /// one span in a bold line. The [`Stylize`] shorthands such as [`not_bold`](Stylize::not_bold)
    /// and [`not_italic`](Stylize::not_italic)
    /// call this method. To turn off every modifier and color, use [`Style::reset`] instead.
    ///
    /// See [How styles combine](crate::style#how-styles-combine) for an example.
    ///
    /// ## Examples
    ///
    /// ```rust
    /// use ratatui_core::style::{Modifier, Style};
    ///
    /// let style = Style::default().add_modifier(Modifier::BOLD | Modifier::ITALIC);
    /// let diff = Style::default().remove_modifier(Modifier::ITALIC);
    /// let patched = style.patch(diff);
    /// assert_eq!(patched.add_modifier, Modifier::BOLD);
    /// assert_eq!(patched.sub_modifier, Modifier::ITALIC);
    /// ```
    #[must_use = "`remove_modifier` returns the modified style without modifying the original"]
    pub const fn remove_modifier(mut self, modifier: Modifier) -> Self {
        self = self.normalize_underlines();
        self.add_modifier = self.add_modifier.difference(modifier);
        self.sub_modifier = self.sub_modifier.union(modifier);
        self
    }

    /// Returns `true` if the style has the given modifier set.
    ///
    /// ## Examples
    ///
    /// ```rust
    /// use ratatui_core::style::{Modifier, Style};
    ///
    /// let style = Style::default().add_modifier(Modifier::BOLD | Modifier::ITALIC);
    /// assert!(style.has_modifier(Modifier::BOLD));
    /// assert!(style.has_modifier(Modifier::ITALIC));
    /// assert!(!style.has_modifier(Modifier::UNDERLINED));
    /// ```
    pub const fn has_modifier(self, modifier: Modifier) -> bool {
        self.add_modifier.contains(modifier) && !self.sub_modifier.contains(modifier)
    }

    /// Results in a combined style that is equivalent to applying the two individual styles to
    /// a style one after the other.
    ///
    /// `style` accepts any type that is convertible to [`Style`] (e.g. [`Style`], [`Color`], or
    /// your own type that implements [`Into<Style>`]).
    ///
    /// ## Examples
    /// ```
    /// use ratatui_core::style::{Color, Modifier, Style};
    ///
    /// let style_1 = Style::default().fg(Color::Yellow);
    /// let style_2 = Style::default().bg(Color::Red);
    /// let combined = style_1.patch(style_2);
    /// assert_eq!(
    ///     Style::default().patch(style_1).patch(style_2),
    ///     Style::default().patch(combined)
    /// );
    /// ```
    #[must_use = "`patch` returns the modified style without modifying the original"]
    pub fn patch<S: Into<Self>>(mut self, other: S) -> Self {
        self = self.normalize_underlines();
        let other = other.into().normalize_underlines();
        self.fg = other.fg.or(self.fg);
        self.bg = other.bg.or(self.bg);

        #[cfg(feature = "underline-color")]
        {
            self.underline_color = other.underline_color.or(self.underline_color);
        }

        self.add_modifier.remove(other.sub_modifier);
        self.add_modifier.insert(other.add_modifier);
        self.sub_modifier.remove(other.add_modifier);
        self.sub_modifier.insert(other.sub_modifier);

        self
    }

    /// Preserves underline replacement for styles constructed directly or copied from cells,
    /// without changing the add/remove masks of other modifiers.
    #[inline]
    pub(crate) const fn normalize_underlines(mut self) -> Self {
        if !self.add_modifier.intersects(Modifier::ALL_UNDERLINES) {
            return self;
        }
        let removed = self.sub_modifier.intersection(Modifier::ALL_UNDERLINES);
        self = self.add_modifier(self.add_modifier.intersection(Modifier::ALL_UNDERLINES));
        self.add_modifier = self.add_modifier.difference(removed);
        self.sub_modifier = self.sub_modifier.union(removed);
        self
    }

    /// Formats the style in a way that can be copy-pasted into code using the style shorthands.
    ///
    /// This is useful for debugging and for generating code snippets.
    pub(crate) fn fmt_stylize(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use fmt::Debug;
        if let Some(fg) = self.fg {
            fg.stylize_debug(ColorDebugKind::Foreground).fmt(f)?;
        }
        if let Some(bg) = self.bg {
            bg.stylize_debug(ColorDebugKind::Background).fmt(f)?;
        }
        #[cfg(feature = "underline-color")]
        if let Some(underline_color) = self.underline_color {
            underline_color
                .stylize_debug(ColorDebugKind::Underline)
                .fmt(f)?;
        }
        let modifiers = self.normalize_underlines();
        // Underline additions already imply removal of the other underline types.
        let mut set_not_underlined = modifiers.add_modifier.intersects(Modifier::ALL_UNDERLINES);
        for modifier in modifiers.add_modifier.iter() {
            match modifier {
                Modifier::BOLD => f.write_str(".bold()")?,
                Modifier::DIM => f.write_str(".dim()")?,
                Modifier::ITALIC => f.write_str(".italic()")?,
                Modifier::UNDERLINED => f.write_str(".underlined()")?,
                Modifier::UNDER_CURLED => f.write_str(".under_curled()")?,
                Modifier::DOUBLE_UNDERLINED => f.write_str(".double_underlined()")?,
                Modifier::UNDER_DOTTED => f.write_str(".under_dotted()")?,
                Modifier::UNDER_DASHED => f.write_str(".under_dashed()")?,
                Modifier::SLOW_BLINK => f.write_str(".slow_blink()")?,
                Modifier::RAPID_BLINK => f.write_str(".rapid_blink()")?,
                Modifier::REVERSED => f.write_str(".reversed()")?,
                Modifier::HIDDEN => f.write_str(".hidden()")?,
                Modifier::CROSSED_OUT => f.write_str(".crossed_out()")?,
                _ => f.write_fmt(format_args!(".add_modifier(Modifier::{modifier:?})"))?,
            }
        }
        for modifier in modifiers.sub_modifier.iter() {
            match modifier {
                Modifier::BOLD => f.write_str(".not_bold()")?,
                Modifier::DIM => f.write_str(".not_dim()")?,
                Modifier::ITALIC => f.write_str(".not_italic()")?,
                Modifier::UNDERLINED
                | Modifier::UNDER_CURLED
                | Modifier::DOUBLE_UNDERLINED
                | Modifier::UNDER_DOTTED
                | Modifier::UNDER_DASHED => {
                    if !set_not_underlined {
                        if modifiers.sub_modifier.contains(Modifier::ALL_UNDERLINES) {
                            set_not_underlined = true;
                            f.write_str(".not_underlined()")?;
                        } else {
                            f.write_fmt(format_args!(".remove_modifier(Modifier::{modifier:?})"))?;
                        }
                    }
                }
                Modifier::SLOW_BLINK => f.write_str(".not_slow_blink()")?,
                Modifier::RAPID_BLINK => f.write_str(".not_rapid_blink()")?,
                Modifier::REVERSED => f.write_str(".not_reversed()")?,
                Modifier::HIDDEN => f.write_str(".not_hidden()")?,
                Modifier::CROSSED_OUT => f.write_str(".not_crossed_out()")?,
                _ => f.write_fmt(format_args!(".remove_modifier(Modifier::{modifier:?})"))?,
            }
        }
        Ok(())
    }

    color!(pub const Color::Black, black(), on_black() -> Self);
    color!(pub const Color::Red, red(), on_red() -> Self);
    color!(pub const Color::Green, green(), on_green() -> Self);
    color!(pub const Color::Yellow, yellow(), on_yellow() -> Self);
    color!(pub const Color::Blue, blue(), on_blue() -> Self);
    color!(pub const Color::Magenta, magenta(), on_magenta() -> Self);
    color!(pub const Color::Cyan, cyan(), on_cyan() -> Self);
    color!(pub const Color::Gray, gray(), on_gray() -> Self);
    color!(pub const Color::DarkGray, dark_gray(), on_dark_gray() -> Self);
    color!(pub const Color::LightRed, light_red(), on_light_red() -> Self);
    color!(pub const Color::LightGreen, light_green(), on_light_green() -> Self);
    color!(pub const Color::LightYellow, light_yellow(), on_light_yellow() -> Self);
    color!(pub const Color::LightBlue, light_blue(), on_light_blue() -> Self);
    color!(pub const Color::LightMagenta, light_magenta(), on_light_magenta() -> Self);
    color!(pub const Color::LightCyan, light_cyan(), on_light_cyan() -> Self);
    color!(pub const Color::White, white(), on_white() -> Self);

    modifier!(pub const Modifier::BOLD, bold(), not_bold() -> Self);
    modifier!(pub const Modifier::DIM, dim(), not_dim() -> Self);
    modifier!(pub const Modifier::ITALIC, italic(), not_italic() -> Self);
    modifier!(pub const Modifier::ALL_UNDERLINES, _, not_underlined() -> Self);
    modifier!(pub const Modifier::UNDERLINED, underlined(), _ -> Self);
    modifier!(pub const Modifier::UNDER_CURLED, under_curled(), _ -> Self);
    modifier!(pub const Modifier::DOUBLE_UNDERLINED, double_underlined(), _ -> Self);
    modifier!(pub const Modifier::UNDER_DOTTED, under_dotted(), _ -> Self);
    modifier!(pub const Modifier::UNDER_DASHED, under_dashed(), _ -> Self);
    modifier!(pub const Modifier::SLOW_BLINK, slow_blink(), not_slow_blink() -> Self);
    modifier!(pub const Modifier::RAPID_BLINK, rapid_blink(), not_rapid_blink() -> Self);
    modifier!(pub const Modifier::REVERSED, reversed(), not_reversed() -> Self);
    modifier!(pub const Modifier::HIDDEN, hidden(), not_hidden() -> Self);
    modifier!(pub const Modifier::CROSSED_OUT, crossed_out(), not_crossed_out() -> Self);
}

impl From<Color> for Style {
    /// Creates a new `Style` with the given foreground color.
    ///
    /// To specify a foreground and background color, use the `from((fg, bg))` constructor.
    ///
    /// # Example
    ///
    /// ```rust
    /// use ratatui_core::style::{Color, Style};
    ///
    /// let style = Style::from(Color::Red);
    /// ```
    fn from(color: Color) -> Self {
        Self::new().fg(color)
    }
}

impl From<(Color, Color)> for Style {
    /// Creates a new `Style` with the given foreground and background colors.
    ///
    /// # Example
    ///
    /// ```rust
    /// use ratatui_core::style::{Color, Style};
    ///
    /// // red foreground, blue background
    /// let style = Style::from((Color::Red, Color::Blue));
    /// // default foreground, blue background
    /// let style = Style::from((Color::Reset, Color::Blue));
    /// ```
    fn from((fg, bg): (Color, Color)) -> Self {
        Self::new().fg(fg).bg(bg)
    }
}

impl From<Modifier> for Style {
    /// Creates a new `Style` with the given modifier added.
    ///
    /// To specify multiple modifiers, use the `|` operator.
    ///
    /// To specify modifiers to add and remove, use the `from((add_modifier, sub_modifier))`
    /// constructor.
    ///
    /// # Example
    ///
    /// ```rust
    /// use ratatui_core::style::{Style, Modifier};
    ///
    /// // add bold and italic
    /// let style = Style::from(Modifier::BOLD|Modifier::ITALIC);
    fn from(modifier: Modifier) -> Self {
        Self::new().add_modifier(modifier)
    }
}

impl From<(Modifier, Modifier)> for Style {
    /// Creates a new `Style` with the given modifiers added and removed.
    ///
    /// # Example
    ///
    /// ```rust
    /// use ratatui_core::style::{Modifier, Style};
    ///
    /// // add bold and italic, remove dim
    /// let style = Style::from((Modifier::BOLD | Modifier::ITALIC, Modifier::DIM));
    /// ```
    fn from((add_modifier, sub_modifier): (Modifier, Modifier)) -> Self {
        Self::new()
            .add_modifier(add_modifier)
            .remove_modifier(sub_modifier)
    }
}

impl From<(Color, Modifier)> for Style {
    /// Creates a new `Style` with the given foreground color and modifier added.
    ///
    /// To specify multiple modifiers, use the `|` operator.
    ///
    /// # Example
    ///
    /// ```rust
    /// use ratatui_core::style::{Color, Modifier, Style};
    ///
    /// // red foreground, add bold and italic
    /// let style = Style::from((Color::Red, Modifier::BOLD | Modifier::ITALIC));
    /// ```
    fn from((fg, modifier): (Color, Modifier)) -> Self {
        Self::new().fg(fg).add_modifier(modifier)
    }
}

impl From<(Color, Color, Modifier)> for Style {
    /// Creates a new `Style` with the given foreground and background colors and modifier added.
    ///
    /// To specify multiple modifiers, use the `|` operator.
    ///
    /// # Example
    ///
    /// ```rust
    /// use ratatui_core::style::{Color, Modifier, Style};
    ///
    /// // red foreground, blue background, add bold and italic
    /// let style = Style::from((Color::Red, Color::Blue, Modifier::BOLD | Modifier::ITALIC));
    /// ```
    fn from((fg, bg, modifier): (Color, Color, Modifier)) -> Self {
        Self::new().fg(fg).bg(bg).add_modifier(modifier)
    }
}

impl From<(Color, Color, Modifier, Modifier)> for Style {
    /// Creates a new `Style` with the given foreground and background colors and modifiers added
    /// and removed.
    ///
    /// # Example
    ///
    /// ```rust
    /// use ratatui_core::style::{Color, Modifier, Style};
    ///
    /// // red foreground, blue background, add bold and italic, remove dim
    /// let style = Style::from((
    ///     Color::Red,
    ///     Color::Blue,
    ///     Modifier::BOLD | Modifier::ITALIC,
    ///     Modifier::DIM,
    /// ));
    /// ```
    fn from((fg, bg, add_modifier, sub_modifier): (Color, Color, Modifier, Modifier)) -> Self {
        Self::new()
            .fg(fg)
            .bg(bg)
            .add_modifier(add_modifier)
            .remove_modifier(sub_modifier)
    }
}

#[cfg(test)]
mod tests {
    use alloc::format;

    use rstest::rstest;

    use super::*;
    use crate::buffer::Cell;

    #[rstest]
    #[case(Style::new(), "Style::new()")]
    #[case(Style::default(), "Style::new()")]
    #[case(Style::new().red(), "Style::new().red()")]
    #[case(Style::new().on_blue(), "Style::new().on_blue()")]
    #[case(Style::new().bold(), "Style::new().bold()")]
    #[case(Style::new().not_italic(), "Style::new().not_italic()")]
    #[case(Style::new().underlined(), "Style::new().underlined()")]
    #[case(Style::new().under_curled(), "Style::new().under_curled()")]
    #[case(Style::new().double_underlined(), "Style::new().double_underlined()")]
    #[case(Style::new().under_dotted(), "Style::new().under_dotted()")]
    #[case(Style::new().under_dashed(), "Style::new().under_dashed()")]
    #[case(Style::new().not_underlined(), "Style::new().not_underlined()")]
    #[case(
        Style::new().remove_modifier(Modifier::UNDERLINED),
        "Style::new().remove_modifier(Modifier::UNDERLINED)"
    )]
    #[case(
        Style::new().remove_modifier(Modifier::UNDER_CURLED),
        "Style::new().remove_modifier(Modifier::UNDER_CURLED)"
    )]
    #[case(
        Style::new().remove_modifier(Modifier::DOUBLE_UNDERLINED),
        "Style::new().remove_modifier(Modifier::DOUBLE_UNDERLINED)"
    )]
    #[case(
        Style::new().remove_modifier(Modifier::UNDER_DOTTED),
        "Style::new().remove_modifier(Modifier::UNDER_DOTTED)"
    )]
    #[case(
        Style::new().remove_modifier(Modifier::UNDER_DASHED),
        "Style::new().remove_modifier(Modifier::UNDER_DASHED)"
    )]
    #[case(
        Style::new().remove_modifier(Modifier::UNDERLINED | Modifier::UNDER_CURLED),
        "Style::new().remove_modifier(Modifier::UNDERLINED).remove_modifier(Modifier::UNDER_CURLED)"
    )]
    #[case(
        Style { add_modifier: Modifier::UNDERLINED | Modifier::UNDER_CURLED, ..Style::new() },
        "Style::new().underlined()"
    )]
    #[case(
        Style { add_modifier: Modifier::UNDERLINED, sub_modifier: Modifier::UNDERLINED, ..Style::new() },
        "Style::new().not_underlined()"
    )]
    #[case(
        Style { add_modifier: Modifier::BOLD, sub_modifier: Modifier::BOLD, ..Style::new() },
        "Style::new().bold().not_bold()"
    )]
    #[case(Style::new().underlined().under_curled(), "Style::new().under_curled()")]
    #[case(Style::new().not_italic(), "Style::new().not_italic()")]
    #[case(
        Style::new().red().on_blue().bold().italic().not_dim().not_hidden(),
        "Style::new().red().on_blue().bold().italic().not_dim().not_hidden()"
    )]
    fn debug(#[case] style: Style, #[case] expected: &'static str) {
        assert_eq!(format!("{style:?}"), expected);
    }

    #[test]
    fn combined_patch_gives_same_result_as_individual_patch() {
        let styles = [
            Style::new(),
            Style::new().fg(Color::Yellow),
            Style::new().bg(Color::Yellow),
            Style::new().add_modifier(Modifier::BOLD),
            Style::new().remove_modifier(Modifier::BOLD),
            Style::new().add_modifier(Modifier::ITALIC),
            Style::new().remove_modifier(Modifier::ITALIC),
            Style::new().add_modifier(Modifier::ITALIC | Modifier::BOLD),
            Style::new().remove_modifier(Modifier::ITALIC | Modifier::BOLD),
            Style::new().underlined(),
            Style::new().under_curled(),
            Style::new().double_underlined(),
            Style::new().under_dotted(),
            Style::new().under_dashed(),
            Style::new().not_underlined(),
            Style::new().remove_modifier(Modifier::UNDER_CURLED),
            Style::new().add_modifier(Modifier::UNDERLINED | Modifier::UNDER_CURLED),
            Style {
                add_modifier: Modifier::UNDERLINED,
                ..Style::new()
            },
            Style {
                add_modifier: Modifier::UNDER_CURLED,
                ..Style::new()
            },
        ];
        for &a in &styles {
            for &b in &styles {
                for &c in &styles {
                    for &d in &styles {
                        assert_eq!(
                            Style::new().patch(a).patch(b).patch(c).patch(d),
                            Style::new().patch(a.patch(b.patch(c.patch(d))))
                        );
                    }
                }
            }
        }
    }

    #[rstest]
    fn removing_copied_underline_preserves_replacement(
        #[values(
            Modifier::UNDERLINED,
            Modifier::UNDER_CURLED,
            Modifier::DOUBLE_UNDERLINED,
            Modifier::UNDER_DOTTED,
            Modifier::UNDER_DASHED
        )]
        existing: Modifier,
        #[values(
            Modifier::UNDERLINED,
            Modifier::UNDER_CURLED,
            Modifier::DOUBLE_UNDERLINED,
            Modifier::UNDER_DOTTED,
            Modifier::UNDER_DASHED
        )]
        replacement: Modifier,
    ) {
        let mut cell = Cell::new("a");
        cell.set_style(replacement);
        let copied = cell.style();
        let remove = Style::new().remove_modifier(replacement);
        let base = Style::new().add_modifier(existing | Modifier::BOLD);
        let sequential = base.patch(copied).patch(remove);
        assert_eq!(sequential.add_modifier, Modifier::BOLD);

        let combined = base.patch(copied.patch(remove));
        assert_eq!(combined, sequential);
        assert_eq!(base.patch(copied.remove_modifier(replacement)), sequential);
    }

    #[test]
    fn normalizing_underline_preserves_other_modifier_masks() {
        let style = Style {
            add_modifier: Modifier::UNDERLINED | Modifier::BOLD,
            sub_modifier: Modifier::UNDERLINED | Modifier::BOLD,
            ..Style::new()
        }
        .remove_modifier(Modifier::ITALIC);
        assert_eq!(style.add_modifier, Modifier::BOLD);
        assert_eq!(
            style.sub_modifier,
            Modifier::ALL_UNDERLINES | Modifier::BOLD | Modifier::ITALIC
        );
    }

    #[rstest]
    fn non_underline_modifier_conflicts_preserve_original_behavior(
        #[values(
            Modifier::BOLD,
            Modifier::DIM,
            Modifier::ITALIC,
            Modifier::SLOW_BLINK,
            Modifier::RAPID_BLINK,
            Modifier::REVERSED,
            Modifier::HIDDEN,
            Modifier::CROSSED_OUT
        )]
        modifier: Modifier,
    ) {
        let style = Style {
            add_modifier: modifier,
            sub_modifier: modifier,
            ..Style::new()
        };
        assert_eq!(style.remove_modifier(Modifier::empty()), style);
        assert_eq!(Style::new().patch(style), style);
        assert_eq!(style.patch(Style::new()), style);
        assert_eq!(
            style.add_modifier(modifier),
            Style::new().add_modifier(modifier)
        );
        assert_eq!(
            style.remove_modifier(modifier),
            Style::new().remove_modifier(modifier)
        );

        let mut cell = Cell::new("a");
        cell.set_style(modifier).set_style(style);
        assert_eq!(cell.modifier, Modifier::empty());
    }

    #[test]
    fn combine_individual_modifiers() {
        use crate::buffer::Buffer;
        use crate::layout::Rect;

        let mods = [
            Modifier::BOLD,
            Modifier::DIM,
            Modifier::ITALIC,
            Modifier::UNDERLINED,
            Modifier::UNDER_CURLED,
            Modifier::DOUBLE_UNDERLINED,
            Modifier::UNDER_DOTTED,
            Modifier::UNDER_DASHED,
            Modifier::SLOW_BLINK,
            Modifier::RAPID_BLINK,
            Modifier::REVERSED,
            Modifier::HIDDEN,
            Modifier::CROSSED_OUT,
        ];

        let mut buffer = Buffer::empty(Rect::new(0, 0, 1, 1));

        for m in mods {
            buffer[(0, 0)].set_style(Style::reset());
            buffer[(0, 0)].set_style(Style::new().add_modifier(m));
            let style = buffer[(0, 0)].style();
            assert!(style.add_modifier.contains(m));
            assert!(!style.sub_modifier.contains(m));
        }
    }

    #[rstest]
    #[case(Modifier::empty(), "NONE")]
    #[case(Modifier::BOLD, "BOLD")]
    #[case(Modifier::DIM, "DIM")]
    #[case(Modifier::ITALIC, "ITALIC")]
    #[case(Modifier::UNDERLINED, "UNDERLINED")]
    #[case(Modifier::SLOW_BLINK, "SLOW_BLINK")]
    #[case(Modifier::RAPID_BLINK, "RAPID_BLINK")]
    #[case(Modifier::REVERSED, "REVERSED")]
    #[case(Modifier::HIDDEN, "HIDDEN")]
    #[case(Modifier::CROSSED_OUT, "CROSSED_OUT")]
    #[case(Modifier::UNDER_CURLED, "UNDER_CURLED")]
    #[case(Modifier::DOUBLE_UNDERLINED, "DOUBLE_UNDERLINED")]
    #[case(Modifier::UNDER_DOTTED, "UNDER_DOTTED")]
    #[case(Modifier::UNDER_DASHED, "UNDER_DASHED")]
    #[case(Modifier::BOLD | Modifier::DIM, "BOLD | DIM")]
    #[case(
        Modifier::ALL_UNDERLINES,
        "UNDERLINED | UNDER_CURLED | DOUBLE_UNDERLINED | UNDER_DOTTED | UNDER_DASHED"
    )]
    #[case(
        Modifier::all(),
        "BOLD | DIM | ITALIC | UNDERLINED | SLOW_BLINK | RAPID_BLINK | REVERSED | HIDDEN | CROSSED_OUT | UNDER_CURLED | DOUBLE_UNDERLINED | UNDER_DOTTED | UNDER_DASHED"
    )]
    fn modifier_debug(#[case] modifier: Modifier, #[case] expected: &str) {
        assert_eq!(format!("{modifier:?}"), expected);
    }

    #[test]
    fn style_can_be_const() {
        const RED: Color = Color::Red;
        const BLACK: Color = Color::Black;
        const BOLD: Modifier = Modifier::BOLD;
        const ITALIC: Modifier = Modifier::ITALIC;

        const _RESET: Style = Style::reset();
        const _RED_FG: Style = Style::new().fg(RED);
        const _RED_FG_SHORT: Style = Style::new().red();
        const _BLACK_BG: Style = Style::new().bg(BLACK);
        const _BLACK_BG_SHORT: Style = Style::new().on_black();
        const _ADD_BOLD: Style = Style::new().add_modifier(BOLD);
        const _ADD_BOLD_SHORT: Style = Style::new().bold();
        const _REMOVE_ITALIC: Style = Style::new().remove_modifier(ITALIC);
        const _REMOVE_ITALIC_SHORT: Style = Style::new().not_italic();
        const ALL: Style = Style::new()
            .fg(RED)
            .bg(BLACK)
            .add_modifier(BOLD)
            .remove_modifier(ITALIC);
        const ALL_SHORT: Style = Style::new().red().on_black().bold().not_italic();
        assert_eq!(
            ALL,
            Style::new()
                .fg(Color::Red)
                .bg(Color::Black)
                .add_modifier(Modifier::BOLD)
                .remove_modifier(Modifier::ITALIC)
        );
        assert_eq!(ALL, ALL_SHORT);
    }

    #[test]
    fn has_modifier_checks() {
        // basic presence
        let style = Style::new().add_modifier(Modifier::BOLD | Modifier::ITALIC);
        assert!(style.has_modifier(Modifier::BOLD));
        assert!(style.has_modifier(Modifier::ITALIC));
        assert!(!style.has_modifier(Modifier::UNDERLINED));

        // removal prevents the modifier from being reported as present
        let style = Style::new()
            .add_modifier(Modifier::BOLD | Modifier::ITALIC)
            .remove_modifier(Modifier::ITALIC);
        assert!(style.has_modifier(Modifier::BOLD));
        assert!(!style.has_modifier(Modifier::ITALIC));

        // patching with a style that removes a modifier clears it
        let style = Style::new().add_modifier(Modifier::BOLD | Modifier::ITALIC);
        let patched = style.patch(Style::new().remove_modifier(Modifier::ITALIC));
        assert!(patched.has_modifier(Modifier::BOLD));
        assert!(!patched.has_modifier(Modifier::ITALIC));
    }

    #[rstest]
    #[case(Style::new().black(), Color::Black)]
    #[case(Style::new().red(), Color::Red)]
    #[case(Style::new().green(), Color::Green)]
    #[case(Style::new().yellow(), Color::Yellow)]
    #[case(Style::new().blue(), Color::Blue)]
    #[case(Style::new().magenta(), Color::Magenta)]
    #[case(Style::new().cyan(), Color::Cyan)]
    #[case(Style::new().white(), Color::White)]
    #[case(Style::new().gray(), Color::Gray)]
    #[case(Style::new().dark_gray(), Color::DarkGray)]
    #[case(Style::new().light_red(), Color::LightRed)]
    #[case(Style::new().light_green(), Color::LightGreen)]
    #[case(Style::new().light_yellow(), Color::LightYellow)]
    #[case(Style::new().light_blue(), Color::LightBlue)]
    #[case(Style::new().light_magenta(), Color::LightMagenta)]
    #[case(Style::new().light_cyan(), Color::LightCyan)]
    #[case(Style::new().white(), Color::White)]
    fn fg_can_be_stylized(#[case] stylized: Style, #[case] expected: Color) {
        assert_eq!(stylized, Style::new().fg(expected));
    }

    #[rstest]
    #[case(Style::new().on_black(), Color::Black)]
    #[case(Style::new().on_red(), Color::Red)]
    #[case(Style::new().on_green(), Color::Green)]
    #[case(Style::new().on_yellow(), Color::Yellow)]
    #[case(Style::new().on_blue(), Color::Blue)]
    #[case(Style::new().on_magenta(), Color::Magenta)]
    #[case(Style::new().on_cyan(), Color::Cyan)]
    #[case(Style::new().on_white(), Color::White)]
    #[case(Style::new().on_gray(), Color::Gray)]
    #[case(Style::new().on_dark_gray(), Color::DarkGray)]
    #[case(Style::new().on_light_red(), Color::LightRed)]
    #[case(Style::new().on_light_green(), Color::LightGreen)]
    #[case(Style::new().on_light_yellow(), Color::LightYellow)]
    #[case(Style::new().on_light_blue(), Color::LightBlue)]
    #[case(Style::new().on_light_magenta(), Color::LightMagenta)]
    #[case(Style::new().on_light_cyan(), Color::LightCyan)]
    #[case(Style::new().on_white(), Color::White)]
    fn bg_can_be_stylized(#[case] stylized: Style, #[case] expected: Color) {
        assert_eq!(stylized, Style::new().bg(expected));
    }

    #[rstest]
    #[case(Style::new().bold(), Modifier::BOLD)]
    #[case(Style::new().dim(), Modifier::DIM)]
    #[case(Style::new().italic(), Modifier::ITALIC)]
    #[case(Style::new().underlined(), Modifier::UNDERLINED)]
    #[case(Style::new().slow_blink(), Modifier::SLOW_BLINK)]
    #[case(Style::new().rapid_blink(), Modifier::RAPID_BLINK)]
    #[case(Style::new().reversed(), Modifier::REVERSED)]
    #[case(Style::new().hidden(), Modifier::HIDDEN)]
    #[case(Style::new().crossed_out(), Modifier::CROSSED_OUT)]
    fn add_modifier_can_be_stylized(#[case] stylized: Style, #[case] expected: Modifier) {
        assert_eq!(stylized, Style::new().add_modifier(expected));
    }

    #[rstest]
    #[case(Style::new().not_bold(), Modifier::BOLD)]
    #[case(Style::new().not_dim(), Modifier::DIM)]
    #[case(Style::new().not_italic(), Modifier::ITALIC)]
    #[case(Style::new().not_underlined(), Modifier::ALL_UNDERLINES)]
    #[case(Style::new().not_slow_blink(), Modifier::SLOW_BLINK)]
    #[case(Style::new().not_rapid_blink(), Modifier::RAPID_BLINK)]
    #[case(Style::new().not_reversed(), Modifier::REVERSED)]
    #[case(Style::new().not_hidden(), Modifier::HIDDEN)]
    #[case(Style::new().not_crossed_out(), Modifier::CROSSED_OUT)]
    fn remove_modifier_can_be_stylized(#[case] stylized: Style, #[case] expected: Modifier) {
        assert_eq!(stylized, Style::new().remove_modifier(expected));
    }

    #[test]
    fn from_color() {
        assert_eq!(Style::from(Color::Red), Style::new().fg(Color::Red));
    }

    #[test]
    fn from_color_color() {
        assert_eq!(
            Style::from((Color::Red, Color::Blue)),
            Style::new().fg(Color::Red).bg(Color::Blue)
        );
    }

    #[test]
    fn from_modifier() {
        assert_eq!(
            Style::from(Modifier::BOLD | Modifier::ITALIC),
            Style::new()
                .add_modifier(Modifier::BOLD)
                .add_modifier(Modifier::ITALIC)
        );
    }

    #[test]
    fn from_modifier_modifier() {
        assert_eq!(
            Style::from((Modifier::BOLD | Modifier::ITALIC, Modifier::DIM)),
            Style::new()
                .add_modifier(Modifier::BOLD)
                .add_modifier(Modifier::ITALIC)
                .remove_modifier(Modifier::DIM)
        );
    }

    #[test]
    fn from_color_modifier() {
        assert_eq!(
            Style::from((Color::Red, Modifier::BOLD | Modifier::ITALIC)),
            Style::new()
                .fg(Color::Red)
                .add_modifier(Modifier::BOLD)
                .add_modifier(Modifier::ITALIC)
        );
    }

    #[test]
    fn from_color_color_modifier() {
        assert_eq!(
            Style::from((Color::Red, Color::Blue, Modifier::BOLD | Modifier::ITALIC)),
            Style::new()
                .fg(Color::Red)
                .bg(Color::Blue)
                .add_modifier(Modifier::BOLD)
                .add_modifier(Modifier::ITALIC)
        );
    }

    #[test]
    fn from_color_color_modifier_modifier() {
        assert_eq!(
            Style::from((
                Color::Red,
                Color::Blue,
                Modifier::BOLD | Modifier::ITALIC,
                Modifier::DIM
            )),
            Style::new()
                .fg(Color::Red)
                .bg(Color::Blue)
                .add_modifier(Modifier::BOLD)
                .add_modifier(Modifier::ITALIC)
                .remove_modifier(Modifier::DIM)
        );
    }

    #[test]
    fn set_few_underline_types() {
        let mut cell = Cell::new("a");

        cell.set_style(
            Style::new()
                .add_modifier(Modifier::UNDERLINED)
                .add_modifier(Modifier::DOUBLE_UNDERLINED)
                .add_modifier(Modifier::BOLD),
        );
        assert_eq!(cell.modifier, Modifier::DOUBLE_UNDERLINED | Modifier::BOLD);

        cell.set_style(Style::new().add_modifier(Modifier::UNDERLINED));
        assert_eq!(cell.modifier, Modifier::UNDERLINED | Modifier::BOLD);

        cell.set_style(Style::new().add_modifier(Modifier::ITALIC));
        assert_eq!(
            cell.modifier,
            Modifier::UNDERLINED | Modifier::BOLD | Modifier::ITALIC
        );

        cell.set_style(Style::new().remove_modifier(Modifier::DOUBLE_UNDERLINED));
        assert_eq!(
            cell.modifier,
            Modifier::UNDERLINED | Modifier::BOLD | Modifier::ITALIC
        );

        cell.set_style(Style::new().remove_modifier(Modifier::UNDERLINED));
        assert_eq!(cell.modifier, Modifier::BOLD | Modifier::ITALIC);

        cell.set_style(Style::new().remove_modifier(Modifier::BOLD).add_modifier(
            Modifier::DIM
                | Modifier::DOUBLE_UNDERLINED
                | Modifier::UNDER_DOTTED
                | Modifier::UNDER_DASHED,
        ));
        assert_eq!(
            cell.modifier,
            Modifier::ITALIC | Modifier::DOUBLE_UNDERLINED | Modifier::DIM
        );
    }

    #[rstest]
    #[case(Modifier::ALL_UNDERLINES, Modifier::UNDERLINED)]
    #[case(Modifier::UNDERLINED | Modifier::UNDER_CURLED, Modifier::UNDERLINED)]
    #[case(Modifier::UNDER_CURLED | Modifier::DOUBLE_UNDERLINED, Modifier::UNDER_CURLED)]
    #[case(Modifier::DOUBLE_UNDERLINED | Modifier::UNDER_DOTTED, Modifier::DOUBLE_UNDERLINED)]
    #[case(Modifier::UNDER_DOTTED | Modifier::UNDER_DASHED, Modifier::UNDER_DOTTED)]
    fn combined_underlines_replace_existing_type(
        #[case] modifiers: Modifier,
        #[case] expected: Modifier,
        #[values(
            Modifier::UNDERLINED,
            Modifier::UNDER_CURLED,
            Modifier::DOUBLE_UNDERLINED,
            Modifier::UNDER_DOTTED,
            Modifier::UNDER_DASHED
        )]
        existing: Modifier,
    ) {
        let style = Style::new().add_modifier(modifiers | Modifier::BOLD);
        assert_eq!(style.add_modifier, expected | Modifier::BOLD);
        assert_eq!(style.sub_modifier, Modifier::ALL_UNDERLINES - expected);

        let patched = Style::new().add_modifier(existing).patch(style);
        assert_eq!(patched.add_modifier, expected | Modifier::BOLD);

        let mut cell = Cell::new("a");
        cell.set_style(existing).set_style(style);
        assert_eq!(cell.modifier, expected | Modifier::BOLD);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serialize_then_deserialize() {
        let style = Style {
            fg: Some(Color::Rgb(255, 0, 255)),
            bg: Some(Color::White),
            #[cfg(feature = "underline-color")]
            underline_color: Some(Color::Indexed(3)),
            add_modifier: Modifier::UNDERLINED,
            sub_modifier: Modifier::CROSSED_OUT,
        };

        let json_str = serde_json::to_string(&style).unwrap();
        let json_value: serde_json::Value = serde_json::from_str(&json_str).unwrap();

        let mut expected_json = serde_json::json!({
            "fg": "#FF00FF",
            "bg": "White",
            "add_modifier": "UNDERLINED",
            "sub_modifier": "CROSSED_OUT"
        });

        #[cfg(feature = "underline-color")]
        {
            expected_json
                .as_object_mut()
                .unwrap()
                .insert("underline_color".into(), "3".into());
        }

        assert_eq!(json_value, expected_json);

        let deserialized: Style = serde_json::from_str(&json_str).unwrap();
        assert_eq!(deserialized, style);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_defaults() {
        let style = Style {
            fg: None,
            bg: None,
            #[cfg(feature = "underline-color")]
            underline_color: None,
            add_modifier: Modifier::empty(),
            sub_modifier: Modifier::empty(),
        };

        let json_str = serde_json::to_string(&style).unwrap();
        assert_eq!(json_str, "{}");

        let deserialized: Style = serde_json::from_str(&json_str).unwrap();
        assert_eq!(deserialized, style);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserialize_null_modifiers() {
        let json_value = serde_json::json!({
            "add_modifier": serde_json::Value::Null,
            "sub_modifier": serde_json::Value::Null
        });
        let json_str = serde_json::to_string(&json_value).unwrap();

        let style: Style = serde_json::from_str(&json_str).unwrap();

        assert!(style.add_modifier.is_empty());
        assert!(style.sub_modifier.is_empty());
    }
}
