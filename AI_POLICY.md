# AI Policy

<!-- MKDOCS_SPLIT: ai-policy.md -->
This documents the OpenQMC policy on contributions made with AI coding tools. It follows the ASWF [AI-assisted development](https://tac.aswf.io/best_practices/ai_dev.html) guidance.

You can use AI tools to help write code, tests, and documentation. Agents read the project rules in `AGENTS.md`.

## Responsibility

* The human who submits a pull request is its author, and is fully responsible for it, whatever tools they used.
* Understand everything you submit, and be able to explain and change it. Don't submit code you haven't read.
* Sign the [DCO](https://github.com/AcademySoftwareFoundation/tac/blob/main/process/contributing.md#contribution-sign-off) yourself, with your own name and email.
* The same quality bar applies to every contribution. "The AI wrote it" isn't an explanation.

## Disclosure

If an AI tool materially helped with a change, such as drafting code, designing the approach, or finding a bug, add an `Assisted-by` line to both the commit message and the pull request description:

```
Assisted-by: Tool / Model
```

For example, `Assisted-by: Claude Code / claude-opus-5-5`. In a commit message, put the line after a blank line and before `Signed-off-by`, not as the last line. GitHub drops a final block of `Key: Value` lines from the pull request description.

You don't need to disclose autocomplete, spell checking, mechanical refactors, research, or questions about the code.

## Interaction

* Talk to the community yourself. Don't let an agent open pull requests, or comment on issues and pull requests, on its own.
* AI review is welcome as extra input, but it can't approve or merge a pull request.
* Committers may close low-effort or unexplained submissions without review.
<!-- MKDOCS_SPLIT_END -->
