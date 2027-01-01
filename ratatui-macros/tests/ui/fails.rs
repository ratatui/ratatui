use ratatui_macros::{constraints, span};

fn main() {
    constraints![,];

    let [a, b, c] = constraints![ == 1, == 10%, == 2; 4];

    let _ = span!(Modifier::BOLD, "hello world");

    let _ = span!("hello", "hello world");
}
