//! Property tests for `ratatui-core`, `ratatui-widgets` and `ratatui-calendar`.
//!
//! Each test draws many generated widgets, using sizes, positions and text that often sit right at
//! a limit such as `u16::MAX`. [`rules`] has the rules every widget must follow, and
//! [`strategies`] generates the values. Each widget has its own file under [`widgets`], which only
//! has to say how to generate that widget.
//!
//! Runs repeat the same cases unless told otherwise. To look for new failures, try more cases with
//! a different seed:
//!
//! ```shell
//! PROPTEST_CASES=10000 PROPTEST_RNG_SEED=1 cargo test -p ratatui-proptest
//! ```
//!
//! # Fixing a failure
//!
//! The report shows the rule that was broken, the smallest input that breaks it, where the code
//! panicked if it did, and a command that runs the same cases again.
//!
//! 1. Write a unit test for that input next to the code at fault, and check that it fails for the
//!    same reason. Pull requests always run the same cases, so they may never try this input again.
//! 2. Fix the code, not the property test. Don't loosen a rule or stop generating an input to make
//!    a test pass. The only inputs to leave out are those documented as invalid, such as a table
//!    column wider than 100 percent. Say why in a comment.
//! 3. Run the command from the report again, then the whole suite with a few new seeds.
//!
//! A test that never finishes prints no report. The test runner names it after 60 seconds.
#![cfg(test)]

mod core;
mod report;
mod rules;
mod strategies;
mod widgets;

use std::env;

use proptest::test_runner::{Config, RngSeed};

/// The settings for every test in this crate.
///
/// Uses a fixed seed unless `PROPTEST_RNG_SEED` is set, so that a pull request only fails because
/// of its own changes.
fn config() -> Config {
    report::install();
    let mut config = Config {
        failure_persistence: None,
        ..Config::default()
    };
    if env::var_os("PROPTEST_RNG_SEED").is_none() {
        config.rng_seed = RngSeed::Fixed(0);
    }
    config
}
