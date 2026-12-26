//! A system monitor with tabs, a chart, gauges, a sparkline and a process table.
//!
//! ```text
//!  Overview │ Processes │ Disks │ Network
//! ┌CPU───────────────────────────────────────────────┐┌Memory────────────────────┐
//! │100%│   ⡰⠒⡄⡰⡄      ⡀ ⢀⡀  ⡤⠲⡀ ⡴⡀       ⢀⡔⡆ ⢀⣀     ⢀││███████████64%███         │
//! │    │  ⡎⢠⢄⡔⠁⠘⡄⣀   ⡰⠉⠒⠊⠱⡀⠊  ⠈⡜ ⠑⠤⢤   ⢀⡀⡸⠉⠘⡄⠁ ⢱ ⡰⠙⠤⠃│└──────────────────────────┘
//! │50% │⢣⠊⢠⠃    ⠣⡠⠢⡀⢰⠁⡰⠁  ⢱ ⡠⢤⡠⠃⠢⡠⠔⠢⢣ ⢠⠃⠉   ⠘⠒⢢ ⢀⠇ ⢀⡤│┌Disk──────────────────────┐
//! │0%  │⠘⠤⠇        ⠑⠊⠔⠁   ⠈⠒⠁       ⠈⠧⠜        ⠱⠊⠑⠒⠁ ││███████████71%████        │
//! │    └─────────────────────────────────────────────│└──────────────────────────┘
//! │  -2m                     -1m                  now│┌Network───────────────────┐
//! └──────────────────────────────────────────────────┘└──────────────────────────┘
//! ┌Processes─────────────────────────────────────────────────────────────────────┐
//! │PID    Name           CPU%  Memory    Command                                 │
//! │1200   postgres       68.0  20 MiB    /usr/local/bin/postgres --worker 0      │
//! │1217   nginx          61.1  29 MiB    /usr/local/bin/nginx --worker 1         │
//! │1234   redis-server   25.2  38 MiB    /usr/local/bin/redis-server --worker 2  │
//! └──────────────────────────────────────────────────────────────────────────────┘
//! ```
//!
//! It uses the most widgets, with many borders and symbols, while most cells stay the same from one
//! frame to the next. It shows the cost of small widgets and layouts that add up.
use std::sync::LazyLock;

use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style, Stylize};
use ratatui::symbols::Marker;
use ratatui::text::Span;
use ratatui::widgets::{
    Axis, Block, Chart, Dataset, Gauge, GraphType, Row, Sparkline, Table, Tabs, Widget,
};

/// The name and command of each process.
static PROCESSES: LazyLock<Vec<[String; 2]>> = LazyLock::new(|| {
    let names = ["postgres", "nginx", "redis-server", "node", "rust-analyzer"];
    let process = |i: usize| {
        let name = names[i % names.len()];
        [name.into(), format!("/usr/local/bin/{name} --worker {i}")]
    };
    (0..200).map(process).collect()
});

pub fn render(step: usize, area: Rect, buf: &mut Buffer) {
    let [tabs, top, processes] = area.layout(&Layout::vertical([
        Constraint::Length(1),
        Constraint::Percentage(45),
        Constraint::Fill(1),
    ]));
    let [cpu, usage] = top.layout(&Layout::horizontal([
        Constraint::Percentage(65),
        Constraint::Fill(1),
    ]));
    let [memory, disk, network] = usage.layout(&Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Fill(1),
    ]));

    Tabs::new(["Overview", "Processes", "Disks", "Network"])
        .highlight_style(Style::new().black().on_cyan())
        .render(tabs, buf);
    render_cpu(step, cpu, buf);
    gauge("Memory", Color::Magenta, 60 + step / 10 % 5).render(memory, buf);
    gauge("Disk", Color::Yellow, 71).render(disk, buf);
    let traffic: Vec<u64> = (step..step + 200).map(|i| wave(i, 7) as u64).collect();
    Sparkline::default()
        .block(Block::bordered().title("Network"))
        .style(Color::Green)
        .data(&traffic)
        .render(network, buf);
    render_processes(step, processes, buf);
}

/// Two lines that move to the left, over the last two minutes.
fn render_cpu(step: usize, area: Rect, buf: &mut Buffer) {
    let history = |speed: usize| -> Vec<(f64, f64)> {
        (0..120)
            .map(|x| (x as f64, wave(step + x, speed) as f64))
            .collect()
    };
    let (user, system) = (history(3), history(5));
    let line = |name, color, data| {
        Dataset::default()
            .name(name)
            .marker(Marker::Braille)
            .graph_type(GraphType::Line)
            .style(color)
            .data(data)
    };
    Chart::new(vec![
        line("user", Color::Cyan, &user),
        line("system", Color::Red, &system),
    ])
    .block(Block::bordered().title("CPU"))
    .x_axis(
        Axis::default()
            .bounds([0.0, 119.0])
            .labels(["-2m", "-1m", "now"]),
    )
    .y_axis(
        Axis::default()
            .bounds([0.0, 100.0])
            .labels(["0%", "50%", "100%"]),
    )
    .render(area, buf);
}

fn gauge(title: &str, color: Color, percent: usize) -> Gauge<'_> {
    Gauge::default()
        .block(Block::bordered().title(title))
        .gauge_style(color)
        .percent(percent as u16)
}

fn render_processes(step: usize, area: Rect, buf: &mut Buffer) {
    let rows = PROCESSES.iter().enumerate().map(|(i, [name, command])| {
        let cpu = wave(step / 4 + i * 11, 3);
        let color = if cpu > 80 { Color::Red } else { Color::Green };
        Row::new([
            Span::raw(format!("{}", 1200 + i * 17)),
            Span::raw(name).bold(),
            Span::styled(format!("{cpu}.{}", i % 10), color),
            Span::raw(format!("{} MiB", 20 + i * 9)),
            Span::raw(command),
        ])
    });
    let widths = [
        Constraint::Length(6),
        Constraint::Length(14),
        Constraint::Length(5),
        Constraint::Length(9),
        Constraint::Fill(1),
    ];
    let table = Table::new(rows, widths)
        .header(Row::new(["PID", "Name", "CPU%", "Memory", "Command"]).reversed())
        .block(Block::bordered().title("Processes"));
    Widget::render(table, area, buf);
}

/// A value from 5 to 95 that goes up and down with `i`.
fn wave(i: usize, speed: usize) -> usize {
    let angle = (i * speed) as f64 / 20.0;
    (50.0 + 30.0 * angle.sin() + 15.0 * (angle * 2.7).sin()) as usize
}
