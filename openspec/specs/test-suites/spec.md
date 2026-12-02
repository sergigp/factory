# test-suites Specification

## Purpose
How the project's tests are run: `scripts/run-tests.sh` (suite flags, tool checks, automatic install and build, progress and log output, exit status), the CI workflow that runs it, and the end-to-end harness (Playwright against a real `factory serve`, with a scripted fake agent and a fake `gh`). What the individual tests assert belongs to the capability they test.

## Requirements

### Requirement: Suite flags
`scripts/run-tests.sh` SHALL take one or more suite flags, which combine: `--lint`, `--rust`, `--web-ui`, `--web`, `--e2e`, `--coverage`; `--all` (lint, rust, web-ui, web, e2e, not coverage); `--ci` (the same suites as `--all`, with `CI=true`). Selected suites SHALL run in the fixed order lint, rust, web-ui, web, e2e, coverage, each once, whatever the order of the flags.

#### Scenario: Combined flags
- **WHEN** the user runs `scripts/run-tests.sh --rust --lint`
- **THEN** lint runs, then the Rust tests

#### Scenario: Coverage not in --all
- **WHEN** the user runs `scripts/run-tests.sh --all`
- **THEN** every suite but coverage runs

### Requirement: Argument errors and help
With no suite flag the script SHALL print `no suite selected: pass --all, --ci or one or more of --lint, --rust, --web-ui, --web, --e2e, --coverage (see --help)` on stderr and exit 1. An unknown argument SHALL print `unknown argument: <arg> (see --help)` on stderr and exit 1. `-h` or `--help` SHALL print the script's header documentation and exit 0.

#### Scenario: No flag
- **WHEN** the user runs `scripts/run-tests.sh`
- **THEN** the "no suite selected" message is printed on stderr and the exit status is 1

#### Scenario: Unknown flag
- **WHEN** the user runs `scripts/run-tests.sh --bogus`
- **THEN** stderr is `unknown argument: --bogus (see --help)` and the exit status is 1

### Requirement: Environment normalisation
The script SHALL export `CI=true` only with `--ci` and SHALL unset `CI` otherwise, whatever the caller's shell has. It SHALL always unset `NODE_ENV`.

#### Scenario: CI inherited from the shell
- **WHEN** the caller's shell has `CI=1` and runs `scripts/run-tests.sh --e2e`
- **THEN** the suites run without `CI` set (no Playwright retries)

