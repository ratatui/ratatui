pub mod main {
    pub mod apps;
    pub mod barchart;
    pub mod block;
    pub mod buffer;
    #[cfg(feature = "widget-calendar")]
    pub mod calendar;
    #[cfg(not(feature = "widget-calendar"))]
    pub mod calendar {
        pub fn benches() {}
    }
    pub mod canvas;
    pub mod chart;
    pub mod constraints;
    pub mod crossterm;
    pub mod frame;
    pub mod from_string;
    pub mod gauge;
    pub mod line;
    pub mod list;
    pub mod paragraph;
    pub mod rect;
    pub mod sparkline;
    pub mod stored_text;
    pub mod table;
    pub mod tabs;
    pub mod text;
}
pub use main::*;

criterion::criterion_main!(
    barchart::benches,
    block::benches,
    calendar::benches,
    canvas::benches,
    frame::benches,
    from_string::benches,
    buffer::benches,
    chart::benches,
    line::benches,
    list::benches,
    paragraph::benches,
    rect::benches,
    sparkline::benches,
    stored_text::benches,
    table::benches,
    text::benches,
    constraints::benches,
    crossterm::benches,
    gauge::benches,
    tabs::benches,
);
