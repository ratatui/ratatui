<!-- markdownlint-disable line-length -->
<!-- Issue body for .github/workflows/advisories.yml. Keep each paragraph on one line, because GitHub shows line breaks in issues. -->

`cargo deny check advisories` fails on main as of $SHA ($EVENT run): $RUN_URL

Reproduce locally with `cargo deny --all-features --exclude-unpublished --config .config/deny.toml check advisories`. Most fixes are a `cargo update -p <crate>` for each crate below. If no fixed version exists yet, add an ignore with a reason to `.config/deny.toml`. This issue closes once the check passes on main.
