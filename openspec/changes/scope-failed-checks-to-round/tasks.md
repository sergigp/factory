# Tasks

## 1. Walking skeleton

- [x] 1.1 No new types or signatures (design.md has no ## Types & Signatures): confirm the workspace builds and existing tests pass, and commit nothing if nothing changed

## 2. Behaviour (TDD)

- [x] 2.1 `it_should_show_the_checks_of_a_failed_gate_after_a_stall_in_the_same_phase`: a stall after a gate failure in the same phase keeps showing that gate's checks (expected regression test)
- [ ] 2.2 `it_should_not_show_the_checks_of_an_earlier_phase_after_a_stall`: `failed_checks` ignores `gate failed` entries from before the task entered its phase
- [ ] 2.3 `it_should_not_show_the_checks_from_before_an_answer_after_a_stall`: `failed_checks` ignores `gate failed` entries from before the last `answered`

## 3. Infrastructure adapters (TDD)

- [ ] 3.1 None: no adapter changes

## 4. Verification

- [ ] 4.1 Run `scripts/run-tests.sh --lint --rust --web`; all pass
- [ ] 4.2 Manual (agent): with FACTORY_HOME in a temporary directory, initialise a throwaway project, seed a task in `verification` whose history has `gate failed: lint` in `building`, the move to `verification` and an `agent stalled` (`failed_gates` 1); `factory status <task>` shows no `failed on:` line and `--json` has `failed_checks` null; then delete the temporary FACTORY_HOME
