//! How long does a whole frame take in a real app?
//!
//! # Why
//!
//! The other benchmarks measure one widget or one buffer operation, and miss two things:
//!
//! - Costs that are paid for every cell, such as setting its style or comparing it with the last
//!   frame. They look small in each widget's benchmark, but add up to much of a frame.
//! - Whether an improvement matters. Making one step twice as fast is no use if apps spend their
//!   time elsewhere, or if it makes another step slower.
//!
//! So use these to decide whether a change is worth making, and to check that it doesn't make some
//! kinds of app slower. Use the smaller benchmarks to find out where the time goes.
//!
//! # What is measured
//!
//! Each iteration is one [`Terminal::draw`] call: building the widgets, rendering them, comparing
//! the buffer with the previous one and encoding the changes. The output is discarded, so writing
//! it to a real terminal isn't included.
//!
//! The [`apps`](super::apps) move on by one step per iteration, so each frame is compared with the
//! one before it, as in a running app. Each app is there for a different reason, given in its file.
//!
//! # Running
//!
//! ```shell
//! cargo bench -p ratatui --bench main -- frame/
//! ```
use std::hint::black_box;
use std::io::{self, LineWriter, Write};

use criterion::{BenchmarkId, Criterion, Throughput};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::Size;
use ratatui::{Terminal, TerminalOptions, Viewport};

use super::apps::APPS;

criterion::criterion_group!(benches, frame);

/// The classic default size and a large window.
const SIZES: [Size; 2] = [Size::new(80, 24), Size::new(200, 50)];

/// Draws each app at each size, one step per iteration.
fn frame(c: &mut Criterion) {
    let mut group = c.benchmark_group("frame");
    for (name, app) in APPS {
        for size in SIZES {
            group.throughput(Throughput::Elements(size.area().into()));
            // Criterion calls the closure once per sample. These are outside so that a sample goes
            // on where the last one ended, instead of repeating layouts that are still in the
            // cache.
            let mut terminal = terminal(size);
            let mut step = 0;
            group.bench_function(BenchmarkId::new(name, size), |b| {
                b.iter(|| {
                    terminal
                        .draw(|frame| app(black_box(step), frame.area(), frame.buffer_mut()))
                        .unwrap();
                    step += 1;
                });
            });
        }
    }
    group.finish();
}

/// A terminal that discards its output.
///
/// The output still goes through a [`LineWriter`], as it does with [`io::stdout`], because looking
/// for newlines in many small writes is part of the cost of a frame.
fn terminal(size: Size) -> Terminal<CrosstermBackend<impl Write>> {
    let options = TerminalOptions {
        viewport: Viewport::Fixed(size.into()),
    };
    let backend = CrosstermBackend::new(LineWriter::new(io::sink()));
    Terminal::with_options(backend, options).unwrap()
}
