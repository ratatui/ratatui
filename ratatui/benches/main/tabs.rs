use criterion::{Bencher, BenchmarkId, Criterion, criterion_group};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::{Block, Tabs, Widget};

/// Benchmark for rendering tabs.
/// The largest tab count does not fit in the buffer width.
fn tabs(c: &mut Criterion) {
    let mut group = c.benchmark_group("tabs");

    for tab_count in [4, 16, 64] {
        let titles: Vec<String> = (0..tab_count).map(|i| format!("Tab {i}")).collect();

        // Render default tabs
        group.bench_with_input(
            BenchmarkId::new("render", tab_count),
            &Tabs::new(titles.clone()),
            |b, tabs| render(b, tabs, 1),
        );

        // Render with all features
        group.bench_with_input(
            BenchmarkId::new("render_all_feature", tab_count),
            &Tabs::new(titles)
                .block(Block::bordered().title("Tabs"))
                .select(1)
                .style(Style::new().white().on_black())
                .highlight_style(Style::new().yellow().bold())
                .divider("|")
                .padding("<", ">"),
            |b, tabs| render(b, tabs, 3),
        );
    }

    group.finish();
}

/// Render the tabs into a buffer of the given `height`.
fn render(bencher: &mut Bencher, tabs: &Tabs, height: u16) {
    let mut buffer = Buffer::empty(Rect::new(0, 0, 200, height));
    bencher.iter(|| tabs.render(buffer.area, &mut buffer));
}

criterion_group!(benches, tabs);
