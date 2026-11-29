#![deny(missing_docs)]
use crate::text::Span;

/// What a [`Line`] shows where its content is cut off.
///
/// When a line is wider than the area it is rendered in, the side its alignment pushes past the
/// area is cut off: a left-aligned line loses its end, a right-aligned line loses its start, and a
/// centered line loses both. [`Overflow::Clip`] cuts the content silently. The other variants draw
/// a marker in place of the outermost columns on each side that is cut, so it is clear that the
/// text continues. When a wide character next to the marker does not fit, it is left out and the
/// marker stays next to the visible text.
///
/// The marker takes the style of the text it replaces next to the visible text. The style of an
/// [`Overflow::Custom`] span is patched on top of that.
///
/// Set the overflow of a line with [`Line::overflow`], or of every line in a text with
/// [`Text::overflow`]. The overflow of a line takes precedence over the overflow of its text.
///
/// # Examples
///
/// ```rust
/// use ratatui_core::buffer::Buffer;
/// use ratatui_core::layout::Rect;
/// use ratatui_core::text::{Line, Overflow};
/// use ratatui_core::widgets::Widget;
///
/// let mut buf = Buffer::empty(Rect::new(0, 0, 12, 3));
/// let content = "This text is too long.";
/// Line::from(content).render(Rect::new(0, 0, 12, 1), &mut buf);
/// Line::from(content)
///     .overflow(Overflow::Ellipsis)
///     .render(Rect::new(0, 1, 12, 1), &mut buf);
/// Line::from(content)
///     .right_aligned()
///     .overflow(Overflow::Custom("<<".into()))
///     .render(Rect::new(0, 2, 12, 1), &mut buf);
/// assert_eq!(
///     buf,
///     Buffer::with_lines(["This text is", "This text i…", "<< too long."])
/// );
/// ```
///
/// [`Line`]: crate::text::Line
/// [`Line::overflow`]: crate::text::Line::overflow
/// [`Text::overflow`]: crate::text::Text::overflow
#[derive(Debug, Default, Clone, Eq, PartialEq, Hash)]
#[non_exhaustive]
pub enum Overflow<'a> {
    /// Cuts the content at the edge of the area without a marker.
    #[default]
    Clip,
    /// Draws an ellipsis (`…`) where the content is cut off.
    Ellipsis,
    /// Draws the given span where the content is cut off.
    ///
    /// A marker wider than one column replaces as many columns of content. If the area is too
    /// narrow for the marker, the marker itself is cut off, and a wide character in the marker
    /// that does not fit is left out.
    Custom(Span<'a>),
}

impl Overflow<'_> {
    /// Converts this `Overflow` into an `Overflow<'static>` that owns its content, cloning the
    /// [`Overflow::Custom`] marker only if it is borrowed.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use ratatui_core::text::Overflow;
    ///
    /// let marker = String::from(">");
    /// let overflow = Overflow::Custom(marker.as_str().into()).into_owned();
    /// drop(marker);
    ///
    /// assert_eq!(overflow, Overflow::Custom(">".into()));
    /// ```
    #[must_use]
    pub fn into_owned(self) -> Overflow<'static> {
        match self {
            Self::Clip => Overflow::Clip,
            Self::Ellipsis => Overflow::Ellipsis,
            Self::Custom(marker) => Overflow::Custom(marker.into_owned()),
        }
    }

    /// Returns the marker to draw where the content is cut off, or `None` for [`Overflow::Clip`].
    pub(crate) fn marker(&self) -> Option<Span<'_>> {
        match self {
            Self::Clip => None,
            Self::Ellipsis => Some(Span::raw("…")),
            Self::Custom(marker) => Some(Span::from(marker)),
        }
    }
}

/// Creates an `Overflow` that borrows the [`Overflow::Custom`] marker of another `Overflow`
/// instead of cloning it.
impl<'b, 'a: 'b> From<&'b Overflow<'a>> for Overflow<'b> {
    fn from(overflow: &'b Overflow<'a>) -> Self {
        match overflow {
            Overflow::Clip => Self::Clip,
            Overflow::Ellipsis => Self::Ellipsis,
            Overflow::Custom(marker) => Self::Custom(Span::from(marker)),
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::borrow::Cow;
    use alloc::string::String;

    use super::*;
    use crate::style::Stylize;

    #[test]
    fn default_is_clip() {
        assert_eq!(Overflow::default(), Overflow::Clip);
    }

    #[test]
    fn marker() {
        assert_eq!(Overflow::Clip.marker(), None);
        assert_eq!(Overflow::Ellipsis.marker(), Some(Span::raw("…")));
        assert_eq!(
            Overflow::Custom(">>".red()).marker(),
            Some(Span::raw(">>").red())
        );
    }

    #[test]
    fn into_owned_keeps_variant() {
        assert_eq!(Overflow::Clip.into_owned(), Overflow::Clip);
        assert_eq!(Overflow::Ellipsis.into_owned(), Overflow::Ellipsis);
        let marker = String::from(">");
        let owned = Overflow::Custom(Span::raw(marker.as_str()).red()).into_owned();
        drop(marker);
        let Overflow::Custom(span) = &owned else {
            panic!("expected a custom marker, got {owned:?}");
        };
        assert!(matches!(span.content, Cow::Owned(_)));
        assert_eq!(*span, Span::raw(">").red());
    }

    #[test]
    fn from_ref_borrows_custom_marker() {
        let overflow = Overflow::Custom(Span::raw(String::from(">")).red());
        let borrowed = Overflow::from(&overflow);
        assert_eq!(borrowed, overflow);
        let (Overflow::Custom(stored), Overflow::Custom(span)) = (&overflow, &borrowed) else {
            panic!("expected custom markers, got {overflow:?} and {borrowed:?}");
        };
        let Cow::Borrowed(content) = span.content else {
            panic!("expected borrowed content, got {:?}", span.content);
        };
        assert!(core::ptr::eq(content, stored.content.as_ref()));
        assert_eq!(Overflow::from(&Overflow::Clip), Overflow::Clip);
        assert_eq!(Overflow::from(&Overflow::Ellipsis), Overflow::Ellipsis);
    }
}
