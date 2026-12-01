# Mutation testing

Line coverage says a line ran; it does not say a test would notice if the line were wrong. [cargo-mutants](https://mutants.rs) answers that: it changes the code one small way at a time (a `>` becomes `>=`, a function returns `Default::default()`, a `!` is deleted), runs the tests, and lists the changes ("mutants") no test caught.

## Running it

Install it once with `cargo install cargo-mutants` (these numbers are from 27.1).

The rules of `factory-core` are mostly tested through the command line (`factory-cli`) and the scheduler through `factory-server`, so every mutant runs the tests of the three crates. `--test-workspace=true` is not usable: it also builds `apps/desktop`, which needs the system libraries of Tauri.

```bash
# The rules: task transitions, the services, the gates.
cargo mutants --test-package factory-core --test-package factory-cli --test-package factory-server \
  -j 8 --timeout-multiplier 3 \
  -f 'crates/factory-core/src/domain/task/**' \
  -f 'crates/factory-core/src/domain/services/**' \
  -f 'crates/factory-core/src/domain/gate/**'

# The scheduler.
cargo mutants --test-package factory-core --test-package factory-cli --test-package factory-server \
  -j 8 --timeout-multiplier 3 \
  -f 'crates/factory-server/src/scheduler/**'

# The rest of the domain: value objects and the other aggregates.
cargo mutants --test-package factory-core --test-package factory-cli --test-package factory-server \
  -j 8 --timeout-multiplier 3 \
  -f 'crates/factory-core/src/domain/**' \
  -e 'crates/factory-core/src/domain/task/**' \
  -e 'crates/factory-core/src/domain/services/**' \
  -e 'crates/factory-core/src/domain/gate/**'
```

`-j` is the number of copies built and tested at once; about half the cores works. Each scope takes 2 to 5 minutes on 20 cores. Results go to `mutants.out/` (ignored by git): `missed.txt` is what to read. Add `--in-diff <(git diff main)` to test only the mutants in what a branch changed.

## Scores

The score is the share of viable mutants the tests catch; a mutant that makes the tests hang (`timeout`) counts as caught. Unviable mutants (the change does not compile) are left out.

| Scope | Viable | Before | After |
|---|---|---|---|
| `domain/task`, `domain/services`, `domain/gate` | 277 | 256 caught, 21 missed (92.4%) | 272 caught, 5 missed (98.2%) |
| `factory-server/src/scheduler` | 98 | 86 caught, 12 missed (87.8%) | 91 caught, 7 missed (92.9%) |
| Rest of `factory-core/src/domain` | 164 | 162 caught, 2 missed (98.8%) | 164 caught, 0 missed (100%) |

## What is left, and why

Every remaining mutant was looked at. None hides a rule a test should pin down: they are equivalent to the code (no input tells them apart), or only differ inside a race or on the error stream.

The rules:

- `task_runner.rs` `left -> false`, and `||` → `&&` in `left`: every way a task leaves its phase or waits on a human writes history, so the next branch (history grew) returns the task anyway. They differ only if an agent reported again in the phase it moved to, and then the run acts on it in its next pass.
- `task.rs` `Task::stall`, deleting `reported: None`: a task is only stalled when nothing was reported.
- `task.rs` `Task::next_steps`, the terminal guard → `false`: a terminal task is never blocked nor carries a report, so it falls to the last arm, which lists no outcome for a terminal phase: `[]` either way.
- `task.rs` `Task::ensure_blocked -> Ok(())`: `TaskAnswerer` only calls `Task::answer` on a blocked task, so the entity's own guard cannot be reached through the API. It stays as the entity's invariant.
- `task_runner.rs` `log_for` and `timeout` → `Default::default()` time out rather than fail: they are caught, slowly.

The scheduler:

- `note_unreadable` → `()`, and `==` → `!=` in it: it only writes to the error stream, which no test reads.
- `wait_for_starts` → `()`: `pause` and `stop` wait for a run told yes a moment before it says its agent started. Making that window wide enough to test needs a slow task store, which the wiring does not let a test inject.
- `admit`, `||` → `&&`: the queue already leaves out paused projects and tasks with a run; `admit` checks again for what changed between reading the queue and admitting.
- `may_go_on`, `&&` → `||`: marks a run as starting an agent when it does not, which only makes `pause` and `stop` wait longer for it.
- `remember_problem`, `+=` → `*=`: the counter only tells apart problems recorded while the queue was being read.
- `forget_problem` → `()`: a run that was accepted changes its task, so the next reading of the queue drops the problem anyway.

## When changing the domain

Run the scope you touched before opening a pull request, or `--in-diff` against `main`. A new missed mutant means a test can be deleted, or a line changed, without anything failing. Kill it with a test at the level the rule lives at: a command test in `factory-cli/src/cli/*.rs` for a rule of the factory, a scheduler test for the scheduler, the value object's own file for its validation. A behaviour test of a domain service is only for what no adapter can reach. If no test can tell the mutant apart from the code, add it to the list above with why.
