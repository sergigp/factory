# Prompt: error codes in the CLI's JSON

Paste this into a fresh session at the repository root.

---

The desktop app (`apps/desktop`) calls the `factory` binary with `--json`. When a command is refused, the binary prints `{ "error": "<message>" }` and exits 1. The message is written for someone at a terminal ("pass --force", "drop the task with `factory cancel …`"), and it is all the app gets, so the app cannot tell one refusal from another: it can only print the message.

Give every refusal a stable code. Make the change in `crates/factory-core` and `crates/factory-cli`, following the `rust-architect` skill. Do not touch `apps/desktop` or the agent skills.

## What to build

With `--json`, a failed command prints:

```json
{ "error": "<the message, unchanged>", "code": "<kebab-case-code>" }
```

- **One code per kind of refusal**, derived from the error's variant, never from its text. Every variant of `TaskError`, `AnswerError`, `QuestionError`, `FindingError`, `ProjectError`, the playbook errors and `ValidationError` gets one. Read the enums for the full list; do not work from the examples below alone.
- **The code belongs to the error in the core** (a `code()` method on each error enum, or one small trait they implement), not to a `match` in the CLI. `CliError` carries the code next to the message, and `main.rs` prints both.
- **Messages do not change.** Not a word. Plain-text output (without `--json`) does not show the code.
- **Codes are a contract.** Once written they are not renamed. Say so in a doc comment where they are defined.
- **A wrapped error keeps the code of what it wraps** (`FindingError::Task(cause)` reports the task error's code).
- **Anything unexpected** (`Infrastructure`, an `anyhow` failure, a failed git or `gh` call) has the code `internal`.
- **The process exit code stays as it is**: 0 on success, 1 on any failure, including a failed `gate` and an `advance` that did not move the task. Those two print their normal view, not an error object, and get no code.

## The codes the app already expects

`apps/desktop/src/api/factory.ts` has the type (`RefusalCode`). These three must be spelled exactly so:

| Code | Error |
|---|---|
| `work-would-be-lost` | `TaskError::WorkWouldBeLost`: the cancel dialog then offers to discard the work |
| `pull-request-not-merged` | `TaskError::PullRequestNotMerged`: for the app "not merged yet" is an answer, not an error |
| `already-exists` | `TaskError::AlreadyExists`: shown in the new task form |

For the rest, name each after its variant in kebab-case (`not-found`, `illegal-move`, `not-blocked`, `blocked`, `already-running`, `not-ready-to-run`, `not-initialised`, `no-agent-works`, …). Where two enums would produce the same code for different things, qualify the less central one (`project-not-found`).

## Also

- A table of every code and when it happens in `README.md`, under the commands, with one line saying the codes are stable and the messages are not.
- Clap's own failures (an unknown flag, a missing argument) stay as clap prints them. Out of scope.

## Done when

- `cargo build`, `cargo test` and `cargo clippy -- -D warnings` pass at the workspace root.
- A test per error enum proves every variant has a code and no two variants of one enum share one (iterate the variants, or a `match` with no wildcard arm so a new variant does not compile without a code).
- Tests through the CLI for the three codes above: cancel with uncommitted files, close with an unmerged pull request, add with a taken name. Each asserts the whole JSON object.
- A test that an infrastructure failure prints `"code": "internal"`.
- Without `--json`, the output of a refused command is byte for byte what it was.

## Not in scope

- Rewording any message.
- Different process exit codes per error.
- Changes to `apps/desktop`.
