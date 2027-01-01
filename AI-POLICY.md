# AI policy

AI tools are welcome here. Maintainers use them, and parts of Ratatui were written with them. What
matters is that a person who cares about the change stands behind it.

This policy covers issues, pull requests, discussions and review comments from contributors. It
doesn't apply to maintainers, who use AI tools at their own discretion. Coding agents should also
follow [AGENTS.md](./AGENTS.md).

## Work on what matters to you

Contribute because you use Ratatui: you hit a bug, an app you're building needs something, or the
docs confused you. Tell us about that, because it helps us judge the change.

Please don't pick issues at random, or have a tool scan the code for things to fix, to build up a
contribution history. A generated patch can take minutes to make and hours of a maintainer's time to
review, and that time comes from work that Ratatui's users need.

## A person must be involved

- **No automated submissions.** Don't let an agent open issues or pull requests, or post comments,
  without you. Read and edit everything before it's posted under your name. Automation that the
  maintainers set up, such as Dependabot, is the exception.
- **Review every line.** Check generated code and text for correctness and relevance before you
  submit it. It should meet the same quality bar as work written by hand.
- **Understand your change.** You should be able to explain what it does and why, and answer review
  questions yourself. Using AI to help with wording or translation is fine.
- **Stay with it.** Only open a pull request if you plan to respond to the review.

## Check before you submit

- Search the open and closed issues, pull requests and discussions, and the history of the code.
  Link to what's relevant.
- If there's already a pull request for the problem, help with that one rather than opening another.
- If the approach is still being discussed, join the discussion and wait for it to settle before
  opening a pull request.
- Keep the description short. Make the problem and the solution clear, and cut generated filler.

## Tell us what you used

End the description of your pull request or issue with a line naming the tool, its version and the
model:

```text
Assisted-by: <tool> <version> (<model>)
```

Leave AI attribution out of commits, including `Co-authored-by` lines that tools add. This isn't held
against you. It shows us where particular models and tools go wrong, so that we can improve the
guidance in [AGENTS.md](./AGENTS.md).

## Licensing

You're responsible for what you submit. Don't submit code that you know, or have reason to believe,
was copied from a source that isn't compatible with Ratatui's [license](./LICENSE).

## What happens otherwise

Maintainers may close submissions that don't follow this policy without a detailed review. If we got
it wrong, tell us how the change affects your use of Ratatui and we'll take another look.
