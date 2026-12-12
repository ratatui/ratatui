<!-- markdownlint-disable line-length -->
<!-- Issue body for .github/workflows/daily.yml. Keep each paragraph on one line, because GitHub shows line breaks in issues. -->

Clippy or the tests fail on beta Rust as of $SHA ($EVENT run): $RUN_URL

This usually means a new lint or a compiler change that will reach stable in the next release. Reproduce locally with `cargo +beta xtask clippy` and `cargo +beta test --workspace --exclude ratatui-macros --all-features --lib --tests`. If beta itself is wrong, report it upstream and link that issue here. This issue closes once the check passes on main.
