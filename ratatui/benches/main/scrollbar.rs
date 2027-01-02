use criterion::{BatchSize, Bencher, BenchmarkId, Criterion, criterion_group};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::{Scrollbar, ScrollbarOrientation, ScrollbarState, StatefulWidget};

/// Benchmark for rendering a scrollbar.
/// The vertical scrollbar draws up to 50 cells and the horizontal one up to 200.
fn scrollbar(c: &mut Criterion) {
    let mut group = c.benchmark_group("scrollbar");

    for orientation in [
        ScrollbarOrientation::VerticalRight,
        ScrollbarOrientation::HorizontalBottom,
    ] {
        // Render default scrollbar
        group.bench_with_input(
            BenchmarkId::new("render", &orientation),
            &Scrollbar::new(orientation.clone()),
            render,
        );

        // Render only the thumb
        group.bench_with_input(
            BenchmarkId::new("render_thumb_only", &orientation),
            &Scrollbar::new(orientation)
                .track_symbol(None)
                .begin_symbol(None)
                .end_symbol(None),
            render,
        );
    }

    group.finish();
}

/// Render the scrollbar into a common size buffer.
fn render(bencher: &mut Bencher, scrollbar: &Scrollbar) {
    let mut buffer = Buffer::empty(Rect::new(0, 0, 200, 50));
    let mut state = ScrollbarState::new(1000).position(500);
    // We use `iter_batched` to clone the value in the setup function because
    // `StatefulWidget::render` consumes the scrollbar.
    bencher.iter_batched(
        || scrollbar.clone(),
        |bench_scrollbar| {
            bench_scrollbar.render(buffer.area, &mut buffer, &mut state);
        },
        BatchSize::SmallInput,
    );
}

criterion_group!(benches, scrollbar);
