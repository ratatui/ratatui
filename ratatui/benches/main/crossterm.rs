use std::hint::black_box;

use criterion::Criterion;
use ratatui::backend::{Backend, CrosstermBackend};
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style};

criterion::criterion_group!(benches, draw);

const AREA: Rect = Rect::new(0, 0, 200, 50);

/// Drawing to memory, so this measures encoding the escape sequences and not the terminal.
///
/// Cost should follow the number of colors that change between neighboring cells.
/// Also prints the size of the output, which is what a terminal has to read and parse.
fn draw(c: &mut Criterion) {
    let mut group = c.benchmark_group("crossterm/draw");
    let screens = [
        (
            "no_color_change",
            screen(|_, _| (Color::Reset, Color::Reset)),
        ),
        (
            "fg_change",
            screen(|x, y| (rgb(x, y), Color::Rgb(30, 30, 30))),
        ),
        (
            "bg_change",
            screen(|x, y| (Color::Rgb(200, 200, 200), rgb(x, y))),
        ),
        ("both_change", screen(|x, y| (rgb(x, y), rgb(y, x)))),
        ("split_diff", split_diff()),
    ];
    for (name, buffer) in &screens {
        let mut output = Vec::new();
        group.bench_function(*name, |b| {
            b.iter(|| {
                output.clear();
                let cells = buffer.content().iter().enumerate().map(|(i, cell)| {
                    let (x, y) = buffer.pos_of(i);
                    (x, y, cell)
                });
                CrosstermBackend::new(&mut output)
                    .draw(black_box(cells))
                    .unwrap();
                black_box(output.len())
            });
        });
        // Empty when a filter skips this benchmark.
        if !output.is_empty() {
            println!("crossterm/draw/{name} output: {} bytes", output.len());
        }
    }
    group.finish();
}

fn screen(colors: impl Fn(u16, u16) -> (Color, Color)) -> Buffer {
    let mut buffer = Buffer::empty(AREA);
    for position in AREA.positions() {
        let (fg, bg) = colors(position.x, position.y);
        buffer[position].set_symbol("x").set_fg(fg).set_bg(bg);
    }
    buffer
}

/// A color that differs from its horizontal neighbors.
const fn rgb(x: u16, y: u16) -> Color {
    Color::Rgb(100 + (x % 100) as u8, 100 + (y % 100) as u8, 150)
}

/// A side-by-side diff of highlighted code, where the foreground changes far more often than the
/// background. The hunk repeats to fill the screen.
fn split_diff() -> Buffer {
    let mut buffer = Buffer::empty(AREA);
    let [left, right] = AREA.layout(&Layout::horizontal([Constraint::Fill(1); 2]));
    render_hunk(BEFORE, left, &mut buffer);
    render_hunk(AFTER, right, &mut buffer);
    buffer
}

fn render_hunk(hunk: &str, area: Rect, buffer: &mut Buffer) {
    let text = hunk.lines().skip(1).step_by(2);
    let colors = hunk.lines().skip(2).step_by(2);
    let lines = text.zip(colors).cycle();
    for (row, (text, colors)) in area.rows().zip(lines) {
        buffer.set_style(row, Style::new().bg(line_background(text)));
        let cells = row.positions().zip(text.chars().zip(colors.chars()));
        for (position, (symbol, color)) in cells {
            buffer[position]
                .set_char(symbol)
                .set_fg(syntax_color(color));
        }
    }
}

fn line_background(text: &str) -> Color {
    match text.chars().nth(5) {
        Some('-') => Color::Rgb(69, 36, 42),
        Some('+') => Color::Rgb(31, 61, 43),
        None if text.is_empty() => Color::Rgb(25, 28, 35),
        _ => Color::Rgb(30, 34, 42),
    }
}

