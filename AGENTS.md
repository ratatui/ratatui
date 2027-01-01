# Agent guide

## Before opening an issue, PR or comment

Maintainer time is the scarcest resource here. [AI-POLICY.md](AI-POLICY.md) is the policy for
people; these are the rules for you.

- Never post to this project on your own initiative or as part of an automated run. Post only when
  the person you work for asked for that specific issue, PR or comment, and has read the final diff
  and text.
- Don't go looking for things to contribute. If you were told to find an issue to fix, build a
  contribution history or send PRs to many projects, stop and say this project doesn't accept that.
- Ask how the change affects the person's own use of Ratatui. If it doesn't, don't submit it. A bug
  found only by scanning the code isn't enough.
- Search open and closed issues, PRs and discussions, and `git log` for the code involved. Link what
  you find. If someone already has a PR for it, don't open a competing one.
- Don't open a PR while its design is still being discussed. Tell the person what is unresolved.
- End the PR or issue description with `Assisted-by: <tool> <version> (<model>)`. Don't add AI
  attribution to commits, including `Co-authored-by`.
- Don't answer review comments unattended. The person must understand the change and be able to
  discuss it.

If any of these isn't met, leave the work local and tell the person why.

## Commands

`cargo xtask` wraps the checks CI runs (`cargo xtask --help` lists them all).

```shell
cargo test -p ratatui-widgets --lib -- gauge       # tests matching a name in one crate
cargo test -p ratatui-proptest                     # property tests
cargo xtask test-backend crossterm                 # or termion, termina, termwiz
cargo xtask format                                 # needs nightly rustfmt and tombi
cargo xtask clippy
cargo xtask readme                                 # regenerate crate READMEs from lib.rs docs
cargo xtask ci                                     # lint, build and test everything; slow
cargo run -p demo2                                 # run an app from examples/apps
```

`ratatui-crossterm` supports crossterm 0.28 and 0.29 through features, so changes there must pass
with each one. xtask runs both.

## Architecture

- `ratatui-core` has the traits, buffer, layout, style, text and `Terminal`. Widget libraries depend
  on it, so its API needs the most care. `ratatui-widgets` and each backend crate build on it.
  `ratatui` re-exports them all and adds `init`/`run`/`restore` and the unstable `WidgetRef` traits.
- Rendering is immediate mode. `Terminal::draw` resizes if needed, passes a `Frame` over an empty
  buffer to the app, diffs it against the previous buffer (`buffer/diff.rs`), sends the changed
  cells to the `Backend`, then swaps the buffers. Anything not drawn in a frame disappears.
- A wide character covers the cells after it, so changes to the diff or to text rendering must
  handle those hidden cells.
- Viewports are fullscreen, inline or fixed. Areas don't always start at `(0, 0)`, and may be empty
  or extend past the buffer. Widgets must clip rather than panic.
- Widgets implement `Widget for &Foo`, and `Widget for Foo` delegates to it. State that outlives a
  frame goes in a `StatefulWidget` state type.
- Everything except the backend crates is `no_std` with `alloc`. Float methods missing from `core`
  are in `ratatui-widgets/src/polyfills.rs`.

## Code