### Requirement: What each suite runs
Lint SHALL run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features --locked -- -D warnings`, `shellcheck scripts/*.sh`, and the desktop app's `typecheck` and `lint` npm scripts. Rust SHALL run `cargo test --locked` over the default workspace members (core, server, command line; not the Tauri crate). Web-ui SHALL run `cargo test --locked -p factory-server --features web-ui`. Web SHALL run the desktop app's Vitest suite.

#### Scenario: Missing desktop npm script
- **WHEN** the desktop app declares no `typecheck` (or `lint`) script
- **THEN** that phase is shown as `skipped: no typecheck script` and lint goes on

### Requirement: End-to-end and coverage suites
E2e SHALL build `cargo build --locked -p factory-cli --features web-ui`, export `FACTORY_BIN=<repo>/target/debug/factory` and run `npm test` in `e2e-tests/`; without `e2e-tests/package.json` it SHALL be skipped (`no e2e suite yet`). Coverage SHALL run `cargo llvm-cov --locked --workspace --exclude factory-desktop --summary-only`, then Vitest with `--coverage` only when `@vitest/coverage-v8` is installed.

#### Scenario: No Vitest coverage provider
- **WHEN** `apps/desktop/node_modules/@vitest/coverage-v8` does not exist
- **THEN** the desktop coverage phase is shown as `skipped: @vitest/coverage-v8 isn't installed`

#### Scenario: Coverage summary
- **WHEN** the Rust coverage phase passes
- **THEN** its line shows `lines <x>, functions <y>, regions <z>` from the TOTAL row

### Requirement: Tool checks
Before anything runs the script SHALL check every tool the selected suites need and, if any is missing, print `==> missing dependencies` with one `  ✗ <problem>` line per missing tool and exit 1. `cargo` SHALL always be needed; `node` and `npm` for lint, web-ui, web, e2e or coverage; `shellcheck`, rustfmt and clippy for lint; `cargo-llvm-cov` for coverage.

#### Scenario: Several tools missing
- **WHEN** `--lint --coverage` is selected and neither `shellcheck` nor `cargo-llvm-cov` is installed
- **THEN** both are listed at once (`shellcheck not found on PATH`, `cargo-llvm-cov not found on PATH (cargo install cargo-llvm-cov)`) and nothing runs

#### Scenario: Rust components
- **WHEN** lint is selected and rustfmt or clippy is missing
- **THEN** `rustfmt not installed (rustup component add rustfmt)` or `clippy not installed (rustup component add clippy)` is listed

### Requirement: Automatic install and build
Before the suites, under a `setup` step, the script SHALL run `npm ci --include=dev` in `apps/desktop` when lint, web-ui, web, e2e or coverage is selected and its `node_modules` is stale; `npm run build` in `apps/desktop` when lint, web-ui or e2e is selected and the build is stale or was just reinstalled; and `npm ci --include=dev` in `e2e-tests` when e2e is selected and its `node_modules` is stale. Nothing up to date SHALL be redone.

#### Scenario: Stale node_modules
- **WHEN** `node_modules/.package-lock.json` is missing, older than `package-lock.json`, or `npm ls --include=dev --depth=0` fails
- **THEN** that package is reinstalled with `npm ci --include=dev`

#### Scenario: Stale front-end build
- **WHEN** `apps/desktop/dist/index.html` is missing or older than any file under `src/`, `index.html`, `package-lock.json`, `vite.config.ts` or `tsconfig*.json`
- **THEN** the front end is rebuilt

#### Scenario: Fresh worktree
- **WHEN** the script runs in a worktree with no `node_modules` or `dist`
- **THEN** it installs and builds what the selected suites need and runs them

### Requirement: Plan and progress output
The script SHALL first print a `==> plan` step with the suites to run (and those skipped), whether CI mode is on, and the log directory. Each suite SHALL print a `==> <suite>` step and one line per phase: `✓ <phase> <duration> <tests>` when it passes, `✗ <phase> <duration> FAILED` when it fails. On a terminal a spinner line SHALL show the running phase's elapsed time and progress; otherwise `  … <phase>` SHALL be printed when it starts.

#### Scenario: Test counts
- **WHEN** a cargo, Vitest or Playwright phase passes
- **THEN** its line shows its counts (`<n> passed` summed over cargo's test binaries; Vitest's `Tests` line; Playwright's `passed`, `failed`, `flaky`, `skipped` counts)

#### Scenario: Durations
- **WHEN** a phase takes 75 seconds
- **THEN** its duration is shown as `1m15s` (under a minute as `<n>s`)

### Requirement: Phase logs and failure report
Each phase's output SHALL go to its own log file, not the terminal. When a phase fails the script SHALL stop, print the failing tests each with the first lines of its error (or, when none can be picked out, the log from its first `error` line, else its last 40 lines) and `    full output: <log>`.

#### Scenario: Failing cargo test
- **WHEN** a Rust test panics
- **THEN** a line `    ✗ <test name>` is printed with up to 8 lines from its panic, then the log's path

### Requirement: Log directory and exit status
Logs SHALL go to `TEST_LOG_DIR` when set (created if missing, never removed), else to a new temp directory removed when the run passes. A passing run SHALL end with `==> all selected suites passed (<total>)` and exit 0. A failing run SHALL exit with the failing command's status and, unless its temp log directory is still empty (then removed silently), end with `==> failed (exit <code>, <total>); logs in <dir>`.

#### Scenario: Pass without TEST_LOG_DIR
- **WHEN** every selected suite passes and `TEST_LOG_DIR` is unset
- **THEN** the temp log directory is removed and the exit status is 0

#### Scenario: Failure keeps logs
- **WHEN** a phase fails
- **THEN** the log directory is kept, its path printed, and the exit status is non-zero

### Requirement: CI workflow
The `CI` workflow SHALL run on every push to `main` and every pull request, one `tests` job on `ubuntu-latest` with read-only contents permission, and a newer push to the same branch or pull request SHALL cancel the running one. It SHALL install stable Rust with rustfmt and clippy, Node from `.nvmrc` (24), and Playwright's Chromium with its system libraries when `e2e-tests/package.json` exists, then run `scripts/run-tests.sh --ci` with `TEST_LOG_DIR` under the runner's temp directory.

#### Scenario: Failure artifacts
- **WHEN** the CI job fails
- **THEN** the phase logs and `e2e-tests/test-results` are uploaded as the `test-logs` artifact

### Requirement: Node version
The project SHALL pin Node 24 in `.nvmrc`, and the desktop app and the e2e suite SHALL declare `node >= 24`. Vitest SHALL run its workers with `--no-experimental-webstorage` so Node's own `localStorage` does not shadow jsdom's.

#### Scenario: Newer Node
- **WHEN** the desktop tests run on Node 25
- **THEN** the screens use jsdom's `localStorage`

### Requirement: Desktop unit test environment
The desktop app's Vitest suite SHALL run in jsdom with `VITE_FACTORY=fake` (the fake factory, no server) and `src/test-setup.ts` as setup; its coverage SHALL include `src/**/*.{ts,tsx}` except the test setup and `src/test-support/`.

#### Scenario: No server
- **WHEN** `npm test` runs in `apps/desktop`
- **THEN** every screen talks to the fake factory

### Requirement: End-to-end harness
The Playwright suite SHALL refuse to start without `FACTORY_BIN`. Each test SHALL get its own temp directory with a `todo-cli` git repository (one empty commit on `main`), a factory home with a playbook per phase, `factory serve --listen 127.0.0.1:0` from `FACTORY_BIN`, `factory init` run in the repository, and the page's base URL set to that server.

#### Scenario: Missing binary
- **WHEN** `npm test` runs in `e2e-tests` without `FACTORY_BIN`
- **THEN** it fails with a message saying a `factory` built with `--features web-ui` is needed

#### Scenario: Isolation
- **WHEN** a test starts its factory
- **THEN** `HOME`, `FACTORY_HOME` and the state directory are inside its temp directory, `FACTORY_SERVER` is removed from the server's environment, git commits use a fixed `factory e2e` identity and the system git config is ignored

### Requirement: End-to-end project configuration
The harness SHALL rewrite the config `factory init` wrote: the agent command becomes the fake agent, each phase gets its playbook, planning's plans live in `plan/{task}` with gate check `plan written` (`test -f plan/{task}/proposal.md`), and the test command becomes `test -f feature.txt`. A config without `command = "claude"` SHALL fail the setup.

#### Scenario: Agent command swapped
- **WHEN** a test calls `useAgentCommand(<path>)`
- **THEN** the config's agent command is that path, and `useAgentCommand(null)` restores the fake agent

### Requirement: End-to-end test lifecycle
Every test SHALL fail on an uncaught page error. When a test fails, the server's and the agents' logs SHALL be attached and kept under `e2e-tests/test-results/` with its trace and screenshot. After each test the server SHALL get SIGTERM, then SIGKILL after 15 seconds, and the temp directory SHALL be removed. Tests SHALL run fully parallel in Chromium, 90 s per test, 2 retries and no `.only` under `CI`.

#### Scenario: Server never listens
- **WHEN** `factory serve` does not print `listening on http://...` within 30 seconds or exits first
- **THEN** the test fails with that reason and the server's output

