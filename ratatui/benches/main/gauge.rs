use std::hint::black_box;

use criterion::{BatchSize, Criterion, criterion_group};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::{Block, Gauge, LineGauge, Widget};

/// Benchmark for rendering a gauge.
fn gauge(c: &mut Criterion) {
    let mut group = c.benchmark_group("gauge");

    let (width, height) = (200, 50); // 1080p fullscreen with medium font
    let buffer_size = Rect::new(0, 0, width, height);

    // Render an empty gauge
    group.bench_with_input(
        format!("render_empty/{width}x{height}"),
        &Gauge::default(),
        |b, gauge| {
            let mut buffer = Buffer::empty(buffer_size);
            // We use `iter_batched` to clone the value in the setup function because
            // `Widget::render` consumes the widget.
            b.iter_batched(
                || gauge.to_owned(),
                |bench_gauge| {
                    bench_gauge.render(buffer.area, &mut buffer);
                },
                BatchSize::SmallInput,
            );
        },
    );

    // Render with all features
    group.bench_with_input(
        format!("render_all_feature/{width}x{height}"),
        &Gauge::default()
            .block(Block::bordered().title("Progress"))
            .gauge_style(Style::new().white().on_black().italic())
            .percent(20)
            .label("20%")
            .use_unicode(true),
        |b, gauge| {
            let mut buffer = Buffer::empty(buffer_size);
            // We use `iter_batched` to clone the value in the setup function because
            // `Widget::render` consumes the widget.
            b.iter_batched(
                || gauge.to_owned(),
                |bench_gauge| {
                    bench_gauge.render(buffer.area, &mut buffer);
                },
                BatchSize::SmallInput,
            );
        },
    );

    // Use borrowed widgets and a reused buffer to focus on the label render itself.
    let area = Rect::new(0, 0, 24, 1);
    let gauge = Gauge::default()
        .ratio(0.42)
        .use_unicode(true)
        .label("Working");
    let line_gauge = LineGauge::default().ratio(0.42).label("Working");

    group.bench_function("render_custom_label/24x1", |b| {
        let mut buffer = Buffer::empty(area);
        b.iter(|| (&gauge).render(area, black_box(&mut buffer)));
    });

    group.bench_function("render_line_custom_label/24x1", |b| {
        let mut buffer = Buffer::empty(area);
        b.iter(|| (&line_gauge).render(area, black_box(&mut buffer)));
    });

    group.finish();
}

criterion_group!(benches, gauge);
