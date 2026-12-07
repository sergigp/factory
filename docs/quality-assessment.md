# Code quality assessment (2026-12-07)

An audit of the backend (Rust), the desktop app (TypeScript) and the tests against our conventions (DDD, hexagonal architecture, the `rust-architect` and `typescript-architect` guidelines). The mechanical, behaviour-preserving fixes it found were applied in the same branch. This file keeps what was left on purpose: the changes that need a decision first.

## Scores

| Area | Score | In short |
|---|---|---|
| Rust domain | 7.5/10 | 41 services follow the four-block layout and every entity transition is immutable. Some services read files directly, and Claude's log format is parsed in the domain. |
| Rust infrastructure, API, views | 7.5/10 | Ports and file names follow the conventions, and reads and writes have the right shape. Some business rules sit in adapters, and the `status` query orchestrates. |
| Server and command line | 7/10 | The verbs are thin and handlers take only the state they use. The scheduler holds its rules in the server, and errors are mapped from code strings. |
| Desktop app | 7/10 | The `Factory` port is split cleanly from its adapters, and logic lives in pure functions. The port is a module singleton, so tests spy on the fake. |
| Tests | 8/10 | 1185 Rust tests with 98% line coverage, 747 Vitest tests and 26 e2e tests. Names follow the convention and persistence is real. The TS tests spy on the fake, and some tests sleep. |

## Test inventory

| Kind | Where | Tests |
|---|---|---|
| Acceptance, core API | `factory-core/src/api/tests.rs` | 204 |
| Acceptance, CLI verbs | `factory-cli/src/cli` | 216 |
| Acceptance, HTTP routes | `factory-server/src/http/tests.rs` | 119 |
| Acceptance, scheduler | `factory-server/src/scheduler/tests.rs` | 95 |
| Behaviour (domain services) | watcher, task runner, readiness | 97 |
| Value objects and domain | `factory-core/src/domain` | ~140 |
| Views | `factory-core/src/views` | 60 |
| Infrastructure | core, transports, server | 218 |
| Process level | `factory-cli/tests` | 17 |
| Desktop (Vitest) | components 369, pure functions 253, API client 82, fake 26, hooks 17 | 747 |
| End to end (Playwright) | `e2e-tests/tests`, 15 specs | 26 |

Rust has 25.7k lines of production code and 38.1k of tests. TypeScript has 11.4k of production code (2.2k of it the fake and its seed) and 10.7k of tests.

## Needing a decision

### Rust domain

- **File access from the domain.** `TimelineFinder` and `TaskRunner` call `infrastructure::shared::text_files` directly, and services take the concrete `TaskLocks` and `FactoryPaths`. A session-log port would make these fakeable.
- **Claude Code's log format is parsed in the domain** (`agent/claude_usage.rs`, `agent/usage_window.rs`, `task_log/session_usage.rs`, `task_log/timeline.rs`). It belongs in an adapter behind that same port.
- **CLI wording in entities and errors.** `Task::next_steps` and `report_command` build `factory …` command lines, and errors name verbs and flags. This is probably intended product wording.
- **`Task::waits_on()` returns a `&'static str`.** It should be an enum. The server re-declares `HUMAN`/`AGENT`/`PULL_REQUEST` in 4 files because views expose it as a `String`.
- **Behaviour tests where acceptance tests should be.** There are 52 on `PullRequestWatcher`, 32 on `TaskRunner` and 10 on `ReadinessChecker`, and they assert on `api::error::ApiError`. At minimum, assert on `TaskError`.
- **Long public operations.** `CommentRecorder::record` is about 50 lines, `RouteSetter::set` about 27 and `TaskAnswerer::answer` about 21.
- **Entity guards repeated in services.** `comment_recorder::ensure_revising` re-implements `Task`'s phase and waiting checks.

### Rust infrastructure and API

