# Contribution guidelines

First off, thank you for considering contributing to Ratatui.

If your contribution is not straightforward, please first discuss the change you wish to make by
creating a new issue before making the change, or starting a discussion on
[discord](https://discord.gg/pMCEU9hNEj).

## Work on what matters to you

The best contributions come from people who use Ratatui and are fixing something that affects them.
Please don't pick issues at random or submit changes just to build up a contribution history. Every
issue and pull request takes maintainer time, which is limited.

Before opening a pull request:

- Search the open and closed issues, pull requests and discussions for related work, and link it.
- If there's already a pull request for the problem, help with that one rather than opening another.
- If the approach is still being discussed, wait for that to settle first.

## AI Generated Content

We welcome contributions made with the help of AI tools, as long as a person understands them,
stands behind them and responds to the review. You are responsible for what you submit, however it
was made. End the description with an `Assisted-by` line naming the tool, its version and the model.
We don't accept issues, pull requests or comments submitted by agents without a person involved.

Read the [AI policy](./AI-POLICY.md) before contributing with AI tools. Coding agents should follow
[AGENTS.md](./AGENTS.md).

## Reporting issues

Before reporting an issue on the [issue tracker](https://github.com/ratatui/ratatui/issues),
please check that it has not already been reported by searching for some related keywords. Please
also check [`tui-rs` issues](https://github.com/fdehau/tui-rs/issues/) and link any related issues
found.

## Pull requests

We welcome contributions from people who use Ratatui. Keep the PR description short, and make the
problem and the solution clear. Say how the problem affects you, and highlight changes which may
need additional attention, or you are uncertain about. Any idea with a large scale impact on the
crate or its users should ideally be discussed in a "Feature Request" issue beforehand.

### Keep PRs small, intentional, and focused

Try to do one pull request per change. The time taken to review a PR grows exponentially with the size
of the change. Small focused PRs will generally be much faster to review. PRs that include both
refactoring (or reformatting) with actual changes are more difficult to review as every line of the
change becomes a place where a bug may have been introduced. Consider splitting refactoring /
reformatting changes into a separate PR from those that make a behavioral change, as the tests help
guarantee that the behavior is unchanged.

Guidelines for PR size:

- Aim for PRs under 300 lines of changes when possible.
- Split large features into incremental PRs that build on each other.
- Separate refactoring, formatting, and functional changes into different PRs.
- If a large PR is unavoidable, clearly explain why in the PR description.

### Breaking changes and backwards compatibility

We prioritize maintaining backwards compatibility and minimizing disruption to users:

- **Prefer deprecation over removal**: Add deprecation warnings rather than immediately removing
  public APIs
- **Provide migration paths**: Include clear upgrade instructions for any breaking changes
- **Follow our deprecation policy**: Wait at least two versions before removing deprecated items
- **Consider feature flags**: Use feature flags for experimental or potentially disruptive changes
- **Document breaking changes**: Clearly mark breaking changes in commit messages and PR descriptions

See our [deprecation notice policy](#deprecation-notice) for more details.

### New widgets and methods

Every widget and convenience method in Ratatui has to be maintained, so new ones have a high bar.
Please open an issue before writing one. Often a separate crate is a better home, usually named
`tui-*`.

### Performance changes

Everyone who works on the code later pays for the complexity that an optimization adds, so show that
it's worth it. We generally prefer clear code to small gains in speed.

- Start from a problem in a real app that you're working on, not a hypothetical one. Measurements
  alone aren't a reason to make a change. Profile the app to find the cost before changing any code.
- If the approach adds a dependency or changes a core type, ask about that before you spend time on
  benchmarks.
- Test one idea at a time, separately from refactoring and other changes.
- Compare against `main` with the same workload, build profile and machine. Repeat the runs to see
  how much the results vary.
- Measure a typical screen as well as the worst case, and look for cases that got slower.
- In the PR, give the commands you ran and the absolute times as well as percentages. Gains that
  affect the frame rate matter most. Saving milliseconds per frame is worth some complexity, but
  saving nanoseconds rarely is.
- Drop the change if the results are inconclusive. A result that disproves an idea is still useful.
  In [#231](https://github.com/ratatui/ratatui/pull/231), a string type that looked faster made
  benchmarks 20-40% slower.

Avoiding a needlessly slow algorithm is different, and applies to every change, including bug fixes.
Watch for work that grows faster than its input, such as rescanning all of the items for each item,
or that covers a whole list or text when only the visible part is drawn. Prefer the simplest approach
that scales well, and test it with large inputs.

### Code formatting

Run `cargo xtask format` before committing to ensure that code is consistently formatted with
rustfmt. Configuration is in [`rustfmt.toml`](./rustfmt.toml). We use some unstable formatting
options there because they lead to subjectively better formatting. These require a nightly version
of Rust to be installed when running rustfmt. You can install the nightly version of Rust using
[`rustup`](https://rustup.rs/):

```shell
rustup install nightly
```

> [!IMPORTANT]
> Do not modify formatting configuration (`rustfmt.toml`, `.clippy.toml`) without
> prior discussion. These changes affect all contributors and should be carefully considered.

### Search `tui-rs` for similar work

The original fork of Ratatui, [`tui-rs`](https://github.com/fdehau/tui-rs/), has a large amount of
history of the project. Please search, read, link, and summarize any relevant
[issues](https://github.com/fdehau/tui-rs/issues/),
[discussions](https://github.com/fdehau/tui-rs/discussions/) and [pull
requests](https://github.com/fdehau/tui-rs/pulls).

### Use conventional commits

We use [conventional commits](https://www.conventionalcommits.org/en/v1.0.0/) and check for them as
a lint build step. To help adhere to the format, we recommend to install
[Commitizen](https://commitizen-tools.github.io/commitizen/). By using this tool you automatically
follow the configuration defined in [.cz.toml](.cz.toml). Your commit messages should have enough
information to help someone reading the [CHANGELOG](./CHANGELOG.md) understand what is new just from
the title. The summary helps expand on that to provide information that helps provide more context,
describes the nature of the problem that the commit is solving and any unintuitive effects of the
change. It's rare that code changes can easily communicate intent, so make sure this is clearly
documented.

PRs are squashed when they're merged, and the PR title and description go into the changelog. The PR
title must also be a conventional commit, such as `fix(table): ...`, with a `!` before the colon if
it's a breaking change. CI checks this.

If your PR fixes an issue, add a `Fixes: <issue link>` line to the description for each one, so that
merging the PR closes it.

### Run CI tests before pushing a PR

Running `cargo xtask ci` before pushing will perform the same checks that we do in the CI process.
It's not mandatory to do this before pushing, however it may save you time to do so instead of
waiting for GitHub to run the checks.

Available xtask commands:

- `cargo xtask ci` - Run all CI checks
- `cargo xtask format` - Format code
- `cargo xtask lint` - Run linting checks
- `cargo xtask test` - Run all tests

Run `cargo xtask --help` to see all available commands.

While working on a change, it's quicker to run only the tests that match a name in one crate:

```shell
cargo test -p ratatui-widgets --lib -- gauge
```

### Sign your commits

We use commit signature verification, which will block commits from being merged via the UI unless
they are signed. To set up your machine to sign commits, see [managing commit signature
verification](https://docs.github.com/en/authentication/managing-commit-signature-verification/about-commit-signature-verification)
in GitHub docs.

### Configuration and build system changes

Changes to project configuration files require special consideration:

- Linting configuration (`.clippy.toml`, `rustfmt.toml`): Affects all contributors.
- CI configuration (`.github/workflows/`): Affects build and deployment.
- Build system (`xtask/`, `Cargo.toml` workspace config): Affects development workflow.
- Dependencies: Consider MSRV compatibility and licensing.

Please discuss these changes in an issue before implementing them.

### Collaborative development

We may occasionally make changes directly to your branch—such as force-pushes—to help move a PR
forward, speed up review, or ensure it meets our quality standards. If you would prefer we do not do
this, or if your workflow depends on us avoiding force-pushes (for example, if your app points to
your branch in `Cargo.toml`), please mention this in your PR description and we will respect your
preference.

## Implementation Guidelines

### Setup

TL;DR: Clone the repo and build it using `cargo xtask`.

Ratatui is an ordinary Rust project where common tasks are managed with
[cargo-xtask](https://github.com/matklad/cargo-xtask). It wraps common `cargo` commands with sane
defaults depending on your platform of choice. Building the project should be as easy as running
`cargo xtask build`.

```shell
git clone https://github.com/ratatui/ratatui.git
cd ratatui
cargo xtask build
```

You would need the following packages installed if you want to run the other `cargo xtask` commands:

- [cargo-hack](https://github.com/taiki-e/cargo-hack)
- [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov)
- [cargo-rdme](https://github.com/orium/cargo-rdme)
- [markdownlint-cli2](https://github.com/DavidAnson/markdownlint-cli2)
- [cargo-docs-rs](https://github.com/dtolnay/cargo-docs-rs)
- [tombi-cli](https://github.com/tombi-toml/tombi) ([docs](https://tombi-toml.github.io/tombi/),
  [installation](https://tombi-toml.github.io/tombi/docs/installation/))
- [typos-cli](https://github.com/crate-ci/typos)

### Architecture

For an understanding of the crate organization and design decisions, see [ARCHITECTURE.md]. This
document explains the modular workspace structure introduced in version 0.30.0 and provides
guidance on which crate to use for different use cases.

When making changes, consider:

- Which crate should contain your changes per the modular structure,
- Whether your changes affect the public API of `ratatui-core` (requires extra care),
- And how your changes fit into the overall architecture.

[ARCHITECTURE.md]: https://github.com/ratatui/ratatui/blob/main/ARCHITECTURE.md

### Widgets

- Clip rather than panic. The area may be empty, may not start at `(0, 0)`, and may extend past the
  buffer.
- Everything except the backend crates is `no_std`, so use `core` and `alloc` rather than `std`.

### Code style

- Follow the [Rust API Guidelines checklist](https://rust-lang.github.io/api-guidelines/checklist.html).
- Order code so that it reads well from top to bottom, usually with callers before callees.
- Fix the class of problem rather than a single case. Look for the root cause and for other places it
  applies.
- Aim to reduce complexity over time. If a method is already complex, simplify it or extract named
  steps rather than adding more to it.
- Explain what a non-obvious calculation is for, with a well-named variable, a constant, or a comment
  on its intent.
- Avoid bounds arithmetic. Clip with `Rect::intersection` or use an iterator such as `Rect::rows`
  rather than adding saturating math.
- Avoid `bool` parameters, which are hard to read where they're called. Use an enum or separate
  methods ([C-CUSTOM-TYPE](https://rust-lang.github.io/api-guidelines/type-safety.html#c-custom-type)).

### Tests

The [test coverage](https://app.codecov.io/gh/ratatui/ratatui) of the crate is reasonably
good, but this can always be improved. Focus on keeping the tests simple and obvious and write unit
tests for all new or modified code.

To test a widget, render it into a `Buffer` and compare that with the expected output. See
`render_plain_border` in [ratatui-widgets/src/block.rs](./ratatui-widgets/src/block.rs) for an
example. Use the `TestBackend` to test `Terminal` behavior, as it checks what would have been written
to the terminal after a draw call.

Tests should be simpler than the code they test, and easy to confirm by eye. Keep them linear, and
use [rstest](https://docs.rs/rstest) cases rather than loops or helper methods. Test the code
directly rather than through other features, so that a failure points at one cause.

For a bug fix, add a test that fails before the fix. Write expected output with `Buffer::with_lines`,
with one row per line so that it reads as a picture.

For a change you can see on screen, also add before and after pictures to the PR.
[Betamax](https://github.com/joshka/betamax) captures them from a script of keystrokes, and has a
[skill for coding agents](https://www.joshka.net/betamax/testing/visual-development/).

When writing tests, generally prefer to write unit tests and doc tests directly in the code file
being tested rather than integration tests in the `tests/` folder.

If an area that you're making a change in is not tested, write tests to characterize the existing
behavior before changing it. This helps ensure that we don't introduce bugs to existing software
using Ratatui (and helps make it easy to migrate apps still using `tui-rs`).

> [!IMPORTANT]
> Do not remove existing tests without clear justification. If tests need to be
> modified due to API changes, explain why in your PR description.

For coverage, we have two [bacon](https://dystroy.org/bacon/) jobs (one for all tests, and one for
unit tests, keyboard shortcuts `v` and `u` respectively) that run
[cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) to report the coverage. Several plugins
exist to show coverage directly in your editor. E.g.:

- <https://marketplace.visualstudio.com/items?itemName=ryanluker.vscode-coverage-gutters>
- <https://github.com/alepez/vim-llvmcov>

### TOML formatting and editor setup

We previously used and recommended Taplo for TOML formatting. We switched to Tombi after Taplo's
maintainer stepped down and its future became uncertain; see
[tamasfe/taplo#715](https://github.com/tamasfe/taplo/issues/715) for the upstream discussion.

Ratatui now uses [tombi-cli](https://github.com/tombi-toml/tombi) for TOML formatting. Tombi ships
prebuilt binaries; follow its
[installation guide](https://tombi-toml.github.io/tombi/docs/installation/) for the current
recommended install method on your platform.

If you use VS Code, we recommend the
[`rust-lang.rust-analyzer`](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
and [`tombi-toml.tombi`](https://marketplace.visualstudio.com/items?itemName=tombi-toml.tombi)
extensions. The tracked workspace settings set formatting defaults so editor behavior matches CI,
including using nightly rustfmt to pick up the unstable options in [`rustfmt.toml`](./rustfmt.toml).

If you cannot install nightly locally, use a personal `*.code-workspace` file to override those
editor settings instead of changing `.vscode/settings.json`. A minimal example looks like this:

```json
{
  "folders": [{ "path": "." }],
  "settings": {
    "editor.formatOnSave": true,
    "rust-analyzer.rustfmt.extraArgs": []
  }
}
```

### Formatting code

Run `cargo xtask format` before sending a PR. This formats both Rust and TOML files using the same
tools and settings that CI expects.

- Rust formatting uses [`rustfmt.toml`](./rustfmt.toml).
- TOML formatting uses [`tombi.toml`](./tombi.toml).
- `cargo xtask format --check` verifies formatting without rewriting files.

Rust formatting works best with nightly because [`rustfmt.toml`](./rustfmt.toml) uses unstable
options. If you cannot install nightly locally, use a personal `*.code-workspace` file to override
the tracked VS Code settings for Rust formatting while keeping the repo defaults intact.

### Documentation

Here are some guidelines for writing documentation in Ratatui.

Every public API **must** be documented.

Keep in mind that Ratatui tends to attract beginner Rust users that may not be familiar with Rust
concepts.

#### Content

The main doc comment should talk about the general features that the widget supports and introduce
the concepts pointing to the various methods. Focus on interaction with various features and giving
enough information that helps understand why you might want something.

Examples should help users understand a particular usage, not test a feature. They should be as
simple as possible. Prefer hiding imports and using wildcards to keep things concise. Some imports
may still be shown to demonstrate a particular non-obvious import (e.g. `Stylize` trait to use style
methods). Speaking of `Stylize`, you should use it over the more verbose style setters:

```rust
let style = Style::new().red().bold();
// not
let style = Style::default().fg(Color::Red).add_modifier(Modifiers::BOLD);
```

#### Format

- First line is summary, second is blank, third onward is more detail

```rust
/// Summary
///
/// A detailed description
/// with examples.
fn foo() {}
```

- Max line length is 100 characters
See [VS Code rewrap extension](https://marketplace.visualstudio.com/items?itemName=stkb.rewrap)

- Doc comments are above macros
i.e.

```rust
/// doc comment
#[derive(Debug)]
struct Foo {}
```

- Code items should be between backticks
i.e. ``[`Block`]``, **NOT** ``[Block]``

### Deprecation notice

We generally want to wait at least two versions before removing deprecated items, so users have
time to update. However, if a deprecation is blocking for us to implement a new feature we may
*consider* removing it in a one version notice.

Deprecation process:

1. Add `#[deprecated]` attribute with a clear message.
2. Update documentation to point to the replacement.
3. Add an entry to `BREAKING-CHANGES.md` if applicable, with a before and after diff. Include changes
   that only break type inference.
4. Wait at least two versions before removal.
5. Consider the impact on the ecosystem before removing.

### Use of unsafe for optimization purposes

We don't currently use any unsafe code in Ratatui, and would like to keep it that way. However, there
may be specific cases that this becomes necessary in order to avoid slowness. Please see [this
discussion](https://github.com/ratatui/ratatui/discussions/66) for more about the decision.

## Continuous Integration

We use GitHub Actions for the CI where we perform the following checks:

- The code should compile on `stable` and the Minimum Supported Rust Version (MSRV).
- The tests (docs, lib, tests, and examples) should pass on `stable`. Compiler-diagnostic snapshots
  are also tested on `stable`, because rustc's diagnostic text may differ across supported versions.
- The code should conform to the default format enforced by `rustfmt`.
- The code should not contain common style issues `clippy`.

You can also check most of those things yourself locally using `cargo xtask ci` which will offer you
a shorter feedback loop than pushing to github.

## Relationship with `tui-rs`

This project was forked from [`tui-rs`](https://github.com/fdehau/tui-rs/) in February 2023, with the
[blessing of the original author](https://github.com/fdehau/tui-rs/issues/654), Florian Dehau
([@fdehau](https://github.com/fdehau)).

The original repository contains all the issues, PRs, and discussion that were raised originally, and
it is useful to refer to when contributing code, documentation, or issues with Ratatui.

We imported all the PRs from the original repository, implemented many of the smaller ones, and
made notes on the leftovers. These are marked as draft PRs and labelled as [imported from
tui](https://github.com/ratatui/ratatui/pulls?q=is%3Apr+is%3Aopen+label%3A%22imported+from+tui%22).
We have documented the current state of those PRs, and anyone is welcome to pick them up and
continue the work on them.

We have not imported all issues opened on the previous repository. For that reason, anyone wanting
to **work on or discuss** an issue will have to follow the following workflow:

- Recreate the issue
- Start by referencing the **original issue**: ```Referencing issue #[<issue number>](<original
  issue link>)```
- Then, paste the original issues **opening** text

You can then resume the conversation by replying to this new issue you have created.
