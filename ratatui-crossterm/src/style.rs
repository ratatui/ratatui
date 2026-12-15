use crossterm::style::{
    Attribute as CrosstermAttribute, Attributes as CrosstermAttributes, ContentStyle,
};
use ratatui_core::style::{Modifier, Style};

use crate::attributes::{
    ADD_ATTRIBUTES, REMOVE_ATTRIBUTES, matching_attributes, matching_modifiers,
};
use crate::{FromCrossterm, IntoCrossterm, crossterm};

impl IntoCrossterm<ContentStyle> for Style {
    fn into_crossterm(self) -> ContentStyle {
        let style = Self::new().patch(self);

        let mut attributes = added_attributes(style.add_modifier);
        attributes.extend(removed_attributes(style.add_modifier, style.sub_modifier));

        ContentStyle {
            foreground_color: style.fg.map(IntoCrossterm::into_crossterm),
            background_color: style.bg.map(IntoCrossterm::into_crossterm),
            #[cfg(feature = "underline-color")]
            underline_color: style.underline_color.map(IntoCrossterm::into_crossterm),
            #[cfg(not(feature = "underline-color"))]
            underline_color: None,
            attributes,
        }
    }
}

/// The attributes that turn on the modifiers in `add_modifier`.
fn added_attributes(add_modifier: Modifier) -> CrosstermAttributes {
    matching_attributes(add_modifier, &ADD_ATTRIBUTES)
        .fold(CrosstermAttributes::none(), CrosstermAttributes::with)
}

/// The attributes that turn off the modifiers in `sub_modifier`.
///
/// Crossterm has one attribute that clears every underline style, so it is only set when the
/// style isn't also adding an underline, which would otherwise be cleared again.
fn removed_attributes(add_modifier: Modifier, mut sub_modifier: Modifier) -> CrosstermAttributes {
    if add_modifier.intersects(Modifier::ALL_UNDERLINES) {
        sub_modifier -= Modifier::ALL_UNDERLINES;
    }
    let mut attributes = matching_attributes(sub_modifier, &REMOVE_ATTRIBUTES)
        .fold(CrosstermAttributes::none(), CrosstermAttributes::with);
    if sub_modifier.contains(Modifier::BOLD) {
        attributes.set(CrosstermAttribute::NoBold);
    }
    if sub_modifier.contains(Modifier::DIM) {
        attributes.set(CrosstermAttribute::NormalIntensity);
    }
    attributes
}

