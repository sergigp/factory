# Mutation testing

Line coverage says a line ran; it does not say a test would notice if the line were wrong. [cargo-mutants](https://mutants.rs) answers that: it changes the code one small way at a time (a `>` becomes `>=`, a function returns `Default::default()`, a `!` is deleted), runs the tests, and lists the changes ("mutants") no test caught.

## Running it

Install it once with `cargo install cargo-mutants`.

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

`-j` is the number of copies built and tested at once; about half the cores works. Results go to `mutants.out/` (ignored by git): `missed.txt` is what to read. Add `--in-diff <(git diff main)` to test only the mutants in what a branch changed: that is the usual run. The whole scopes above are for a wider look; their paths follow the crates' layout, so check them when it changes.

The score is the share of viable mutants the tests catch; a mutant that makes the tests hang (`timeout`) counts as caught, and an unviable one (the change does not compile) is left out. No scores are kept here, since they go stale with every change: they are measured with `--in-diff` on the code being changed, and a pull request that changes the rules says what it found.

## When changing the domain

Run it with `--in-diff` against `main` before opening a pull request that changes the domain or the scheduler. A new missed mutant means a test can be deleted, or a line changed, without anything failing. Kill it with a test at the level the rule lives at: a command test in `factory-cli` for a rule of the factory, a test through the core's API for what a run or a pull request watch does, a scheduler test for the scheduler, the value object's own file for its validation. A domain service is tested through the API, not on its own. If no test can tell the mutant apart from the code (it is equivalent, or differs only inside a race or on the error stream), say so, with why, in the pull request.
