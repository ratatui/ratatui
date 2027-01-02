# Breaking Changes

This document contains a list of breaking changes in each version and some notes to help migrate
between versions. It is compiled manually from the commit history and changelog. We also tag PRs on
GitHub with a [breaking change] label.

[breaking change]: (https://github.com/ratatui/ratatui/issues?q=label%3A%22breaking+change%22)

## Summary

This is a quick summary of the sections below:

- [v0.31.0](#v0310)
  - `Buffer::resize` preserves cells at their `(x, y)` coordinates
  - `ListState` navigation stays within the rendered item count
  - `Flex::SpaceBetween` with a single item now preserves fixed-size constraints
  - `Scrollbar` thumb now reaches the end of the track when the content is fully scrolled
  - `Backend` adds cursor save and restore methods
  - The calendar widget moved from `ratatui-widgets` to the new `ratatui-calendar` crate
  - The calendar widget uses `jiff` dates instead of `time` dates
  - `Widget` is implemented for `&Box<W>` and `WidgetRef` for `Box<W>`, which conflicts with manual
    impls for boxed widgets
  - Removed APIs deprecated in v0.26.x
  - The `scrolling-regions` feature is removed. `Terminal::insert_before` now requires a backend
    that implements the new `ScrollByRegion` trait
  - `HighlightSpacing` is split into `ListHighlightSpacing` and `TableHighlightSpacing`
  - `Paragraph::scroll` now accepts `(usize, usize)` instead of `(u16, u16)`
  - `Layout::try_areas` and `Rect::try_layout` return `LayoutError` instead of `TryFromSliceError`
- [v0.30.1](#v0301)
  - Adding `AsRef` impls for widgets may affect type inference in rare cases
  - MSRV is now 1.88.0
- [v0.30.0](#v0300)
  - `Flex::SpaceAround` now mirrors flexbox: space between items is twice the size of the outer gaps
    are twice the size of first and last elements
  - `block::Title` no longer exists
  - The `From` impls for backend types are now replaced with more specific traits
  - `FrameExt` trait for `unstable-widget-ref` feature
  - `List::highlight_symbol` now accepts `Into<Line>` instead of `&str`
  - 'layout::Alignment' is renamed to 'layout::HorizontalAlignment'
  - MSRV is now 1.86.0
  - `Backend` now requires an associated `Error` type and `clear_region` method
  - `TestBackend` now uses `core::convert::Infallible` for error handling instead of `std::io::Error`
  - Disabling `default-features` will now disable layout cache,
    which can have a negative impact on performance
  - `Layout::init_cache` and `Layout::DEFAULT_CACHE_SIZE` are now only available if `layout-cache`
    feature is enabled
  - Disabling `default-features` suppresses the error message if `show_cursor()` fails when dropping
    `Terminal`
  - Support a broader range for `unicode-width` version
  - `Marker` is now non-exhaustive
  - `symbols::braille::BLANK` and `symbols::braille::DOTS` have been removed in favor of an ordered
    array of all Braille characters
- [v0.29.0](#v0290)
  - `Sparkline::data` takes `IntoIterator<Item = SparklineBar>` instead of `&[u64]` and is no longer
    const
  - Removed public fields from `Rect` iterators
  - `Line` now implements `From<Cow<str>`
  - `Table::highlight_style` is now `Table::row_highlight_style`
  - `Tabs::select` now accepts `Into<Option<usize>>`
  - `Color::from_hsl` is now behind the `palette` feature
- [v0.28.0](#v0280)
  - `Backend::size` returns `Size` instead of `Rect`
  - `Backend` trait migrates to `get/set_cursor_position`
  - Ratatui now requires Crossterm 0.28.0
  - `Axis::labels` now accepts `IntoIterator<Into<Line>>`
  - `Layout::init_cache` no longer returns bool and takes a `NonZeroUsize` instead of `usize`
  - `ratatui::terminal` module is now private
  - `ToText` no longer has a lifetime
  - `Frame::size` is deprecated and renamed to `Frame::area`
- [v0.27.0](#v0270)
  - List no clamps the selected index to list
  - Prelude items added / removed
  - 'termion' updated to 4.0
  - `Rect::inner` takes `Margin` directly instead of reference
  - `Buffer::filled` takes `Cell` directly instead of reference
  - `Stylize::bg()` now accepts `Into<Color>`
  - Removed deprecated `List::start_corner`
  - `LineGauge::gauge_style` is deprecated
- [v0.26.0](#v0260)
  - `Flex::Start` is the new default flex mode for `Layout`
  - `patch_style` & `reset_style` now consume and return `Self`
  - Removed deprecated `Block::title_on_bottom`
  - `Line` now has an extra `style` field which applies the style to the entire line
  - `Block` style methods cannot be created in a const context
  - `Tabs::new()` now accepts `IntoIterator<Item: Into<Line<'a>>>`
  - `Table::new` now accepts `IntoIterator<Item: Into<Row<'a>>>`.
- [v0.25.0](#v0250)
  - Removed `Axis::title_style` and `Buffer::set_background`
  - `List::new()` now accepts `IntoIterator<Item = Into<ListItem<'a>>>`
  - `Table::new()` now requires specifying the widths
  - `Table::widths()` now accepts `IntoIterator<Item = AsRef<Constraint>>`
  - Layout::new() now accepts direction and constraint parameters
  - The default `Tabs::highlight_style` is now `Style::new().reversed()`
- [v0.24.0](#v0240)
  - MSRV is now 1.70.0
  - `ScrollbarState`: `position`, `content_length`, and `viewport_content_length` are now `usize`
  - `BorderType`: `line_symbols` is now `border_symbols` and returns `symbols::border::set`
  - `Frame<'a, B: Backend>` is now `Frame<'a>`
  - `Stylize` shorthands for `String` now consume the value and return `Span<'static>`
  - `Spans` is removed
- [v0.23.0](#v0230)
  - `Scrollbar`: `track_symbol` now takes `Option<&str>`
  - `Scrollbar`: symbols moved to `symbols` module
  - MSRV is now 1.67.0
- [v0.22.0](#v0220)
  - `serde` representation of `Borders` and `Modifiers` has changed
- [v0.21.0](#v0210)
  - MSRV is now 1.65.0
  - `terminal::ViewPort` is now an enum
  - `"".as_ref()` must be annotated to implement `Into<Text<'a>>`
  - `Marker::Block` renders as a block char instead of a bar char
- [v0.20.0](#v0200)
  - MSRV is now 1.63.0
  - `List` no longer ignores empty strings

## v0.31.0

### `Buffer::resize` preserves cells at their `(x, y)` coordinates

`Buffer::resize` now preserves cells within `old_area.intersection(new_area)` at their global
`(x, y)` coordinates, initializes newly exposed cells to `Cell::EMPTY`, and discards cells
outside the new area. Multi-width cells (including `CellDiffOption::ForcedWidth`) that are split
across a clipped horizontal edge, along with their covered trailing cells, are reset to
`Cell::EMPTY`. Previously, `Buffer::resize` truncated or extended `self.content` by linear length
and overwrote `self.area` without adjusting cell positions for width or origin changes.

If you only want to shift a buffer's origin while keeping its existing cells at the same
relative positions (with unchanged width and height), update `buffer.area` directly instead of
calling `resize`. If you want an empty buffer for the new area, call `buffer.reset()` after
`resize` or construct `Buffer::empty(area)`.

### `ListState` navigation stays within the rendered item count

Rendering a `List` now records the number of items in its `ListState`. Navigation methods
(`select_next`, `select_previous`, `select_last`, `scroll_down_by`, `scroll_up_by`) stay within
that count, so `selected()` is a valid index into the items that were last rendered. Previously
`select_next` on the last item selected an index past the end until the next render clamped it,
which panicked when used to index the items.

The state only knows the items as of the last render. Selecting the last item and then adding more
items leaves the selection where it was. Apps that follow the end of a growing list (logs, chat)
by calling `select_last` after each push should call `follow_last` instead, which keeps the newest
item selected on each render until another selection change:

```diff
-self.items.push(item);
-self.state.select_last();
+self.state.follow_last(); // once, e.g. when the user presses End
+self.items.push(item);
```

Alternatively, update the count before calling `select_last`:

```diff
 self.items.push(item);
+*self.state.item_count_mut() = Some(self.items.len());
 self.state.select_last();
```

Navigation wraps instead of clamping with `ListState::with_selection_mode(SelectionMode::Wrap)`.
Before the first render the count is unknown unless supplied with `ListState::with_item_count`,
and navigation behaves as before.

### `Flex::SpaceBetween` with a single item now preserves fixed-size constraints

Previously, `Flex::SpaceBetween` stretched a single layout item to fill the full area, even when the
item used a fixed-size constraint such as `Length`, `Max`, `Percentage`, or `Ratio`. A single item
now falls back to start alignment because there is no space to distribute between items.

`Min` and `Fill` constraints still grow to fill the available area. If you relied on the previous
single-item stretching behavior with a fixed-size constraint, use `Flex::Legacy` or switch the item
to a growing constraint such as `Fill` or `Min`.

### `Scrollbar` thumb now reaches the end of the track when the content is fully scrolled

The scrollbar handle (thumb) now reaches the end when the last page is fully visible. With 100 items,
22 visible, and scroll position 78:

```text
Before: <--------------####---->
After:  <------------------####>
```

Set `viewport_content_length` to the number of visible items so the built-in scrolling controls
also stop at the last full page. Leaving it at zero preserves their previous behavior.

### `Backend` adds cursor save and restore methods

`Backend` now provides default `save_cursor_position` and `restore_cursor_position` methods.
Existing backend implementations continue to compile because both methods have default
implementations. However, this may cause method-call ambiguity in the unlikely case that another
trait in scope defines a method with the same name for a backend type. Use fully qualified syntax to
disambiguate such calls.

Backends that can save the cursor without querying terminal input should override both methods and
return `Ok(true)` from `save_cursor_position`. Other backends can use the default implementations,
which select the cursor get-and-set fallback.

### The calendar widget uses `jiff` dates instead of `time` dates

`ratatui-calendar` (and so `ratatui::widgets::calendar`) now uses [`jiff::civil::Date`] instead of
`time::Date`. This affects `Monthly::new`, `DateStyler::get_style`, `CalendarEventStore::add` and
the `HashMap` inside `CalendarEventStore`. `ratatui` no longer depends on `time`.

Build dates with [`jiff::civil::date`][jiff-date-fn] and get today's date with `jiff::ZonedDateTime::now()`:

```diff
- use time::{Date, Month, OffsetDateTime};
+ use jiff::ZonedDateTime;
+ use jiff::civil::date;

- let new_year = Date::from_calendar_date(2026, Month::January, 1)?;
+ let new_year = date(2026, 1, 1);
- let today = OffsetDateTime::now_local()?.date();
+ let today = ZonedDateTime::now().date();
```

If the rest of your app keeps using `time`, convert at the boundary:

```rust
fn to_jiff(date: time::Date) -> jiff::civil::Date {
    let year = i16::try_from(date.year()).expect("year in jiff's range");
    jiff::civil::date(year, u8::from(date.month()) as i8, date.day() as i8)
}
```

`CalendarEventStore::today` now uses the system time zone through jiff. Previously it used `time`'s
local offset, which fails in multithreaded programs on Unix, so `today` could silently fall back to
UTC and mark the wrong day.

[`jiff::civil::Date`]: https://docs.rs/jiff/latest/jiff/civil/struct.Date.html
[jiff-date-fn]: https://docs.rs/jiff/latest/jiff/civil/fn.date.html

### The calendar widget moved from `ratatui-widgets` to the new `ratatui-calendar` crate

The `calendar` module of `ratatui-widgets` (`Monthly`, `DateStyler` and `CalendarEventStore`) has
moved to the new `ratatui-calendar` crate. `ratatui-widgets` no longer has the `calendar` and
`all-widgets` features, its default features are now empty, and it no longer depends on `time`.

If you use the calendar through `ratatui::widgets::calendar`, nothing changes: the
`widget-calendar` feature (enabled by default through `all-widgets`) now pulls in
`ratatui-calendar` and re-exports it at the same path.

If you depend on `ratatui-widgets` directly and use its calendar, add `ratatui-calendar` and update
the imports:

```diff
- use ratatui_widgets::calendar::{CalendarEventStore, Monthly};
+ use ratatui_calendar::{CalendarEventStore, Monthly};
```

Remove `calendar` and `all-widgets` from any `features` list for `ratatui-widgets`.

### `Widget` is implemented for `&Box<W>` and `WidgetRef` for `Box<W>` ([#2883])

[#2883]: https://github.com/ratatui/ratatui/pull/2883

`Widget` is now implemented for `&Box<W>` whenever `&W` implements `Widget`, so boxed widgets can be
rendered directly. If your crate has its own impl for a boxed widget, it now conflicts with this
one:

```rust
impl Widget for &MyWidget { ... }

// error[E0119]: conflicting implementations of trait `Widget` for type `&Box<MyWidget>`
impl Widget for &Box<MyWidget> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        (**self).render(area, buf);
    }
}
```

Remove the `&Box<MyWidget>` impl. The new impl renders the boxed widget the same way. Impls for
boxed trait objects such as `&Box<dyn MyTrait>` are not affected unless `&dyn MyTrait` also
implements `Widget`.

With the `unstable-widget-ref` feature, `WidgetRef` is likewise implemented for `Box<W>`, `Rc<W>`,
and `Arc<W>` whenever `&W` implements `Widget`. Remove any `impl WidgetRef for Box<MyWidget>` in
the same way.

### Removed APIs deprecated in v0.26.x

The following APIs, deprecated since February to May 2024, have been removed:

- `Constraint::apply`. It has no replacement; layout computes sizes from constraints internally.
- `Span::to_left_aligned_line`, `Span::to_centered_line` and `Span::to_right_aligned_line`. Use
  `Span::into_left_aligned_line`, `Span::into_centered_line` and `Span::into_right_aligned_line`
  instead.
- `assert_buffer_eq!`. Use `assert_eq!(&actual, &expected)` instead.

`TestBackend::assert_buffer` now uses `assert_eq!` internally, so its panic message is the standard
``assertion `left == right` failed`` output instead of the `assert_buffer_eq!` message.

### The `scrolling-regions` feature is removed and `insert_before` requires `ScrollByRegion` ([#2121])

[#2121]: https://github.com/ratatui/ratatui/pull/2121

The `scrolling-regions` feature added `scroll_region_up` and `scroll_region_down` to `Backend` only
when it was enabled. Cargo features should only add things, so a crate that enabled the feature
could break another crate in the same build that implemented `Backend`. The feature is removed, and
the two methods move from `Backend` to a new `ScrollByRegion` trait, which has `Backend` as a
supertrait.

`Terminal::insert_before` now always uses scrolling regions, so it no longer clears the viewport
when inserting lines. The implementation that moved the cursor and cleared the viewport is removed,
and `insert_before` is only available when the backend implements `ScrollByRegion`. The built-in
Crossterm, Termina, Termion, Termwiz, and `TestBackend` backends implement it.

Remove `scrolling-regions` from any `features` list for `ratatui`, `ratatui-core`,
`ratatui-crossterm`, `ratatui-termina`, `ratatui-termion`, or `ratatui-termwiz`:

```diff
- ratatui = { version = "0.30", features = ["scrolling-regions"] }
+ ratatui = "0.31"
```

Code that calls `insert_before` through a generic backend needs a `ScrollByRegion` bound instead of
`Backend`. `Backend` is a supertrait, so all other `Terminal` methods remain available:

```diff
- fn run<B: Backend>(terminal: &mut Terminal<B>) -> Result<(), B::Error> {
+ fn run<B: ScrollByRegion>(terminal: &mut Terminal<B>) -> Result<(), B::Error> {
      terminal.insert_before(1, |buf| { /* ... */ })
  }
```

Backends that implemented `scroll_region_up` and `scroll_region_down` behind the feature should move
those methods into an `impl ScrollByRegion` block:

```diff
  impl Backend for MyBackend {
      // ...
-     #[cfg(feature = "scrolling-regions")]
-     fn scroll_region_up(&mut self, region: Range<u16>, amount: u16) -> Result<(), Self::Error> {
-         // ...
-     }
-
-     #[cfg(feature = "scrolling-regions")]
-     fn scroll_region_down(&mut self, region: Range<u16>, amount: u16) -> Result<(), Self::Error> {
-         // ...
-     }
  }
+
+ impl ScrollByRegion for MyBackend {
+     fn scroll_region_up(&mut self, region: Range<u16>, amount: u16) -> Result<(), Self::Error> {
+         // ...
+     }
+
+     fn scroll_region_down(&mut self, region: Range<u16>, amount: u16) -> Result<(), Self::Error> {
+         // ...
+     }
+ }
```

Backends without scrolling regions no longer support `insert_before`. To keep supporting it, they
can implement `ScrollByRegion` by emulating the region scroll, as `TestBackend` does.

### `HighlightSpacing` is split into `ListHighlightSpacing` and `TableHighlightSpacing` ([#2265])

[#2265]: https://github.com/ratatui/ratatui/pull/2265

`List` and `Table` used to share one `HighlightSpacing` enum, defined in the table module. Each
widget now has its own type so the two can evolve independently. `List::highlight_spacing` takes a
`ListHighlightSpacing` and `Table::highlight_spacing` takes a `TableHighlightSpacing`. The variants
are unchanged.

```diff
- use ratatui::widgets::{HighlightSpacing, List, Table};
+ use ratatui::widgets::{List, ListHighlightSpacing, Table, TableHighlightSpacing};

- let list = List::new(items).highlight_spacing(HighlightSpacing::Always);
+ let list = List::new(items).highlight_spacing(ListHighlightSpacing::Always);
- let table = Table::new(rows, widths).highlight_spacing(HighlightSpacing::Always);
+ let table = Table::new(rows, widths).highlight_spacing(TableHighlightSpacing::Always);
```

`HighlightSpacing` has been removed. Replace it with `ListHighlightSpacing` where it is passed to a
`List` and with `TableHighlightSpacing` where it is passed to a `Table`.

### `Paragraph::scroll` now accepts `(usize, usize)` instead of `(u16, u16)` ([#2803])

[#2803]: https://github.com/ratatui/ratatui/pull/2803

Offsets were limited to `u16`, so content beyond 65,535 lines or columns could not be reached. The
order is still `(y, x)`, and literals such as `.scroll((0, 0))` still compile.

If you convert a `usize` to `u16`, pass the `usize` directly. Otherwise, store the offset as a
`usize` or convert it with `.into()`. Change stored or returned `(u16, u16)` tuples to
`(usize, usize)`.

```diff
- paragraph.scroll((offset as u16, 0)) // offset: usize
- paragraph.scroll((u16::try_from(offset).unwrap_or(u16::MAX), 0))
+ paragraph.scroll((offset, 0))

- paragraph.scroll((app.scroll, 0)) // app.scroll: u16
+ paragraph.scroll((app.scroll.into(), 0))
```

For signed offsets, use `usize::try_from(offset).unwrap_or(0)`. Casting a negative value with
`as usize` gives a very large offset. Integer variables without an explicit type are now inferred as
`usize`, so a type error may appear away from the `scroll` call.

### `Layout::try_areas` and `Rect::try_layout` return `LayoutError`

These methods returned `TryFromSliceError` for the wrong number of rects, and panicked if the solver
failed. They now return `LayoutError` for both. Code that names the error type needs to change:

```diff
-fn areas(area: Rect) -> Result<[Rect; 2], TryFromSliceError> {
+fn areas(area: Rect) -> Result<[Rect; 2], LayoutError> {
     Layout::vertical([Length(1), Fill(1)]).try_areas(area)
 }
```

## [v0.30.1](https://github.com/ratatui/ratatui/releases/tag/ratatui-v0.30.1)

### MSRV is now 1.88.0

The minimum supported Rust version (MSRV) is now 1.88.0.

### Adding `AsRef` impls for widgets may affect type inference ([#2297])

[#2297]: https://github.com/ratatui/ratatui/pull/2297

Adding `AsRef<Self>` for built-in widgets can change type inference outcomes in rare cases where
`AsRef` is part of a trait bound, and can also conflict with downstream blanket or manual `AsRef`
impls for widget types. If you hit new ambiguity errors, add explicit type annotations or specify
the concrete widget type to guide inference, and remove any redundant `AsRef` impls.

## [v0.30.0](https://github.com/ratatui/ratatui/releases/tag/ratatui-v0.30.0)

### `Marker` is now non-exhaustive ([#2236])

[#2236]: https://github.com/ratatui/ratatui/pull/2236

The `Marker` enum is now marked as `#[non_exhaustive]`, if you were matching on `Marker` exhaustively,
you will need to add a wildcard arm:

```diff
  match marker {
      Marker::Dot => { /* ... */ }
      Marker::Block => { /* ... */ }
      Marker::Bar => { /* ... */ }
      Marker::Braille => { /* ... */ }
      Marker::HalfBlock => { /* ... */ }
+     _ => { /* ... */ }
  }
```

### `Flex::SpaceAround` now mirrors flexbox: space between items is twice the size of the outer gaps ([#1952])

[#1952]: https://github.com/ratatui/ratatui/pull/1952

The old `Flex::SpaceAround` behavior has been changed to distribute space evenly around each
element, with the middle spacers being twice the size of the first and last one. The old
behavior can be achieved by using `Flex::SpaceEvenly` instead.

```diff
- let rects = Layout::horizontal([Length(1), Length(2)]).flex(Flex::SpaceAround).split(area);
+ let rects = Layout::horizontal([Length(1), Length(2)]).flex(Flex::SpaceEvenly).split(area);
```

### `block::Title` no longer exists ([#1926])

[#1926]: https://github.com/ratatui/ratatui/pull/1926

The title alignment is better expressed in the `Line` as this fits more coherently with the rest of
the library.

- `widgets::block` is no longer exported
- `widgets::block::Title` no longer exists
- `widgets::block::Position` is now `widgets::TitlePosition`
- `Block::title()` now accepts `Into::<Line>` instead of `Into<Title>`
- `BlockExt` is now exported at widgets::`BlockExt` instead of `widgets::block::BlockExt`

```diff
- use ratatui::widgets::{Block, block::{Title, Position}};
+ use ratatui::widgets::{Block, TitlePosition};

let block = Block::default()
-    .title(Title::from("Hello"))
-    .title(Title::from("Hello").position(Position::Bottom).alignment(Alignment::Center))
-    .title_position(Position::Bottom);
+    .title(Line::from("Hello"))
+    .title_bottom(Line::from("Hello").centered());
+    .title_position(TitlePosition::Bottom);

- use ratatui::widgets::block::BlockExt;
+ use ratatui::widgets::BlockExt;

struct MyWidget {
    block: Option<Block>,
}

impl Widget for &MyWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        self.block.as_ref().render(area, buf);
        let area = self.block.inner_if_some();
        // ...
    }
}
```

### `Style` no longer implements `Styled` ([#1572])

[#1572]: https://github.com/ratatui/ratatui/pull/1572

Any calls to methods implemented by the blanket implementation of `Stylize` are now defined directly
on `Style`. Remove the `Stylize` import if it is no longer used by your code.

```diff
- use ratatui::style::Stylize;

let style = Style::new().red();
```

The `reset()` method does not have a direct replacement, as it clashes with the existing `reset()`
method. Use the `Style::reset()` method instead.

```diff
- some_style.reset();
+ Style::reset();
```

### Disabling `default-features` suppresses the error message if `show_cursor()` fails when dropping `Terminal` ([#1794])

[#1794]: https://github.com/ratatui/ratatui/pull/1794

Since disabling `default-features` disables `std`, printing to stderr is not possible. It is
recommended to re-enable `std` when not using Ratatui in `no_std` environment.

### `Layout::init_cache` and `Layout::DEFAULT_CACHE_SIZE` are now only available if `layout-cache` feature is enabled ([#1795])

[#1795]: https://github.com/ratatui/ratatui/pull/1795

Previously, `Layout::init_cache` and `Layout::DEFAULT_CACHE_SIZE` were available independently of
enabled feature flags.

### Disabling `default-features` will now disable layout cache, which can have a negative impact on performance ([#1795])

Layout cache is now opt-in in `ratatui-core` and enabled by default in `ratatui`. If app doesn't
make use of `no_std`-compatibility, and disables `default-feature`, it is recommended to explicitly
re-enable layout cache. Not doing so may impact performance.

```diff
- ratatui = { version = "0.29.0", default-features = false }
+ ratatui = { version = "0.30.0", default-features = false, features = ["layout-cache"] }
```

### `TestBackend` now uses `core::convert::Infallible` for error handling instead of `std::io::Error` ([#1823])

[#1823]: https://github.com/ratatui/ratatui/pull/1823

Since `TestBackend` never fails, it now uses `Infallible` as associated `Error`. This may require
changes in test cases that use `TestBackend`.

### `Backend` now requires an associated `Error` type and `clear_region` method ([#1778])

[#1778]: https://github.com/ratatui/ratatui/pull/1778

Custom `Backend` implementations must now define an associated `Error` type for method `Result`s
and implement the `clear_region` method, which no longer has a default implementation.

This change was made to provide greater flexibility for custom backends, particularly to remove the
explicit dependency on `std::io` for backends that want to support `no_std` targets.

If your app or library uses the `Backend` trait directly - for example, by providing a generic
implementation for many backends - you may need to update the referenced error type.

```diff
- fn run<B: Backend>(mut terminal: Terminal<B>) -> io::Result<()> {
+ fn run<B: Backend>(mut terminal: Terminal<B>) -> Result<(), B::Error> {
```

Alternatively, you can explicitly require the associated error to be `std::io::Error`. This approach
may require fewer changes in user code but is generally not recommended, as it limits compatibility
with third-party backends. Additionally, the error type used by built-in backends may or may not
change in the future, making this approach less future-proof compared to the previous one.

```diff
- fn run<B: Backend>(mut terminal: Terminal<B>) -> io::Result<()> {
+ fn run<B: Backend<Error = io::Error>>(mut terminal: Terminal<B>) -> io::Result<()> {
```

If your application uses a concrete backend implementation, prefer specifying it explicitly
instead.

```diff
- fn run<B: Backend>(mut terminal: Terminal<B>) -> io::Result<()> {
+ fn run(mut terminal: DefaultTerminal) -> io::Result<()> {
```

### MSRV is now 1.86.0 ([#2230])

[#2230]: https://github.com/ratatui/ratatui/pull/2230

The minimum supported Rust version (MSRV) is now 1.86.0.

### `layout::Alignment` is renamed to `layout::HorizontalAlignment` ([#1735])

[#1735]: https://github.com/ratatui/ratatui/pull/1735

The `Alignment` enum has been renamed to `HorizontalAlignment` to better reflect its purpose. A type
alias has been added to maintain backwards compatibility, however there are some cases where type
aliases are not enough to maintain backwards compatibility. E.g. when using glob imports to import
all the enum variants.

We don't expect to remove or deprecate the type alias in the near future, but it is recommended to
update your imports to use the new name.

```diff
- use ratatui::layout::Alignment;
+ use ratatui::layout::HorizontalAlignment;

- use Alignment::*;
+ use HorizontalAlignment::*;
```

### `List::highlight_symbol` accepts `Into<Line>` ([#1595])

[#1595]: https://github.com/ratatui/ratatui/pull/1595

Previously `List::highlight_symbol` accepted `&str`. Any code that uses conversion methods will need
to be rewritten. Since `Into::into` is not const, this function cannot be called in const context.

### `FrameExt` trait for `unstable-widget-ref` feature ([#1530])

[#1530]: https://github.com/ratatui/ratatui/pull/1530

To call `Frame::render_widget_ref()` or `Frame::render_stateful_widget_ref()` you now need to:

1. Import the `FrameExt` trait from `ratatui::widgets`.
2. Enable the `unstable-widget-ref` feature.

For example:

```rust
use ratatui::{
    layout::Rect,
    widgets::{Block, FrameExt},
};

let block = Block::new();
let area = Rect::new(0, 0, 5, 5);
frame.render_widget_ref(&block, area);
```

### `WidgetRef` no longer has a blanket implementation of Widget

Previously there was a blanket implementation of Widget for WidgetRef. This has been reversed to
instead be a blanket implementation of WidgetRef for all &W where W: Widget. Any widgets that
previously implemented WidgetRef directly should now instead implement Widget for a reference to the
type.

```diff
-impl WidgetRef for Foo {
-    fn render_ref(&self, area: Rect, buf: &mut Buffer)
+impl Widget for &Foo {
+    fn render(self, area: Rect, buf: &mut Buffer)
}
```

### The `From` impls for backend types are now replaced with more specific traits [#1464]

[#1464]: https://github.com/ratatui/ratatui/pull/1464

Crossterm gains `ratatui::backend::crossterm::{FromCrossterm, IntoCrossterm}`
Termwiz gains `ratatui::backend::termwiz::{FromTermwiz, IntoTermwiz}`

This is necessary in order to avoid the orphan rule when implementing `From` for crossterm types
once the crossterm types are moved to a separate crate.

```diff
+ use ratatui::backend::crossterm::{FromCrossterm, IntoCrossterm};

let crossterm_color = crossterm::style::Color::Black;
- let ratatui_color = crossterm_color.into();
- let ratatui_color = ratatui::style::Color::from(crossterm_color);
+ let ratatui_color = ratatui::style::Color::from_crossterm(crossterm_color);
- let crossterm_color = ratatui_color.into();
- let crossterm_color = crossterm::style::Color::from(ratatui_color);
+ let crossterm_color = ratatui_color.into_crossterm();

let crossterm_attribute = crossterm::style::types::Attribute::Bold;
- let ratatui_modifier = crossterm_attribute.into();
- let ratatui_modifier = ratatui::style::Modifier::from(crossterm_attribute);
+ let ratatui_modifier = ratatui::style::Modifier::from_crossterm(crossterm_attribute);
- let crossterm_attribute = ratatui_modifier.into();
- let crossterm_attribute = crossterm::style::types::Attribute::from(ratatui_modifier);
+ let crossterm_attribute = ratatui_modifier.into_crossterm();
```

Similar conversions for `ContentStyle` -> `Style` and `Attributes` -> `Modifier` exist for
Crossterm and the various Termion and Termwiz types as well.

### `Bar::label()` and `BarGroup::label()` now accepts `Into<Line<'a>>`. ([#1471])

[#1471]: https://github.com/ratatui/ratatui/pull/1471

Previously `Bar::label()` and `BarGroup::label()` accepted `Line<'a>`, but they now accepts `Into<Line<'a>>`.

for `Bar::label()`:

```diff
- Bar::default().label("foo".into());
+ Bar::default().label("foo");
```

for `BarGroup::label()`:

```diff
- BarGroup::default().label("bar".into());
+ BarGroup::default().label("bar");
```

### `Bar::text_value` now accepts `Into<String>` ([#1471])

Previously `Bar::text_value` accepted `String`, but now it accepts `Into<String>`.

for `Bar::text_value()`:

```diff
- Bar::default().text_value("foobar".into());
+ Bar::default().text_value("foobar");
```

### `termwiz` is upgraded to 0.23.0 ([#1682])

[#1682]: https://github.com/ratatui/ratatui/pull/1682

The `termwiz` backend is upgraded from 0.22.0 to 0.23.0.

This release has a few fixes for hyperlinks and input handling, plus some dependency updates.
See the [commits](https://github.com/wezterm/wezterm/commits/main/termwiz) for more details.

### Support a broader range for `unicode-width` version ([#1999])

[#1999]: https://github.com/ratatui/ratatui/pull/1999

Ratatui's dependency on `unicode-width`, previously pinned to 0.2.0, has
expanded to allow version 0.2.1. This comes with 2 behavior changes described in
[unicode-width#61] and [unicode-width#74].

[unicode-width#61]: https://github.com/unicode-rs/unicode-width/pull/61
[unicode-width#74]: https://github.com/unicode-rs/unicode-width/pull/74

## [v0.29.0](https://github.com/ratatui/ratatui/releases/tag/v0.29.0)

### `Sparkline::data` takes `IntoIterator<Item = SparklineBar>` instead of `&[u64]` and is no longer const ([#1326])

[#1326]: https://github.com/ratatui/ratatui/pull/1326

The `Sparkline::data` method has been modified to accept `IntoIterator<Item = SparklineBar>`
instead of `&[u64]`.

`SparklineBar` is a struct that contains an `Option<u64>` value, which represents an possible
_absent_ value, as distinct from a `0` value. This change allows the `Sparkline` to style
data points differently, depending on whether they are present or absent.

`SparklineBar` also contains an `Option<Style>` that will be used to apply a style the bar in
addition to any other styling applied to the `Sparkline`.

Several `From` implementations have been added to `SparklineBar` to support existing callers who
provide `&[u64]` and other types that can be converted to `SparklineBar`, such as `Option<u64>`.

If you encounter any type inference issues, you may need to provide an explicit type for the data
passed to `Sparkline::data`. For example, if you are passing a single value, you may need to use
`into()` to convert it to form that can be used as a `SparklineBar`:

```diff
let value = 1u8;
- Sparkline::default().data(&[value.into()]);
+ Sparkline::default().data(&[u64::from(value)]);
```

As a consequence of this change, the `data` method is no longer a `const fn`.

### `Color::from_hsl` is now behind the `palette` feature and accepts `palette::Hsl` ([#1418])

[#1418]: https://github.com/ratatui/ratatui/pull/1418

Previously `Color::from_hsl` accepted components as individual f64 parameters. It now accepts a
single `palette::Hsl` value and is gated behind a `palette` feature flag.

```diff
- Color::from_hsl(360.0, 100.0, 100.0)
+ Color::from_hsl(Hsl::new(360.0, 100.0, 100.0))
```

### Removed public fields from `Rect` iterators ([#1358], [#1424])

[#1358]: https://github.com/ratatui/ratatui/pull/1358
[#1424]: https://github.com/ratatui/ratatui/pull/1424

The `pub` modifier has been removed from fields on the `Columns`,`Rows`, and `Positions` iterators.
These fields were not intended to be public and should not have been accessed directly.

### `Rect::area()` now returns u32 instead of u16 ([#1378])

[#1378]: https://github.com/ratatui/ratatui/pull/1378

This is likely to impact anything which relies on `Rect::area` maxing out at u16::MAX. It can now
return up to u16::MAX \* u16::MAX (2^32 - 2^17 + 1).

### `Line` now implements `From<Cow<str>` ([#1373])

[#1373]: https://github.com/ratatui/ratatui/pull/1373

As this adds an extra conversion, ambiguous inferred expressions may no longer compile.

```rust
// given:
struct Foo { ... }
impl From<Foo> for String { ... }
impl From<Foo> for Cow<str> { ... }

let foo = Foo { ... };
let line = Line::from(foo); // now fails due to now ambiguous inferred type
// replace with e.g.
let line = Line::from(String::from(foo));
```

### `Tabs::select()` now accepts `Into<Option<usize>>` ([#1413])

[#1413]: https://github.com/ratatui/ratatui/pull/1413

Previously `Tabs::select()` accepted `usize`, but it now accepts `Into<Option<usize>>`. This breaks
any code already using parameter type inference:

```diff
let selected = 1u8;
- let tabs = Tabs::new(["A", "B"]).select(selected.into())
+ let tabs = Tabs::new(["A", "B"]).select(selected as usize)
```

### `Table::highlight_style` is now `Table::row_highlight_style` ([#1331])

[#1331]: https://github.com/ratatui/ratatui/pull/1331

The `Table::highlight_style` is now deprecated in favor of `Table::row_highlight_style`.

Also, the serialized output of the `TableState` will now include the "selected_column" field.
Software that manually parse the serialized the output (with anything other than the `Serialize`
implementation on `TableState`) may have to be refactored if the "selected_column" field is not
accounted for. This does not affect users who rely on the `Deserialize`, or `Serialize`
implementation on the state.

## [v0.28.0](https://github.com/ratatui/ratatui/releases/tag/v0.28.0)

### `Backend::size` returns `Size` instead of `Rect` ([#1254])

[#1254]: https://github.com/ratatui/ratatui/pull/1254

The `Backend::size` method returns a `Size` instead of a `Rect`.
There is no need for the position here as it was always 0,0.

### `Backend` trait migrates to `get/set_cursor_position` ([#1284])

[#1284]: https://github.com/ratatui/ratatui/pull/1284

If you just use the types implementing the `Backend` trait, you will see deprecation hints but
nothing is a breaking change for you.

If you implement the Backend trait yourself, you need to update the implementation and add the
`get/set_cursor_position` method. You can remove the `get/set_cursor` methods as they are deprecated
and a default implementation for them exists.

### Ratatui now requires Crossterm 0.28.0 ([#1278])

[#1278]: https://github.com/ratatui/ratatui/pull/1278

Crossterm is updated to version 0.28.0, which is a semver incompatible version with the previous
version (0.27.0). Ratatui re-exports the version of crossterm that it is compatible with under
`ratatui::crossterm`, which can be used to avoid incompatible versions in your dependency list.

### `Axis::labels()` now accepts `IntoIterator<Into<Line>>` ([#1273] and [#1283])

[#1273]: https://github.com/ratatui/ratatui/pull/1173
[#1283]: https://github.com/ratatui/ratatui/pull/1283

Previously Axis::labels accepted `Vec<Span>`. Any code that uses conversion methods that infer the
type will need to be rewritten as the compiler cannot infer the correct type.

```diff
- Axis::default().labels(vec!["a".into(), "b".into()])
+ Axis::default().labels(["a", "b"])
```

### `Layout::init_cache` no longer returns bool and takes a `NonZeroUsize` instead of `usize` ([#1245])

[#1245]: https://github.com/ratatui/ratatui/pull/1245

```diff
- let is_initialized = Layout::init_cache(100);
+ Layout::init_cache(NonZeroUsize::new(100).unwrap());
```

### `ratatui::terminal` module is now private ([#1160])

[#1160]: https://github.com/ratatui/ratatui/pull/1160

The `terminal` module is now private and can not be used directly. The types under this module are
exported from the root of the crate. This reduces clashes with other modules in the backends that
are also named terminal, and confusion about module exports for newer Rust users.

```diff
- use ratatui::terminal::{CompletedFrame, Frame, Terminal, TerminalOptions, ViewPort};
+ use ratatui::{CompletedFrame, Frame, Terminal, TerminalOptions, ViewPort};
```

### `ToText` no longer has a lifetime ([#1234])

[#1234]: https://github.com/ratatui/ratatui/pull/1234

This change simplifies the trait and makes it easier to implement.

### `Frame::size` is deprecated and renamed to `Frame::area` ([#1293])

[#1293]: https://github.com/ratatui/ratatui/pull/1293

`Frame::size` is renamed to `Frame::area` as it's the more correct name.

## [v0.27.0](https://github.com/ratatui/ratatui/releases/tag/v0.27.0)

### List no clamps the selected index to list ([#1159])

[#1159]: https://github.com/ratatui/ratatui/pull/1159

The `List` widget now clamps the selected index to the bounds of the list when navigating with
`first`, `last`, `previous`, and `next`, as well as when setting the index directly with `select`.

Previously selecting an index past the end of the list would show treat the list as having a
selection which was not visible. Now the last item in the list will be selected instead.

### Prelude items added / removed ([#1149])

The following items have been removed from the prelude:

- `style::Styled` - this trait is useful for widgets that want to
  support the Stylize trait, but it adds complexity as widgets have two
  `style` methods and a `set_style` method.
- `symbols::Marker` - this item is used by code that needs to draw to
  the `Canvas` widget, but it's not a common item that would be used by
  most users of the library.
- `terminal::{CompletedFrame, TerminalOptions, Viewport}` - these items
  are rarely used by code that needs to interact with the terminal, and
  they're generally only ever used once in any app.

The following items have been added to the prelude:

- `layout::{Position, Size}` - these items are used by code that needs
  to interact with the layout system. These are newer items that were
  added in the last few releases, which should be used more liberally.
  This may cause conflicts for types defined elsewhere with a similar
  name.

To update your app:

```diff
// if your app uses Styled::style() or Styled::set_style():
-use ratatui::prelude::*;
+use ratatui::{prelude::*, style::Styled};

// if your app uses symbols::Marker:
-use ratatui::prelude::*;
+use ratatui::{prelude::*, symbols::Marker}

// if your app uses terminal::{CompletedFrame, TerminalOptions, Viewport}
-use ratatui::prelude::*;
+use ratatui::{prelude::*, terminal::{CompletedFrame, TerminalOptions, Viewport}};

// to disambiguate existing types named Position or Size:
- use some_crate::{Position, Size};
- let size: Size = ...;
- let position: Position = ...;
+ let size: some_crate::Size = ...;
+ let position: some_crate::Position = ...;
```

### Termion is updated to 4.0 [#1106]

Changelog: <https://gitlab.redox-os.org/redox-os/termion/-/blob/master/CHANGELOG.md>

A change is only necessary if you were matching on all variants of the `MouseEvent` enum without a
wildcard. In this case, you need to either handle the two new variants, `MouseLeft` and
`MouseRight`, or add a wildcard.

[#1106]: https://github.com/ratatui/ratatui/pull/1106

### `Rect::inner` takes `Margin` directly instead of reference ([#1008])

[#1008]: https://github.com/ratatui/ratatui/pull/1008

`Margin` needs to be passed without reference now.

```diff
-let area = area.inner(&Margin {
+let area = area.inner(Margin {
     vertical: 0,
     horizontal: 2,
 });
```

### `Buffer::filled` takes `Cell` directly instead of reference ([#1148])

[#1148]: https://github.com/ratatui/ratatui/pull/1148

`Buffer::filled` moves the `Cell` instead of taking a reference.

```diff
-Buffer::filled(area, &Cell::new("X"));
+Buffer::filled(area, Cell::new("X"));
```

### `Stylize::bg()` now accepts `Into<Color>` ([#1103])

[#1103]: https://github.com/ratatui/ratatui/pull/1103

Previously, `Stylize::bg()` accepted `Color` but now accepts `Into<Color>`. This allows more
flexible types from calling scopes, though it can break some type inference in the calling scope.

### Remove deprecated `List::start_corner` and `layout::Corner` ([#759])

[#759]: https://github.com/ratatui/ratatui/pull/759

`List::start_corner` was deprecated in v0.25. Use `List::direction` and `ListDirection` instead.

```diff
- list.start_corner(Corner::TopLeft);
- list.start_corner(Corner::TopRight);
// This is not an error, BottomRight rendered top to bottom previously
- list.start_corner(Corner::BottomRight);
// all becomes
+ list.direction(ListDirection::TopToBottom);
```

```diff
- list.start_corner(Corner::BottomLeft);
// becomes
+ list.direction(ListDirection::BottomToTop);
```

`layout::Corner` was removed entirely.

### `LineGauge::gauge_style` is deprecated ([#565])

[#565]: https://github.com/ratatui/ratatui/pull/565

`LineGauge::gauge_style` is deprecated and replaced with `LineGauge::filled_style` and `LineGauge::unfilled_style`:

```diff
let gauge = LineGauge::default()
- .gauge_style(Style::default().fg(Color::Red).bg(Color::Blue)
+ .filled_style(Style::default().fg(Color::Green))
+ .unfilled_style(Style::default().fg(Color::White));
```

## [v0.26.0](https://github.com/ratatui/ratatui/releases/tag/v0.26.0)

### `Flex::Start` is the new default flex mode for `Layout` ([#881])

[#881]: https://github.com/ratatui/ratatui/pull/881

Previously, constraints would stretch to fill all available space, violating constraints if
necessary.

With v0.26.0, `Flex` modes are introduced, and the default is `Flex::Start`, which will align
areas associated with constraints to be beginning of the area. With v0.26.0, additionally,
`Min` constraints grow to fill excess space. These changes will allow users to build layouts
more easily.

With v0.26.0, users will most likely not need to change what constraints they use to create
existing layouts with `Flex::Start`. However, to get old behavior, use `Flex::Legacy`.

```diff
- let rects = Layout::horizontal([Length(1), Length(2)]).split(area);
// becomes
+ let rects = Layout::horizontal([Length(1), Length(2)]).flex(Flex::Legacy).split(area);
```

### `Table::new()` now accepts `IntoIterator<Item: Into<Row<'a>>>` ([#774])

[#774]: https://github.com/ratatui/ratatui/pull/774

Previously, `Table::new()` accepted `IntoIterator<Item=Row<'a>>`. The argument change to
`IntoIterator<Item: Into<Row<'a>>>`, This allows more flexible types from calling scopes, though it
can some break type inference in the calling scope for empty containers.

This can be resolved either by providing an explicit type (e.g. `Vec::<Row>::new()`), or by using
`Table::default()`.

```diff
- let table = Table::new(vec![], widths);
// becomes
+ let table = Table::default().widths(widths);
```

### `Tabs::new()` now accepts `IntoIterator<Item: Into<Line<'a>>>` ([#776])

[#776]: https://github.com/ratatui/ratatui/pull/776

Previously, `Tabs::new()` accepted `Vec<T>` where `T: Into<Line<'a>>`. This allows more flexible
types from calling scopes, though it can break some type inference in the calling scope.

This typically occurs when collecting an iterator prior to calling `Tabs::new`, and can be resolved
by removing the call to `.collect()`.

```diff
- let tabs = Tabs::new((0.3).map(|i| format!("{i}")).collect());
// becomes
+ let tabs = Tabs::new((0.3).map(|i| format!("{i}")));
```

### Table::default() now sets segment_size to None and column_spacing to ([#751])

[#751]: https://github.com/ratatui/ratatui/pull/751

The default() implementation of Table now sets the column_spacing field to 1 and the segment_size
field to `SegmentSize::None`. This will affect the rendering of a small amount of apps.

To use the previous default values, call `table.segment_size(Default::default())` and
`table.column_spacing(0)`.

### `patch_style` & `reset_style` now consumes and returns `Self` ([#754])

[#754]: https://github.com/ratatui/ratatui/pull/754

Previously, `patch_style` and `reset_style` in `Text`, `Line` and `Span` were using a mutable
reference to `Self`. To be more consistent with the rest of `ratatui`, which is using fluent
setters, these now take ownership of `Self` and return it.

The following example shows how to migrate for `Line`, but the same applies for `Text` and `Span`.

```diff
- let mut line = Line::from("foobar");
- line.patch_style(style);
// becomes
+ let line = Line::new("foobar").patch_style(style);
```

### Remove deprecated `Block::title_on_bottom` ([#757])

`Block::title_on_bottom` was deprecated in v0.22. Use `Block::title` and `Title::position` instead.

```diff
- block.title("foobar").title_on_bottom();
+ block.title(Title::from("foobar").position(Position::Bottom));
```

### `Block` style methods cannot be used in a const context ([#720])

[#720]: https://github.com/ratatui/ratatui/pull/720

Previously the `style()`, `border_style()` and `title_style()` methods could be used to create a
`Block` in a constant context. These now accept `Into<Style>` instead of `Style`. These methods no
longer can be called from a constant context.

### `Line` now has a `style` field that applies to the entire line ([#708])

[#708]: https://github.com/ratatui/ratatui/pull/708

Previously the style of a `Line` was stored in the `Span`s that make up the line. Now the `Line`
itself has a `style` field, which can be set with the `Line::styled` method. Any code that creates
`Line`s using the struct initializer instead of constructors will fail to compile due to the added
field. This can be easily fixed by adding `..Default::default()` to the field list or by using a
constructor method (`Line::styled()`, `Line::raw()`) or conversion method (`Line::from()`).

Each `Span` contained within the line will no longer have the style that is applied to the line in
the `Span::style` field.

```diff
  let line = Line {
      spans: vec!["".into()],
      alignment: Alignment::Left,
+     ..Default::default()
  };

  // or

  let line = Line::raw(vec!["".into()])
      .alignment(Alignment::Left);
```

## [v0.25.0](https://github.com/ratatui/ratatui/releases/tag/v0.25.0)

### Removed `Axis::title_style` and `Buffer::set_background` ([#691])

[#691]: https://github.com/ratatui/ratatui/pull/691

These items were deprecated since 0.10.

- You should use styling capabilities of [`text::Line`] given as argument of [`Axis::title`]
  instead of `Axis::title_style`
- You should use styling capabilities of [`Buffer::set_style`] instead of `Buffer::set_background`

[`text::Line`]: https://docs.rs/ratatui/latest/ratatui/text/struct.Line.html
[`Axis::title`]: https://docs.rs/ratatui/latest/ratatui/widgets/struct.Axis.html#method.title
[`Buffer::set_style`]: https://docs.rs/ratatui/latest/ratatui/buffer/struct.Buffer.html#method.set_style

### `List::new()` now accepts `IntoIterator<Item = Into<ListItem<'a>>>` ([#672])

[#672]: https://github.com/ratatui/ratatui/pull/672

Previously `List::new()` took `Into<Vec<ListItem<'a>>>`. This change will throw a compilation
error for `IntoIterator`s with an indeterminate item (e.g. empty vecs).

E.g.

```diff
- let list = List::new(vec![]);
// becomes
+ let list = List::default();
```

### The default `Tabs::highlight_style` is now `Style::new().reversed()` ([#635])

[#635]: https://github.com/ratatui/ratatui/pull/635

Previously the default highlight style for tabs was `Style::default()`, which meant that a `Tabs`
widget in the default configuration would not show any indication of the selected tab.

### The default `Tabs::highlight_style` is now `Style::new().reversed()` ([#635])

Previously the default highlight style for tabs was `Style::default()`, which meant that a `Tabs`
widget in the default configuration would not show any indication of the selected tab.

### `Table::new()` now requires specifying the widths of the columns ([#664])

[#664]: https://github.com/ratatui/ratatui/pull/664

Previously `Table`s could be constructed without `widths`. In almost all cases this is an error.
A new `widths` parameter is now mandatory on `Table::new()`. Existing code of the form:

```diff
- Table::new(rows).widths(widths)
```

Should be updated to:

```diff
+ Table::new(rows, widths)
```

For ease of automated replacement in cases where the amount of code broken by this change is large
or complex, it may be convenient to replace `Table::new` with `Table::default().rows`.

```diff
- Table::new(rows).block(block).widths(widths);
// becomes
+ Table::default().rows(rows).widths(widths)
```

### `Table::widths()` now accepts `IntoIterator<Item = AsRef<Constraint>>` ([#663])

[#663]: https://github.com/ratatui/ratatui/pull/663

Previously `Table::widths()` took a slice (`&'a [Constraint]`). This change will introduce clippy
`needless_borrow` warnings for places where slices are passed to this method. To fix these, remove
the `&`.

E.g.

```diff
- let table = Table::new(rows).widths(&[Constraint::Length(1)]);
// becomes
+ let table = Table::new(rows, [Constraint::Length(1)]);
```

### Layout::new() now accepts direction and constraint parameters ([#557])

[#557]: https://github.com/ratatui/ratatui/pull/557

Previously layout new took no parameters. Existing code should either use `Layout::default()` or
the new constructor.

```rust
let layout = layout::new()
  .direction(Direction::Vertical)
  .constraints([Constraint::Min(1), Constraint::Max(2)]);
// becomes either
let layout = layout::default()
  .direction(Direction::Vertical)
  .constraints([Constraint::Min(1), Constraint::Max(2)]);
// or
let layout = layout::new(Direction::Vertical, [Constraint::Min(1), Constraint::Max(2)]);
```

## [v0.24.0](https://github.com/ratatui/ratatui/releases/tag/v0.24.0)

### `ScrollbarState` field type changed from `u16` to `usize` ([#456])

[#456]: https://github.com/ratatui/ratatui/pull/456

In order to support larger content lengths, the `position`, `content_length` and
`viewport_content_length` methods on `ScrollbarState` now take `usize` instead of `u16`

### `BorderType::line_symbols` renamed to `border_symbols` ([#529])

[#529]: https://github.com/ratatui/ratatui/issues/529

Applications can now set custom borders on a `Block` by calling `border_set()`. The
`BorderType::line_symbols()` is renamed to `border_symbols()` and now returns a new struct
`symbols::border::Set`. E.g.:

```diff
- let line_set: symbols::line::Set = BorderType::line_symbols(BorderType::Plain);
// becomes
+ let border_set: symbols::border::Set = BorderType::border_symbols(BorderType::Plain);
```

### Generic `Backend` parameter removed from `Frame` ([#530])

[#530]: https://github.com/ratatui/ratatui/issues/530

`Frame` is no longer generic over Backend. Code that accepted `Frame<Backend>` will now need to
accept `Frame`. To migrate existing code, remove any generic parameters from code that uses an
instance of a Frame. E.g.:

```diff
- fn ui<B: Backend>(frame: &mut Frame<B>) { ... }
// becomes
+ fn ui(frame: Frame) { ... }
```

### `Stylize` shorthands now consume rather than borrow `String` ([#466])

[#466]: https://github.com/ratatui/ratatui/issues/466

In order to support using `Stylize` shorthands (e.g. `"foo".red()`) on temporary `String` values, a
new implementation of `Stylize` was added that returns a `Span<'static>`. This causes the value to
be consumed rather than borrowed. Existing code that expects to use the string after a call will no
longer compile. E.g.

```diff
- let s = String::new("foo");
- let span1 = s.red();
- let span2 = s.blue(); // will no longer compile as s is consumed by the previous line
// becomes
+ let span1 = s.clone().red();
+ let span2 = s.blue();
```

### Deprecated `Spans` type removed (replaced with `Line`) ([#426])

[#426]: https://github.com/ratatui/ratatui/issues/426

`Spans` was replaced with `Line` in 0.21.0. `Buffer::set_spans` was replaced with
`Buffer::set_line`.

```diff
- let spans = Spans::from(some_string_str_span_or_vec_span);
- buffer.set_spans(0, 0, spans, 10);
// becomes
+ let line - Line::from(some_string_str_span_or_vec_span);
+ buffer.set_line(0, 0, line, 10);
```

## [v0.23.0](https://github.com/ratatui/ratatui/releases/tag/v0.23.0)

### `Scrollbar::track_symbol()` now takes an `Option<&str>` instead of `&str` ([#360])

[#360]: https://github.com/ratatui/ratatui/issues/360

The track symbol of `Scrollbar` is now optional, this method now takes an optional value.

```diff
- let scrollbar = Scrollbar::default().track_symbol("|");
// becomes
+ let scrollbar = Scrollbar::default().track_symbol(Some("|"));
```

### `Scrollbar` symbols moved to `symbols::scrollbar` and `widgets::scrollbar` module is private ([#330])

[#330]: https://github.com/ratatui/ratatui/issues/330

The symbols for defining scrollbars have been moved to the `symbols` module from the
`widgets::scrollbar` module which is no longer public. To update your code update any imports to the
new module locations. E.g.:

```diff
- use ratatui::{widgets::scrollbar::{Scrollbar, Set}};
// becomes
+ use ratatui::{widgets::Scrollbar, symbols::scrollbar::Set}
```

### MSRV updated to 1.67 ([#361])

[#361]: https://github.com/ratatui/ratatui/issues/361

The MSRV of ratatui is now 1.67 due to an MSRV update in a dependency (`time`).

## [v0.22.0](https://github.com/ratatui/ratatui/releases/tag/v0.22.0)

### `bitflags` updated to 2.3 ([#205])

[#205]: https://github.com/ratatui/ratatui/issues/205

The `serde` representation of `bitflags` has changed. Any existing serialized types that have
Borders or Modifiers will need to be re-serialized. This is documented in the [`bitflags`
changelog](https://github.com/bitflags/bitflags/blob/main/CHANGELOG.md#200-rc2)..

## [v0.21.0](https://github.com/ratatui/ratatui/releases/tag/v0.21.0)

### MSRV is 1.65.0 ([#171])

[#171]: https://github.com/ratatui/ratatui/issues/171

The minimum supported rust version is now 1.65.0.

### `Terminal::with_options()` stabilized to allow configuring the viewport ([#114])

[#114]: https://github.com/ratatui/ratatui/issues/114

In order to support inline viewports, the unstable method `Terminal::with_options()` was stabilized
and `ViewPort` was changed from a struct to an enum.

```diff
let terminal = Terminal::with_options(backend, TerminalOptions {
-    viewport: Viewport::fixed(area),
});
// becomes
let terminal = Terminal::with_options(backend, TerminalOptions {
+    viewport: Viewport::Fixed(area),
});
```

### Code that binds `Into<Text<'a>>` now requires type annotations ([#168])

[#168]: https://github.com/ratatui/ratatui/issues/168

A new type `Masked` was introduced that implements `From<Text<'a>>`. This causes any code that
previously did not need to use type annotations to fail to compile. To fix this, annotate or call
`to_string()` / `to_owned()` / `as_str()` on the value. E.g.:

```diff
- let paragraph = Paragraph::new("".as_ref());
// becomes
+ let paragraph = Paragraph::new("".as_str());
```

### `Marker::Block` now renders as a block rather than a bar character ([#133])

[#133]: https://github.com/ratatui/ratatui/issues/133

Code using the `Block` marker that previously rendered using a half block character (`'▀'`) now
renders using the full block character (`'█'`). A new marker variant`Bar` is introduced to replace
the existing code.

```diff
- let canvas = Canvas::default().marker(Marker::Block);
// becomes
+ let canvas = Canvas::default().marker(Marker::Bar);
```

## [v0.20.0](https://github.com/ratatui/ratatui/releases/tag/v0.20.0)

v0.20.0 was the first release of Ratatui - versions prior to this were release as tui-rs. See the
[Changelog](./CHANGELOG.md) for more details.

### MSRV is update to 1.63.0 ([#80])

[#80]: https://github.com/ratatui/ratatui/issues/80

The minimum supported rust version is 1.63.0

### List no longer ignores empty string in items ([#42])

[#42]: https://github.com/ratatui/ratatui/issues/42

The following code now renders 3 items instead of 2. Code which relies on the previous behavior will
need to manually filter empty items prior to display.

```rust
let items = vec![
    ListItem::new("line one"),
    ListItem::new(""),
    ListItem::new("line four"),
];
```
