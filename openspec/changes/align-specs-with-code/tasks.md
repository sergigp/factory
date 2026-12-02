## 1. Walking skeleton

- [x] 1.1 Nothing to create or wire: the change adds no types, ports, routes or verbs. Confirm that the workspace builds and the existing suites pass (`scripts/run-tests.sh --lint --rust --web`) before the first cycle.
- [x] 1.2 In `openspec/specs/project-setup/spec.md`, change the Purpose's "(keys, defaults, overrides)" to "(keys and defaults)".

## 2. Behaviour (TDD)

- [x] 2.1 `it("should disable Start planning and list the missing items while the project is not ready")`: the task screen's side disables "Start planning" and lists the project's missing items under it.
- [ ] 2.2 `it_should_refuse_an_unknown_decision_word_before_checking_the_task_is_blocked`: `invalid-input` comes before `not-blocked` (regression).
- [ ] 2.3 `it_should_refuse_an_empty_answer_with_decisions_pending_while_findings_wait`: a comment-only answer on a task in verification that is not blocked, with a finding waiting for a decision, gets `decisions-pending` (regression).
- [ ] 2.4 `it_should_give_agents_the_first_local_address_in_listen_order`: `0.0.0.0:7777` then `127.0.0.1:7778` gives `http://127.0.0.1:7777` (regression).

## 3. Infrastructure adapters (TDD)

None: no adapter changes.

## 4. Verification

- [ ] 4.1 `scripts/run-tests.sh --lint --rust --web --web-ui`
- [ ] 4.2 `openspec validate --specs` and `openspec validate align-specs-with-code --type change`
- [ ] 4.3 Manual (agent): start `factory serve --listen 127.0.0.1:<free port>` with `FACTORY_HOME` in a temporary directory and `factory init` a scratch repository with no playbooks declared. Add a task, open it on the served board with the Playwright MCP browser, and check that "Start planning" is disabled and the missing playbooks are listed under it. Stop the server and delete the temporary `FACTORY_HOME`.
