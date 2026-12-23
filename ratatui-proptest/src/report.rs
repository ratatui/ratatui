//! Prints one short report for each failing test.
//!
//! To find the smallest input that fails, proptest runs a failing test hundreds of times. Each run
//! panics, which would normally print a message. Only the last one is useful, so this stays quiet
//! until proptest has finished, then adds where the code panicked and how to run the test again.

use std::backtrace::Backtrace;
use std::cell::RefCell;
use std::panic::{self, PanicHookInfo};
use std::sync::Once;
use std::thread;

use proptest::test_runner::Config;

use crate::config;

thread_local! {
    /// The most recent panic in this test, which is the one for the smallest input.
    static LAST_PANIC: RefCell<Option<Backtrace>> = const { RefCell::new(None) };
}

/// Replaces the default panic message for every test in this crate.
pub fn install() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| panic::set_hook(Box::new(on_panic)));
}

fn on_panic(info: &PanicHookInfo) {
    // Proptest's own panics always have a `String`.
    let message = info.payload().downcast_ref::<String>();
    let message = message.map_or("", String::as_str);
    let is_final = message.starts_with("Test failed: ") || message.starts_with("Test aborted: ");
    if is_final {
        print_report(message);
    } else {
        LAST_PANIC.set(Some(Backtrace::force_capture()));
    }
}

fn print_report(message: &str) {
    eprintln!("{}\n", message.trim_end());

    let calls = LAST_PANIC.take().map(|backtrace| ratatui_calls(&backtrace));
    if let Some(calls) = calls.filter(|calls| !calls.is_empty()) {
        eprintln!("Panicked in:\n{}\n", calls.join("\n"));
    }

    let Config {
        cases, rng_seed, ..
    } = config();
    let thread = thread::current();
    let test = thread.name().unwrap_or_default();
    eprintln!(
        "Run it again:\n  PROPTEST_CASES={cases} PROPTEST_RNG_SEED={rng_seed} \
        cargo test -p ratatui-proptest --lib {test}\n"
    );
    if message.starts_with("Test aborted: ") {
        eprintln!("The test itself is at fault. Generate fewer inputs that it has to reject.");
    } else {
        eprintln!(
            "To fix it, first add a failing unit test for this input next to the code at fault. \
            See ratatui-proptest/src/lib.rs."
        );
    }
}

/// The lines of the backtrace that are in the code being tested, innermost first.
fn ratatui_calls(backtrace: &Backtrace) -> Vec<String> {
    let backtrace = backtrace.to_string();
    let locations = backtrace
        .lines()
        .filter_map(|line| line.trim().strip_prefix("at "));
    locations
        .filter(|path| path.contains("ratatui-core/src") || path.contains("ratatui-widgets/src"))
        .map(|path| format!("  {path}"))
        .collect()
}
