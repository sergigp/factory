## 1. Walking skeleton

- [x] 1.1 Add `AnswerError::QuestionsPending { slug, waiting, answers }` with code `questions-pending` in `crates/factory-core/src/domain/task/errors.rs` (not yet returned). Workspace builds, all existing tests pass. Commit.

## 2. Behaviour (TDD)

- [x] 2.1 `it_should_fail_to_answer_alongside_decisions_if_task_is_not_blocked`: answers on a task that is not blocked are refused with `not-blocked` even alongside decisions
- [x] 2.2 `it_should_fail_as_not_blocked_before_checking_the_answers`: `not-blocked` comes before `question-not-open`
- [x] 2.3 `it_should_fail_to_answer_a_question_twice_in_one_call`: duplicate question ids → `invalid-input`, nothing saved (change the existing `["Q2=a","Q2= "]` case to `["Q2= "]`)
- [x] 2.4 `it_should_fail_to_decide_a_finding_twice_in_one_call`: duplicate finding ids → `invalid-input`, nothing saved
- [x] 2.5 `it_should_keep_the_task_blocked_while_questions_are_open`: partial answers recorded, task stays blocked with history `decided`; remove the defaulting path and `it_should_leave_unanswered_questions_to_the_recommendation`
- [x] 2.6 `it_should_fail_to_resume_with_a_comment_while_questions_are_open`: comment only with open questions → `questions-pending`
- [x] 2.7 `it_should_fail_with_decisions_pending_if_findings_and_questions_wait`: `decisions-pending` wins over `questions-pending`
- [x] 2.8 `it_should_fail_to_answer_a_defaulted_question`: `question-not-open` for a stored `defaulted` question
- [x] 2.9 `it_should_give_every_answer_error_its_own_code`: extended with `questions-pending`
- [x] 2.10 `it("should say in words everything the factory records in a task's history")`: `decided` reads "You decided[note]."

- [x] 2.11 `it_should_resume_with_the_comment_of_an_earlier_partial_answer`: a comment given with a partial answer reaches the resuming agent
- [x] 2.12 `it_should_drop_the_comment_of_an_earlier_resume_if_*` (report, advance, task runner): a task that gets blocked drops its comment
- [x] 2.13 `it_should_resume_a_task_blocked_outside_verification_despite_findings`: findings only wait for a decision in verification
- [x] 2.14 `skills/factory-next/SKILL.md`: the plan-gap row says every open question needs an answer too

## 3. Infrastructure adapters (TDD)

None: no adapter changes.

## 4. Verification

- [x] 4.1 Update README (`question-not-open` wording, new `questions-pending` row, `answer` description), `docs/playbooks.md`, `docs/implementation-notes.md`, `skills/factory-next/SKILL.md`, `skills/factory-plan/SKILL.md` and `playbooks/openspec-plan.md`: no more "a skipped question is left to the recommendation"; stop asking = answer everything + comment. Commit.
- [x] 4.2 Run `scripts/run-tests.sh --lint --rust --web --web-ui`; all pass.
- [x] 4.3 Manual (agent): `factory serve --listen 127.0.0.1:<free port>` with a temporary FACTORY_HOME; via the CLI check: `F1=fix Q2=b` on a verification task that is not blocked → `not-blocked`; `Q1=a Q1=b` → `invalid-input`; partial answer keeps the task blocked with `decided`; comment only with open questions → `questions-pending`; answering all resumes. Stop the server and delete the temporary FACTORY_HOME.
- [ ] 4.4 Manual (human): on the board, a blocked task's history shows "You decided: …" for a partial answer.
