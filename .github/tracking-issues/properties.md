<!-- markdownlint-disable line-length -->
<!-- Issue body for .github/workflows/daily.yml. Keep each paragraph on one line, because GitHub shows line breaks in issues. -->

A property test found an input that breaks a widget or a core type as of $SHA ($EVENT run): $RUN_URL

The end of the log shows the smallest input that fails and a command that runs it again. The docs in `ratatui-proptest/src/lib.rs` explain how to turn it into a fix. If there is no report, a test never finished, and the log names it. Each day uses a new seed, so this issue can close before the problem is fixed.
