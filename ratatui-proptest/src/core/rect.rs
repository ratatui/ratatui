use proptest::prelude::*;
use ratatui_core::layout::{Margin, Offset, Rect};

use crate::config;
use crate::strategies::size;

/// Unlike [`area`](crate::strategies::area), this can be as large as a `Rect` allows.
fn rect() -> impl Strategy<Value = Rect> {
    (size(), size(), size(), size())
        .prop_map(|(x, y, width, height)| Rect::new(x, y, width, height))
}

proptest! {
    #![proptest_config(config())]

    #[test]
    fn intersection_is_empty_unless_rects_intersect(a in rect(), b in rect()) {
        prop_assert_eq!(a.intersects(b), !a.intersection(b).is_empty());
    }

    #[test]
    fn union_contains_both_rects(a in rect(), b in rect()) {
        let union = a.union(b);
        prop_assert_eq!(union.intersection(a), a);
        prop_assert_eq!(union.intersection(b), b);
    }

    #[test]
    fn inner_is_inside(rect in rect(), horizontal in size(), vertical in size()) {
        let inner = rect.inner(Margin::new(horizontal, vertical));
        prop_assert!(inner.is_empty() || rect.intersection(inner) == inner);
    }

    #[test]
    fn outer_contains_rect(rect in rect(), horizontal in size(), vertical in size()) {
        let outer = rect.outer(Margin::new(horizontal, vertical));
        prop_assert_eq!(outer.intersection(rect), rect);
    }

    #[test]
    fn offset_keeps_size(rect in rect(), x in any::<i32>(), y in any::<i32>()) {
        let offset = Offset::new(x, y);
        prop_assert_eq!((rect + offset).as_size(), rect.as_size());
        prop_assert_eq!((rect - offset).as_size(), rect.as_size());
    }
}
