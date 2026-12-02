## Review

- "Start planning" on the task screen: disable the button and list the missing items under it when the project is not ready, as the board card already does. This is the only code change.
- Server address, `answer` refusal order and the stale text: fix the spec to match the code, not the code to match the spec. For the address, both choices reach the same server on this machine.
- New/changed public types and ports: none.
- HTTP API, CLI or stored-file format changes: none.
- The `project-setup` Purpose line ("overrides") is edited directly in the main spec, because a delta cannot change a Purpose.
- Out of scope: the duplicated requirements between capabilities (task-lifecycle/worktrees close and cancel, agent-runs/project-readiness order of checks).
- The Rust tests below cover spec scenarios that the code already meets. They are expected to pass at once and stay as regression tests.
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Test Plan

### 1. Behaviour tests

1. `it("should disable Start planning and list the missing items while the project is not ready")` in `apps/desktop/src/task/TaskAside.test.tsx`. With the fake's readiness set to `WITHOUT_PLAYBOOKS`, open a backlog task: "Start planning" is disabled and the side lists `WITHOUT_PLAYBOOKS.missing` under it.
2. `it_should_refuse_an_unknown_decision_word_before_checking_the_task_is_blocked`, core API. `answer` with `F1=maybe` on a task that is not blocked fails with `invalid-input`.
3. `it_should_refuse_an_empty_answer_with_decisions_pending_while_findings_wait`, core API. A task in verification that is not blocked, with a finding that needs a decision, refuses a comment-only answer with `decisions-pending` and records nothing.
4. `it_should_give_agents_the_first_local_address_in_listen_order`, in `crates/factory-server/src/listen_addresses.rs`. With listen addresses `0.0.0.0:7777` then `127.0.0.1:7778`, the result is `http://127.0.0.1:7777`.