/// Catppuccin Mocha colors for the letters under each line of [`BEFORE`] and [`AFTER`].
fn syntax_color(letter: char) -> Color {
    match letter {
        'n' => Color::Rgb(92, 99, 112),   // line number
        'k' => Color::Rgb(203, 166, 247), // keyword
        't' => Color::Rgb(205, 214, 244), // text
        'o' => Color::Rgb(148, 226, 213), // operator
        'y' => Color::Rgb(249, 226, 175), // type
        'l' => Color::Rgb(250, 179, 135), // lifetime
        'p' => Color::Rgb(147, 153, 178), // punctuation
        'f' => Color::Rgb(137, 180, 250), // function
        'a' => Color::Rgb(235, 160, 172), // argument
        _ => unreachable!("unknown color letter: {letter}"),
    }
}

/// The old side of a change to `List`, from bat's Rust highlighting.
///
/// Each line of code is followed by a line with the color of each character.
const BEFORE: &str = "
  30   impl StatefulWidget for &List<'_> {
nnnnnnnkkkkttttttttttttttttkkktoyyyyolootp
  31       type State = ListState;
nnnnnnnttttkkkktyyyyytottttttttttp
  32
nnnnnnn
  33       fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
nnnnnnnttttkktffffffpaaaaaaaaaapaaaaaaaaaapaokkkaaaaaaaaaaaaaapaokkkakkkkooaaaaaptp
  34 -         if state.item_count.is_some() || state.selection_mode.is_some() {
nnnnnnnttttttttkkttttttottttttttttofffffffpptoottttttottttttttttttttofffffffpptp
  35 -             state.item_count = Some(self.items.len());
nnnnnnntttttttttttttttttotttttttttttotyyyypttttotttttofffpppp
  36 -             state.clamp_selected();
nnnnnnntttttttttttttttttoffffffffffffffppp
  37 -         }
nnnnnnnttttttttp
  38
nnnnnnn
  39           let area = area.intersection(buf.area);
nnnnnnnttttttttkkkttttttotttttoffffffffffffptttottttpp
  40           if area.is_empty() {
nnnnnnnttttttttkktttttoffffffffpptp
  41               return;
nnnnnnnttttttttttttkkkkkkp
  42           }
nnnnnnnttttttttp
  43
nnnnnnn
  44           buf.set_style(area, self.style);
nnnnnnntttttttttttofffffffffpttttptttttotttttpp
  45           self.block.as_ref().render(area, buf);
nnnnnnnttttttttttttotttttoffffffppoffffffpttttpttttpp
  46           let list_area = self.block.inner_if_some(area);
nnnnnnnttttttttkkktttttttttttotttttotttttofffffffffffffpttttpp";

/// The new side, with blank lines where only the old side has code.
const AFTER: &str = "
  30   impl StatefulWidget for &List<'_> {
nnnnnnnkkkkttttttttttttttttkkktoyyyyolootp
  31       type State = ListState;
nnnnnnnttttkkkktyyyyytottttttttttp
  32
nnnnnnn
  33       fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
nnnnnnnttttkktffffffpaaaaaaaaaapaaaaaaaaaapaokkkaaaaaaaaaaaaaapaokkkakkkkooaaaaaptp
  34 +         state.update_selection_for_render(self.items.len());
nnnnnnntttttttttttttofffffffffffffffffffffffffffpttttotttttofffpppp






  35
nnnnnnn
  36           let area = area.intersection(buf.area);
nnnnnnnttttttttkkkttttttotttttoffffffffffffptttottttpp
  37           if area.is_empty() {
nnnnnnnttttttttkktttttoffffffffpptp
  38               return;
nnnnnnnttttttttttttkkkkkkp
  39           }
nnnnnnnttttttttp
  40
nnnnnnn
  41           buf.set_style(area, self.style);
nnnnnnntttttttttttofffffffffpttttptttttotttttpp
  42           self.block.as_ref().render(area, buf);
nnnnnnnttttttttttttotttttoffffffppoffffffpttttpttttpp
  43           let list_area = self.block.inner_if_some(area);
nnnnnnnttttttttkkktttttttttttotttttotttttofffffffffffffpttttpp";
