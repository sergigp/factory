# Tasks

## 1. Walking skeleton

- [x] 1.1 No new types or signatures: confirm the workspace builds and all existing tests pass (`scripts/run-tests.sh --rust`)

## 2. Behaviour (TDD)

- [x] 2.1 `it_should_print_the_findings_and_how_to_decide_them`: the `decide:` hint of `factory finding list` offers `F<n>=<fix|leave|plan>`; verify the test fails on the assertion first, then passes

## 3. Infrastructure adapters (TDD)

No infrastructure adapter changes.

## 4. Verification

- [ ] 4.1 Run `scripts/run-tests.sh --lint --rust --web`; all pass
- [ ] 4.2 Manual (agent): start `factory serve --listen 127.0.0.1:<free port>` with FACTORY_HOME in a temporary directory, set up a task in `verification` with a `needs-decision` finding, run `factory finding list <task>` and assert the last line is `  decide:  factory answer <task> F1=<fix|leave|plan>`; stop the server and delete the temporary FACTORY_HOME
