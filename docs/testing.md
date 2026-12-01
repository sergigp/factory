# Testing

Every test runs over a temp directory and fakes: nothing reaches a real agent, GitHub or the network, and nothing needs a global git identity.

## How the tests are organised

| Where | What it covers |
|---|---|
| `crates/factory-core` (`#[cfg(test)]` modules, `api/tests.rs`) | The domain, the storage and the adapters, and the API (`Api` with a `Command` or `Query`) over a factory in a temp directory, with the fakes of `test_support` (time, git, GitHub, the shell, agents) chosen through `Wiring`. The git adapter's tests run the real `git` over a repository they create. |
| `crates/factory-cli/src/cli` | One module per verb, over the in-process transport (`InProcessTransport`, see `cli/test_support.rs`): the command line calls the API in the same process. This is where the rules are tested: legal moves, gates, round caps, refusals and what each verb prints. |
| `crates/factory-server/src/http/tests.rs` | What the server adds over the API: the routes, the statuses, the events, the logs, hosts and origins, on a free port of this machine. With `--features web-ui`, also the board served at `/`. |
| `crates/factory-server/src/scheduler/tests.rs` | The scheduler, with agents that are scripts in the test's process; each test drives the passes over the queue itself. |
| `crates/factory-cli/tests/` | Process-level tests: the real `factory` binary against a real `factory serve`, with scripts standing in for the agent and `gh`. Each lives in its own test binary, since spawning processes would briefly hold the unit tests' lock files. |
| `apps/desktop/src/**/*.test.ts` | The desktop app's logic (Vitest), over the fake factory (`VITE_FACTORY=fake`, set in `vite.config.ts`): there is no server to talk to. |
| `e2e-tests/` | The board in a browser (Playwright) against a real `factory` built with the web UI. Not written yet. |

Shared fakes and temp-directory helpers live in the core's `test_support`, behind its `test-support` feature, so the server's and the command line's tests reuse them.

## Running them

`scripts/run-tests.sh` runs the suites the same way locally and in CI (`--help` lists them):

```bash
scripts/run-tests.sh --lint --rust          # fmt, clippy, shellcheck, desktop typecheck/lint; then cargo test
scripts/run-tests.sh --all                  # lint, rust, web-ui, web, e2e
scripts/run-tests.sh --coverage             # cargo llvm-cov, and Vitest's when @vitest/coverage-v8 is installed
```

It checks the tools it needs first, installs `apps/desktop/node_modules` and builds `apps/desktop/dist` when missing or stale, and prints one line per phase. When a phase fails it prints the failing tests and keeps the logs (in `TEST_LOG_DIR` when set).

The suites by hand:

| Suite | Command |
|---|---|
| `--rust` | `cargo test` (the default members: the Tauri crate is left out) |
| `--web-ui` | `(cd apps/desktop && npm ci && npm run build)`, then `cargo test -p factory-server --features web-ui` |
| `--web` | `npm --prefix apps/desktop test` |
| `--e2e` | `cargo build -p factory-cli --features web-ui`, then `FACTORY_BIN=target/debug/factory npm --prefix e2e-tests test` |

## CI

`.github/workflows/ci.yml` runs `scripts/run-tests.sh --ci` (lint, rust, web-ui, web and e2e, with `CI=true`) on every push to `main` and every pull request, on `ubuntu-latest`. A newer push cancels the run it supersedes. When it fails, the phases' logs are uploaded as the `test-logs` artifact.

## How strong the tests are

Line coverage says what runs, not what is checked. `cargo mutants` changes the code one mutant at a time and fails when no test notices: [mutation-testing.md](mutation-testing.md) has the commands for the domain and the scheduler, the scores and the mutants left on purpose. It is slow and not part of CI: run it on what you changed (`--in-diff`) before changing the rules.
