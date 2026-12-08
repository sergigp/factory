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

## What was done

Every finding marked "do it" or "fix it" in the review of this file was applied in PR #65, through three branches merged into `code-quality`:

- **Rust:**
  - `WaitingFor` and `ErrorCode` enums, mapped exhaustively.
  - A session-log port with Claude's log parsing in its adapter, and queries through ports.
  - `TaskStatusFinder`, plus the cancel, followed-log and re-titling decisions, in core.
  - Project invariants, missing worktrees and the merge method decided in the domain.
  - Services use `Task`'s guards, and next steps are a `NextStep` enum.
  - The add, number, backfill and title flows live in domain services, and `CommentRecorder::record` reads as steps.
  - The behaviour tests now enter through the API.
  - `api/tests` is split per verb group, and the scheduler is split per concern while staying in the server.
  - Handlers return typed views, with one query struct per route.
  - The test helper chains are gone, and an `eventually` helper replaces the polling sleeps.
  - New direct tests cover the archive stats display, `process` and `agent_host`.
- **Desktop:**
  - Strict index access, the ES2023 lib and type-aware lint rules.
  - The port is injected through a `FactoryContext`, so the fake stays out of the production bundle.
  - The fake can be seeded, failed and timed per test, so no spies or module mocks remain.
  - `undefined` for absence internally.
  - One concept per file, with kebab-case hooks.
  - Wire types are validated with Zod, and a contract suite runs against the fake and the real server.
  - New tests cover the missing modules, and end-to-end specs cover every route the app calls.
- **Docs:** dev notes removed, one home per topic, and stale facts fixed.

Kept on purpose:
- The scheduler stays in the server.
- The projections in `cli/run.rs` stay, because the agent timing fields are nondeterministic.
- `RouteSetter::set` and `TaskAnswerer::answer` stay as they are.

## Still open

### Rust

- **GitHub adapter, partly done.** Only the merge method moved to the domain. Three rules remain in the adapter: the overall `ChecksState`, which logins are bots, and which reviews become comments.
  - Moving them exactly needs GitHub's raw check vocabulary in the domain, and changes about 29 test constructions.
  - `checks_of` and `result_of` disagree on edge cases: an unknown conclusion, an empty row, in-progress with a failed conclusion, and an empty name.
- **`RebaseStopped` downcast, kept.** No state is left for a later read to return as an entity. An outcome type would go against the port conventions.
- **Two sleeps in `http/tests.rs`, kept.**
  - The 600 ms one waits for the follower's first read. Removing it needs a hook in `log_stream::follow`.
  - The 300 ms one proves that nothing more happens.
- **CLI hints still in the domain:**
  - `CANCEL_REMEDY` ("pass --force"), which is also recorded as the supervisor problem.
  - The `--slug` and `--complexity` hints inside `ValidationError`, which would need typed variants.
- **Lock methods still public on `Services`.** `on_task` wraps about 15 commands in a task lock, `comment_on` takes the creation lock, and `remove` calls `forget_lock`.
- **The session-log port is not fully entity-shaped.** `SessionLogRepository::locate` returns a `PathBuf`, and the scheduler still calls the adapter's `find_claude_usage(path)` directly.
- **Bug: `whose()` in `views/advance_view.rs`.** It matches `"reviewer"`/`"factory"`, which are never produced, and has no pull-request case, so a task waiting on its pull request reads "nobody's". The fix is to take `WaitingFor`, which changes the output.
- **Naming.** `WaitingFor` (who moves next) sits next to `WaitingOn` and `Task.waiting_for: Option<ReviewWait>`.
- **Wording.** The `not-in-verification` error message still says findings belong to verification only, but revise records them too.

### Desktop

- **Unknown enum values fail loudly.** A phase or status the app doesn't know makes the read fail, so a newer server would break an older app instead of degrading.
- **The contract suite covers only moves that need no agent.** Answers, findings, merge, route, gate, logs and comments are covered by end-to-end specs only.
- **The fake's `phase_clock`** doesn't pause while blocked, as the server's does.
- **`usage.ts`:** sessions of a cancelled phase add to the total but get no row. A test pins this.
- **Weak tests.**
  - The `use-archive` stale-answer test doesn't prove the guard.
  - Two `App.notifications` tests depend on the Board tab carrying a count.
- **Possible bug.** The pull request card still says "Open" after the factory merged the pull request and got blocked cleaning up.
- **Exports only tests use.** `phaseEnteredAt` and `planFileLabel` are exported but used only by their tests.

### Tests

- **Mutation scores** are measured again with `cargo mutants --in-diff` on the next change to the domain.
