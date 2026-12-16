<!-- markdownlint-disable line-length -->
<!-- Issue body for .github/workflows/daily.yml. Keep each paragraph on one line, because GitHub shows line breaks in issues. -->

The minimum supported Rust version (MSRV) check fails on macOS or Windows as of $SHA ($EVENT run): $RUN_URL

Pull requests check the MSRV on Linux only, so this usually means platform-specific code or a dependency that needs a newer Rust version. Reproduce on the failing platform with `cargo +<msrv> xtask check --all-features`, where `<msrv>` is the `rust-version` in `Cargo.toml`. This issue closes once the check passes on main.
