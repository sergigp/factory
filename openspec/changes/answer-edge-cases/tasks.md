## 1. Walking skeleton

- [ ] 1.1 Add `AnswerError::QuestionsPending { slug, waiting, answers }` with code `questions-pending` in `crates/factory-core/src/domain/task/errors.rs` (not yet returned). Workspace builds, all existing tests pass. Commit.

## 2. Behaviour (TDD)

- [ ] 2.1 `it_should_refuse_answers_with_decisions_on_a_task_that_is_not_blocked`: answers on a task that is not blocked are refused with `not-blocked` even alongside decisions
- [ ] 2.2 `it_should_refuse_answers_on_a_task_that_is_not_blocked_before_checking_them`: `not-blocked` comes before `question-not-open`
- [ ] 2.3 `it_should_refuse_a_question_answered_twice_in_one_call`: duplicate question ids → `invalid-input`, nothing saved (change the existing `["Q2=a","Q2= "]` case to `["Q2= "]`)
- [ ] 2.4 `it_should_refuse_a_finding_decided_twice_in_one_call`: duplicate finding ids → `invalid-input`, nothing saved
- [ ] 2.5 `it_should_keep_the_task_blocked_while_questions_are_open`: partial answers recorded, task stays blocked with history `decided`; remove the defaulting path and `it_should_leave_unanswered_questions_to_the_recommendation`
- [ ] 2.6 `it_should_refuse_a_comment_while_questions_are_open`: comment only with open questions → `questions-pending`
- [ ] 2.7 `it_should_refuse_with_decisions_pending_when_findings_and_questions_wait`: `decisions-pending` wins over `questions-pending`
- [ ] 2.8 `it_should_fail_to_answer_a_defaulted_question`: `question-not-open` for a stored `defaulted` question
- [ ] 2.9 `it_should_give_every_answer_error_its_own_code`: extended with `questions-pending`
- [ ] 2.10 `it("should say in words everything the factory records in a task's history")`: `decided` reads "You decided[note]."

## 3. Infrastructure adapters (TDD)

None: no adapter changes.

## 4. Verification

- [ ] 4.1 Update README (`question-not-open` wording, new `questions-pending` row, `answer` description), `docs/playbooks.md`, `docs/implementation-notes.md`, `skills/factory-next/SKILL.md`, `skills/factory-plan/SKILL.md` and `playbooks/openspec-plan.md`: no more "a skipped question is left to the recommendation"; stop asking = answer everything + comment. Commit.
- [ ] 4.2 Run `scripts/run-tests.sh --lint --rust --web --web-ui`; all pass.
- [ ] 4.3 Manual (agent): `factory serve --listen 127.0.0.1:<free port>` with a temporary FACTORY_HOME; via the CLI check: `F1=fix Q2=b` on a verification task that is not blocked → `not-blocked`; `Q1=a Q1=b` → `invalid-input`; partial answer keeps the task blocked with `decided`; comment only with open questions → `questions-pending`; answering all resumes. Stop the server and delete the temporary FACTORY_HOME.
- [ ] 4.4 Manual (human): on the board, a blocked task's history shows "You decided: …" for a partial answer.
