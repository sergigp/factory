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
  - `NextMover` and `ErrorCode` enums, mapped exhaustively.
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

## Second round

A second review of the open items was applied in the same pull request:

- **Rust:**
  - The GitHub adapter returns raw facts; the domain decides the checks state, bots, review comments and merge method under one rule.
  - The watcher reads a stopped rebase and a moved remote from git instead of downcasting.
  - The `--force` / `--slug` / `--complexity` hints are added by the API.
  - The services take their own task locks, and `Services` exposes none.
  - Session logs are located as entities, and the scheduler reads Claude usage through the port.
  - Renamed to `NextMover`, `HumanWait` and `review_wait`.
- **Rust bugs fixed:**
  - The advance text names the pull request when it moves next.
  - The findings message says verification or revise.
  - A pull request the factory merged reads merged while clean-up is blocked.
  - `factory close` refuses instead of deleting commits that are not in the merged pull request.
- **Desktop:**
  - Unknown values from a newer server degrade: unknown phases and waits show under "Other", and unknown entries are dropped.
  - The fake's phase clock pauses while blocked.
  - The cost rows add up.
  - The weak tests now prove their guard.
  - Test-only exports are gone.

## Still open

- **The watcher leaves a stopped rebase in progress.** A read finds it next instead of an error type: the one deviation from the port conventions, documented in the code.
- **Two sleeps in `http/tests.rs`** stay: one has nothing to poll, the other proves an absence.
- **No history entry for the factory's merge** while clean-up is blocked: adding one changes the history format the desktop app reads.
- **A blocked, merged task suggests `factory answer`** while its message says "close again". Both work, and `answer` is the safer one.
- **The contract suite covers only moves that need no agent.** The others are covered by the end-to-end specs.
- **Mutation scores** are measured again with `cargo mutants --in-diff` on the next change to the domain.