impl FromCrossterm<ContentStyle> for Style {
    fn from_crossterm(value: ContentStyle) -> Self {
        let mut sub_modifier = matching_modifiers(value.attributes, &REMOVE_ATTRIBUTES);
        if value.attributes.has(CrosstermAttribute::NoBold) {
            sub_modifier |= Modifier::BOLD;
        }
        if value.attributes.has(CrosstermAttribute::NormalIntensity) {
            sub_modifier |= Modifier::BOLD | Modifier::DIM;
        }

        let style = Self {
            fg: value.foreground_color.map(FromCrossterm::from_crossterm),
            bg: value.background_color.map(FromCrossterm::from_crossterm),
            #[cfg(feature = "underline-color")]
            underline_color: value.underline_color.map(FromCrossterm::from_crossterm),
            add_modifier: Modifier::from_crossterm(value.attributes),
            sub_modifier,
        };
        Self::new().patch(style)
    }
}
#[cfg(test)]
mod tests {
    use crossterm::style::Color as CrosstermColor;
    use ratatui_core::buffer::Cell;
    use ratatui_core::style::Color;
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case(ContentStyle::default(), Style::default())]
    #[case(
        ContentStyle {
            foreground_color: Some(CrosstermColor::DarkYellow),
            ..Default::default()
        },
        Style::default().fg(Color::Yellow)
    )]
    #[case(
        ContentStyle {
            background_color: Some(CrosstermColor::DarkYellow),
            ..Default::default()
        },
        Style::default().bg(Color::Yellow)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::Bold),
            ..Default::default()
        },
        Style::default().add_modifier(Modifier::BOLD)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoBold),
            ..Default::default()
        },
        Style::default().remove_modifier(Modifier::BOLD)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NormalIntensity),
            ..Default::default()
        },
        Style::default().remove_modifier(Modifier::BOLD | Modifier::DIM)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::Italic),
            ..Default::default()
        },
        Style::default().add_modifier(Modifier::ITALIC)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoItalic),
            ..Default::default()
        },
        Style::default().remove_modifier(Modifier::ITALIC)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(
                [CrosstermAttribute::Bold, CrosstermAttribute::Italic].as_ref()
            ),
            ..Default::default()
        },
        Style::default()
            .add_modifier(Modifier::BOLD)
            .add_modifier(Modifier::ITALIC)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(
                [CrosstermAttribute::NoBold, CrosstermAttribute::NoItalic].as_ref()
            ),
            ..Default::default()
        },
        Style::default()
            .remove_modifier(Modifier::BOLD)
            .remove_modifier(Modifier::ITALIC)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(
                [CrosstermAttribute::Bold, CrosstermAttribute::Underlined].as_ref()
            ),
            ..Default::default()
        },
        Style::default()
            .add_modifier(Modifier::BOLD)
            .add_modifier(Modifier::UNDERLINED)
            .remove_modifier(Modifier::UNDER_CURLED)
            .remove_modifier(Modifier::DOUBLE_UNDERLINED)
            .remove_modifier(Modifier::UNDER_DOTTED)
            .remove_modifier(Modifier::UNDER_DASHED)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(
                [CrosstermAttribute::Undercurled].as_ref()
            ),
            ..Default::default()
        },
        Style::default()
            .add_modifier(Modifier::UNDER_CURLED)
            .remove_modifier(Modifier::UNDERLINED)
            .remove_modifier(Modifier::DOUBLE_UNDERLINED)
            .remove_modifier(Modifier::UNDER_DOTTED)
            .remove_modifier(Modifier::UNDER_DASHED)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(
                [CrosstermAttribute::Italic, CrosstermAttribute::DoubleUnderlined].as_ref()
            ),
            ..Default::default()
        },
        Style::default()
            .add_modifier(Modifier::ITALIC)
            .add_modifier(Modifier::DOUBLE_UNDERLINED)
            .remove_modifier(Modifier::UNDERLINED)
            .remove_modifier(Modifier::UNDER_CURLED)
            .remove_modifier(Modifier::UNDER_DOTTED)
            .remove_modifier(Modifier::UNDER_DASHED)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(
                [CrosstermAttribute::Italic, CrosstermAttribute::Underdotted].as_ref()
            ),
            ..Default::default()
        },
        Style::default()
            .add_modifier(Modifier::ITALIC)
            .add_modifier(Modifier::UNDER_DOTTED)
            .remove_modifier(Modifier::UNDERLINED)
            .remove_modifier(Modifier::UNDER_CURLED)
            .remove_modifier(Modifier::DOUBLE_UNDERLINED)
            .remove_modifier(Modifier::UNDER_DASHED)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(
                [CrosstermAttribute::Italic, CrosstermAttribute::Underdashed].as_ref()
            ),
            ..Default::default()
        },
        Style::default()
            .add_modifier(Modifier::ITALIC)
            .add_modifier(Modifier::UNDER_DASHED)
            .remove_modifier(Modifier::UNDERLINED)
            .remove_modifier(Modifier::UNDER_CURLED)
            .remove_modifier(Modifier::UNDER_DOTTED)
            .remove_modifier(Modifier::DOUBLE_UNDERLINED)
    )]
    #[case(
        ContentStyle {
            attributes: CrosstermAttributes::from(
                [CrosstermAttribute::Bold, CrosstermAttribute::NoUnderline].as_ref()
            ),
            ..Default::default()
        },
        Style::default()
            .add_modifier(Modifier::BOLD)
            .remove_modifier(Modifier::UNDERLINED)
            .remove_modifier(Modifier::UNDER_CURLED)
            .remove_modifier(Modifier::DOUBLE_UNDERLINED)
            .remove_modifier(Modifier::UNDER_DOTTED)
            .remove_modifier(Modifier::UNDER_DASHED)
    )]
    fn from_crossterm_content_style(#[case] content_style: ContentStyle, #[case] style: Style) {
        assert_eq!(Style::from_crossterm(content_style), style);
    }

    #[rstest]
    #[case(&[CrosstermAttribute::Underlined, CrosstermAttribute::Undercurled], Modifier::UNDERLINED)]
    #[case(&[CrosstermAttribute::Undercurled, CrosstermAttribute::DoubleUnderlined], Modifier::UNDER_CURLED)]
    #[case(&[CrosstermAttribute::DoubleUnderlined, CrosstermAttribute::Underdotted], Modifier::DOUBLE_UNDERLINED)]
    #[case(&[CrosstermAttribute::Underdotted, CrosstermAttribute::Underdashed], Modifier::UNDER_DOTTED)]
    #[case(&[CrosstermAttribute::Underlined, CrosstermAttribute::Undercurled, CrosstermAttribute::NoUnderline], Modifier::empty())]
    fn from_crossterm_combined_underlines(
        #[case] attributes: &[CrosstermAttribute],
        #[case] expected: Modifier,
    ) {
        let mut attributes = CrosstermAttributes::from(attributes);
        attributes.set(CrosstermAttribute::Bold);
        let style = Style::from_crossterm(ContentStyle {
            attributes,
            ..Default::default()
        });
        assert_eq!(style.add_modifier, expected | Modifier::BOLD);
        assert_eq!(style.sub_modifier, Modifier::ALL_UNDERLINES - expected);

        let mut cell = Cell::new("a");
        cell.set_style(Modifier::UNDER_DASHED).set_style(style);
        assert_eq!(cell.modifier, expected | Modifier::BOLD);
    }

    #[test]
    #[cfg(feature = "underline-color")]
    fn from_crossterm_content_style_underline() {
        let content_style = ContentStyle {
            underline_color: Some(CrosstermColor::DarkRed),
            ..Default::default()
        };
        assert_eq!(
            Style::from_crossterm(content_style),
            Style::default().underline_color(Color::Red)
        );
    }

    #[rstest]
    fn into_crossterm_explicit_underline_removal(
        #[values(
            Modifier::UNDERLINED,
            Modifier::UNDER_CURLED,
            Modifier::DOUBLE_UNDERLINED,
            Modifier::UNDER_DOTTED,
            Modifier::UNDER_DASHED
        )]
        modifier: Modifier,
    ) {
        let style = Style {
            add_modifier: modifier | Modifier::BOLD,
            sub_modifier: modifier,
            ..Style::new()
        };
        let content_style: ContentStyle = style.into_crossterm();
        assert_eq!(
            content_style.attributes,
            CrosstermAttributes::from(
                [CrosstermAttribute::Bold, CrosstermAttribute::NoUnderline].as_ref()
            )
        );

        let mut cell = Cell::new("a");
        cell.set_style(Modifier::UNDER_DASHED).set_style(style);
        assert_eq!(cell.modifier, Modifier::BOLD);
    }

    #[rstest]
    #[case(CrosstermAttribute::Bold, CrosstermAttribute::NoBold, Modifier::BOLD)]
    #[case(
        CrosstermAttribute::Italic,
        CrosstermAttribute::NoItalic,
        Modifier::ITALIC
    )]
    #[case(
        CrosstermAttribute::Reverse,
        CrosstermAttribute::NoReverse,
        Modifier::REVERSED
    )]
    #[case(
        CrosstermAttribute::Hidden,
        CrosstermAttribute::NoHidden,
        Modifier::HIDDEN
    )]
    #[case(
        CrosstermAttribute::CrossedOut,
        CrosstermAttribute::NotCrossedOut,
        Modifier::CROSSED_OUT
    )]
    fn non_underline_conflicts_preserve_conversion_flags(
        #[case] add: CrosstermAttribute,
        #[case] remove: CrosstermAttribute,
        #[case] modifier: Modifier,
    ) {
        let content_style = ContentStyle {
            attributes: CrosstermAttributes::from([add, remove].as_ref()),
            ..Default::default()
        };
        let style = Style {
            add_modifier: modifier,
            sub_modifier: modifier,
            ..Style::new()
        };
        assert_eq!(Style::from_crossterm(content_style), style);
        assert_eq!(style.into_crossterm(), content_style);
    }

    #[rstest]
    #[case(Style::default(), ContentStyle::default())]
    #[case(
        Style::default().fg(Color::Yellow),
        ContentStyle {
            foreground_color: Some(CrosstermColor::DarkYellow),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().bg(Color::Yellow),
        ContentStyle {
            background_color: Some(CrosstermColor::DarkYellow),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::BOLD),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::Bold),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::BOLD),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoBold),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::ITALIC),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::Italic),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::ITALIC),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoItalic),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::UNDERLINED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::Underlined),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::UNDERLINED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoUnderline),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::UNDER_CURLED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::Undercurled),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::UNDER_CURLED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoUnderline),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::DOUBLE_UNDERLINED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::DoubleUnderlined),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::DOUBLE_UNDERLINED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoUnderline),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::UNDER_DOTTED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::Underdotted),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::UNDER_DOTTED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoUnderline),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::UNDER_DASHED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::Underdashed),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::UNDER_DASHED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoUnderline),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::DIM),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::Dim),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::DIM),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NormalIntensity),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::SLOW_BLINK),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::SlowBlink),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::RAPID_BLINK),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::RapidBlink),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::SLOW_BLINK),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoBlink),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::REVERSED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::Reverse),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::REVERSED),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoReverse),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::HIDDEN),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::Hidden),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::HIDDEN),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NoHidden),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().add_modifier(Modifier::CROSSED_OUT),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::CrossedOut),
            ..Default::default()
        }
    )]
    #[case(
        Style::default().remove_modifier(Modifier::CROSSED_OUT),
        ContentStyle {
            attributes: CrosstermAttributes::from(CrosstermAttribute::NotCrossedOut),
            ..Default::default()
        }
    )]
    #[case(
        Style::default()
            .add_modifier(Modifier::BOLD)
            .add_modifier(Modifier::ITALIC),
        ContentStyle {
            attributes: CrosstermAttributes::from(
                [CrosstermAttribute::Bold, CrosstermAttribute::Italic].as_ref()
            ),
            ..Default::default()
        }
    )]
    #[case(
        Style::default()
            .remove_modifier(Modifier::BOLD)
            .remove_modifier(Modifier::ITALIC),
        ContentStyle {
            attributes: CrosstermAttributes::from(
                [CrosstermAttribute::NoBold, CrosstermAttribute::NoItalic].as_ref()
            ),
            ..Default::default()
        }
    )]
    fn into_crossterm_content_style(#[case] style: Style, #[case] content_style: ContentStyle) {
        assert_eq!(style.into_crossterm(), content_style);
    }

    #[test]
    #[cfg(feature = "underline-color")]
    fn into_crossterm_content_style_underline() {
        let style = Style::default().underline_color(Color::Red);
        let content_style = ContentStyle {
            underline_color: Some(CrosstermColor::DarkRed),
            ..Default::default()
        };
        assert_eq!(style.into_crossterm(), content_style);
    }
}
