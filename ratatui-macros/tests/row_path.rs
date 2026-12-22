// Applications that only depend on `ratatui` can't resolve `::ratatui_widgets`. Shadow the crate name
// so that this test fails to compile if `row!` uses that path instead of `$crate`.
extern crate core as ratatui_widgets;

use ratatui_macros::row;

#[test]
fn row_does_not_need_a_direct_ratatui_widgets_dependency() {
    let _ = row![];
    let _ = row!["a"; 2];
    let _ = row!["a", "b"];
}