- **`api/queries.rs` `status()` holds rules.** It applies the review-round cap, counts waiting comments and decides the next step. This belongs in a domain service.
- **Queries that skip ports.** `plan`, `logs` and `log` read files through `text_files`. The path-safety rule is duplicated with `FilePlanRepository`.
- **`api/commands.rs` orchestrates.** `add` with `number_unnumbered`, `backfill_usage` and `title` each run several steps, because the lock methods are public on `Services`.
- **Rules inside adapters:**
  - `TomlConfigRepository::find` enforces project invariants.
  - `ShellCheckRunner` decides that a missing worktree means a failed check.
  - The GitHub adapter decides the overall checks state, which logins are bots and the merge method.
  - `RebaseStopped` is downcast by the watcher.
- **`GithubPullRequestRepository::find_review`** is 108 lines with the mapping inline.
- **`api/tests.rs` is 6.8k lines** with helpers mixed between the tests. It should be split per verb group.

### Server and command line

- **The scheduler's rules live in the server.** Queue order, admission, pauses, the usage limit and problems all sit in `scheduler/mod.rs` (1.1k lines), and `Pauses` and `QueueOrder` are domain types in the server crate. Move them to the core, or at least split the file into queue, problems, pull_request_watch and run.
- **Orchestration in handlers.** The `cancel` handler halts, cancels and records a problem. `followed()` chooses which log to follow. `factory.rs` decides which events re-title a task.
- **Error mapping matches code strings.** `http/error.rs` uses `ends_with("not-found")` with a catch-all `_ => 409`, so any new core code silently becomes 409. Core should export the codes as an enum or as constants.
- **Loosely typed handler shapes.** Handlers return `Json<Reply>` (an untagged enum), not the concrete view, and one 15-field `RequestQuery` serves every route.
- **Test helpers that chain.** `scheduler_over` → `scheduler_hosted` and `serve` → `serve_scheduling` → `serve_with` look like the builder chains the conventions forbid, or the allowed constructor helper.
- **Fixed sleeps.** `http/tests.rs` sleeps for 600 ms and 300 ms.
- **Projections instead of whole values.** `cli/run.rs` and the `blocked()`/`phases()` helpers compare projected fields. The whole `TaskView` carries fields that depend on agent timing.

### Desktop app

- **The port is a module singleton** (`current-factory.ts`). About 20 UI files import it, and the production bundle ships the fake with its 616-line seed. A `FactoryContext` would inject it.
- **Tests spy on our own fake.** 41 `vi.spyOn`/`mockResolvedValue` calls, plus `vi.fn` and `toHaveBeenCalledTimes`. Removing them needs a fake that can be seeded per test, made to fail, and records its calls.
- **`vi.mock("mermaid")` in `test-setup.ts`.** The `MermaidLibrary` seam already exists, so it could be injected instead.
- **The fake runs on real time.** It answers after 150 ms (1.5 s for checks), uses the real clock, and is shared with demo mode.
- **The compiler and linter are not strict enough.** `tsconfig` has no `noUncheckedIndexedAccess`, and lib is ES2020, so `toSorted` and `at` are unavailable. ESLint has no type-aware rules such as `no-floating-promises` or `switch-exhaustiveness-check`.
- **Internal code uses `null` alongside `undefined`.** The wire DTOs legitimately use `null`; the internal `null` reaches public types such as `Refusal.code` and `SessionSummary`.
- **File organisation:**
  - `board/task-text.ts` (542 lines) mixes concepts.
  - `useBoard.ts` holds 5 hooks.
  - Hook files are camelCase.
  - `fake-factory` imports `task/plan-files`, so an adapter depends on the UI.
  - `http-factory` and `fake-factory` keep their own `messageOf`, because `api/` must not import `app/`.
- **Wire types are cast with `as T`.** There is no contract test that the fake behaves like the server.

### Tests and docs

- **Missing direct tests:**
  - `archive_stats_view` Display is 46% covered.
  - `process.rs` and `agent_host.rs` have no tests of their own.
  - On the TS side: `usage.ts`, `MarkdownEditor`, `ImageDrop` and the `useActivity`, `useArchive` and `useApproval` hooks.
- **Stale mutation scores.** The scores in `docs/mutation-testing.md` need a fresh `cargo mutants` run on `domain/task_log` and readiness.
- **Unchecked e2e coverage of routes.** Nobody has checked that every route the UI calls is exercised by an e2e spec.
