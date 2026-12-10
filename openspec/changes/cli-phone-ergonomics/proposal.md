## Why

The factory CLI is meant to be used from a phone over SSH, to see how tasks go and answer quick questions, but today it is built for agents: long slugs to type, `status` that puts what matters off screen, answers with quotes and `=`, no way to watch an agent without starting it, and wide output.

## What Changes

- Every task argument accepts the task number (`29`, `#29`) or the slug; the CLI resolves numbers from the task list and the archive.
- Leaving out the task (on verbs where it is the only required positional) on a terminal with `fzf` installed opens fzf over the open tasks; otherwise the usual usage error. `--json` never opens fzf.
- **BREAKING** `list` shows open tasks only; `--all` now adds the ended ones of the last 3 days instead of listing every project (the server's `GET /tasks` stays). One short row per task: `#29  planning  needs you · 18m  <title>`.
- `status` is short by default: title, phase, who it waits on and since when, blocked reason, PR, open questions and findings, last 5 activity lines, the human next commands with the number; `--full`, `--cost`, `--all` add details.
- `answer <task>` with no answers on a terminal asks each open question and finding decision through fzf, then a comment, and sends one answer. Argument answers keep working.
- **BREAKING** human verbs (`add`, `edit`, `plan`, `build`, `feedback`, `answer`, `approve`, `route`, `close`, `cancel`, `run <task>`) print one or two lines instead of the full task view; `--json` unchanged.
- New `show <task> [doc]`: a task's documents (request, proposal, design, specs, tasks, questions, findings, pr) as Markdown.
- New `attach <task>`: follows the agent at work through the existing log stream, one short line per transcript entry, without starting or stopping anything.
- Agent-only verbs are hidden from the top-level help; short one-line help for human verbs.
- Relative times in human output (`history`/`log` keep absolute stamps with `--absolute`), output that fits ~60 columns and wraps to the terminal width, colour only on a TTY without `NO_COLOR`.
- New dependency: `terminal_size` (terminal width over SSH); `chrono` moves from dev- to normal dependencies of the CLI.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `cli`: task numbers, fzf picking, `list` default and rows, short `status`, interactive and terse `answer`, terse human verbs, `show`, `attach`, hidden agent verbs, relative times, width and colour; `question list`/`finding list` take an optional task; `run <task>` prints the terse line; `list --all` no longer lists every project nor works outside a repository.
- `task-lifecycle`: `factory list` returns open tasks and `--all` adds the ended ones; list rows as `cli` says; "List every project" removed from the CLI (`GET /tasks` unchanged).

## Complexity

**Level:** high · seven areas of the CLI at once (new verbs, an fzf adapter, a log stream reader, a transcript renderer, new text for most human verbs) and many existing text tests rewritten.

## Evidence

A terminal session at ~60 columns showing before/after output of `list`, `status`, `answer` (interactive, with fzf) and `attach` following a running agent.

## Manual checks for the reviewer

- From a phone over SSH (herdr), run `factory list`, `factory status`, `factory answer` and `factory attach` on a real task: the real phone terminal's width, fzf's touch use and the colours on its theme are visual judgement no tool reaches.