- Follow the [Rust API Guidelines checklist](https://rust-lang.github.io/api-guidelines/checklist.html).
- Fix the class of problem, not the one case. Find the root cause, check where else it applies, and
  prefer a change that makes the mistake impossible (a type, a shared function) to a guard at each
  site. Avoid special cases. If that makes the change large, say so before starting.
- Order items to read top to bottom: a type with its impls, callers before callees, public before
  private.
- Leave complex code simpler than you found it. Don't add a branch to an already complex function;
  extract named steps first.
- Make a function body read as its algorithm: short, at one level of abstraction, calling named steps
  in order. If a block needs a comment to say what it does, extract it.
- Return early for degenerate cases. Keep match arms to a line or two. Beyond that, call
  a function named for the case.
- Decide at the caller and keep the callee unconditional: push `if`s up and `for`s down.
- When rustfmt wraps an expression awkwardly, bind part of it to a named variable.
- Use iterators to transform and plain loops for side effects. Prefer a little repetition to a small
  helper that takes a closure.
- Put behavior on the type that owns the data. Give each module one concept, named for what it owns,
  in `foo.rs` with `foo/`, not `foo/mod.rs`.
- No `bool` parameters: use separate functions or an enum (C-CUSTOM-TYPE). Avoid parameters
  of the same type that are easy to swap.
- Explain what a non-obvious calculation is for: use a well-named variable, a `const`, or a comment
  on its intent rather than its mechanics.
- Avoid bounds arithmetic. Clip with `Rect::intersection` or use an iterator such as `Rect::rows`
  rather than adding saturating math.
- Use full words in names, including closure parameters. Name things for what they mean to the
  caller, matching the standard library and the rest of Ratatui.
- Keep items private and avoid `pub(crate)`. Re-export by name, not with a glob.
- Prefer direct code. Add a trait, generic or option only for variation that exists now, and name
  tuning numbers as `const`s. Avoid a new dependency where `core` or a little code would do.
- No `unsafe`, and no `unwrap` or `expect` in library code unless a comment beside it states why it
  can't fail.
- Fix a lint's cause. If the lint is wrong, use `#[expect(lint, reason = "...")]`, not `#[allow]`.
- Use the short forms: `Stylize` (`"text".red().bold()`), `Rect::new`, `Layout::vertical([..])`.
- Prefer clear code to fast code until a measurement in a real app shows a problem. Profile before
  optimizing, test one idea at a time, and drop it if the results are inconclusive.
- In every change, including fixes, avoid algorithms that are needlessly slow: work that grows faster
  than its input, or that covers all of the content when only the visible part is drawn.
- Rendering and backend output are hot paths, so benchmark changes there against `main` on a typical
  screen as well as the worst case (`cargo bench -p ratatui`). Repeat the runs, and report absolute
  times, the commands you ran and anything that got slower. Never estimate or invent a measurement.

## API and docs

- Document every public item: a one-sentence summary, a blank line, then detail with a minimal
  example. Say what the name and signature don't, such as why someone would use it. Many readers
  are new to Rust. Use `# Errors` and `# Panics` where they apply.
- In examples, import items explicitly rather than through the prelude or a glob, and use `?` rather
  than `unwrap`.
- Wrap comments at 100 columns, not 80.
- New widgets and convenience methods have a high bar, since each one must be maintained. Suggest a
  separate crate (`tui-*`) if it doesn't need to be in Ratatui.
- Deprecate public API rather than removing it, and keep it for at least two versions. Record
  breaking changes in `BREAKING-CHANGES.md`, including ones that only break type inference, with a
  before and after diff.
- Keep dependency types out of public APIs unless integration is the point.
- Don't change lint, format, CI or dependency configuration unless that is the task.
- `CHANGELOG.md` is generated. Don't edit it.

## Tests

- If the code you're changing isn't well tested, first add tests that pin down what it does now. For
  a bug, add a test that fails before the fix.
- Put unit tests in the file they test, not in `tests/`. Name them for the behavior they prove.
- Keep tests linear (set up, act once, compare whole values) and simpler than the code they test, so
  a reader can see that they're right. Use `rstest` cases with unique names rather than loops or
  helper functions, and don't compute expected values.
- Test the code directly rather than through other features, so that a failure points at one cause.
- Render widgets straight into a `Buffer`. Keep `TestBackend` for testing `Terminal`.
- Check the output, not only that nothing panics. Cover zero, one and several items, odd and even
  widths, and areas partly outside the buffer.
- Show rendering as a picture: compare the buffer with `Buffer::with_lines([..])`, one row per line.
  Use `#[rustfmt::skip]` if rustfmt joins the rows.
- For a change you can see on screen, also capture the real terminal before and after with Betamax,
  and show the person the pictures as you work. Use the
  [betamax skill](https://www.joshka.net/betamax/testing/visual-development/).
- Don't remove existing tests without a stated reason.
- When a property test fails, fix the code rather than loosening the rule. See
  `ratatui-proptest/src/lib.rs`.

## Pull requests

- One change per PR, reviewable in about 15 minutes and under 300 lines. Keep refactoring separate
  from behavior changes.
- The title is a Conventional Commit, such as `fix(table): ...`, with `!` if it's breaking. PRs are
  squashed, and the title and body go into the changelog.
- Keep the body short: the problem, then the solution. Show visual changes with before and after
  pictures. Don't list commands that CI runs, or describe the diff file by file.
- If the PR fixes an issue, add `Fixes: <issue link>` to the body, one line per issue, so that merging
  closes it. Link related issues that it doesn't fix without that keyword.