### Requirement: Fake agent
The fake agent SHALL act as a real one through the `factory` command line: it reads its task (slug from the worktree's branch) and takes the next behaviour scripted for its phase in `$E2E_STATE/agent/<phase>`, one per session, else the phase's default (`plan`, `build`, `verify`, `publish`). It SHALL log every session to `$E2E_STATE/agent.log` and exit 2 without `E2E_STATE` or for an unknown behaviour.

#### Scenario: Behaviours
- **WHEN** a phase is scripted
- **THEN** planning offers `ask` (one question with two options, then `needs-human`), `plan` (commits `plan/<slug>/proposal.md` with answers, note and comment, reports done) and `skip-plan` (reports done without a plan); building `build` (commits `feature.txt`); verification `finding` (one `needs-decision` finding, then `needs-human`) and `verify` (`plan-gap` if a finding is `plan-gap`, else fixes `to-fix` findings and reports done); publishing `publish` (`gh pr create`, done); `nothing` in any phase ends without reporting

#### Scenario: Hold
- **WHEN** the behaviour is `hold`
- **THEN** the session waits until `$E2E_STATE/release-<phase>` exists (consuming it), then takes the next behaviour; after 60 seconds unreleased it exits 3

### Requirement: Fake gh
The fake `gh` SHALL be first on the server's `PATH` and keep pull requests in `$E2E_STATE/pulls/<branch>.json`. It SHALL support `gh auth status` (logged in; each call counted in `gh-auth-checks`, delayed by `gh-auth-delay-ms` when that file exists), `gh pr create --head --title [--body]` (numbered URLs `https://github.com/example/todo-cli/pull/<n>`, state `OPEN`), `gh pr view <branch> --json url,state` and `gh pr close <url>` (state `CLOSED`); anything else SHALL exit 1.

#### Scenario: Merge from a test
- **WHEN** a test calls `merge(slug)`
- **THEN** the pull request's state becomes `MERGED` and `gh pr view` reports it

#### Scenario: No pull request
- **WHEN** `gh pr view <branch>` has no file for the branch
- **THEN** it prints `no pull requests found for branch "<branch>"` and exits 1

### Requirement: End-to-end scenarios covered
The e2e suite SHALL drive the factory from the board, as a user, against the real server and binary, covering the happy path, findings, live updates and refusals.

#### Scenario: Happy path
- **WHEN** `happy-path.spec.js` runs
- **THEN** a task goes from the backlog through a question, plan approval and the agents' phases to an open pull request, is refused closing before the merge, and is closed after it

#### Scenario: Findings
- **WHEN** `findings.spec.js` runs
- **THEN** a finding decided as fix is fixed and published, and one decided as plan change sends the task back to planning

#### Scenario: Live updates and refusals
- **WHEN** `live-updates.spec.js` and `refusals.spec.js` run
- **THEN** the board follows an agent and another client without a reload; a gate that keeps failing, a refused agent start, a cancel with uncommitted work and a taken short name are each shown in words the user can act on

#### Scenario: Spec files
- **WHEN** the suite runs
- **THEN** it runs `happy-path.spec.js`, `findings.spec.js`, `live-updates.spec.js` and `refusals.spec.js` from `e2e-tests/tests/`
