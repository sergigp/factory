## Review
- Partial answers are recorded and keep the task blocked (like partial decisions), not refused. Decided by the user.
- Partial answers use the existing history event `decided`, not a new event: the list of events stays the same, and the board says "You decided[note]." instead of "You decided on findings[note].".
- Duplicate ids are refused in the core answering service, not in the CLI parser, so HTTP clients are covered too. The code is `invalid-input` ("Q1 is given more than once"), not a new code.
- Order of refusals: task found → `not-blocked` (answers on a task that is not blocked) → duplicates → each answer → each decision → `decisions-pending` → `questions-pending`.
- No shortcut for accepting the recommendation: the human types its letter. Decided by the user.
- `defaulted` stays readable and is never written again: no stored-file migration. Decided by the user.
- Changed types: `AnswerError::QuestionsPending` (code `questions-pending`, 409). Removed: the code that left open questions to the recommendation.
- HTTP/CLI: no shape change; new refusals `questions-pending` (409) and duplicate `invalid-input` (400).
- Out of scope: the board's questions panel on a task blocked in verification that also has findings waiting says "An agent resumed" even though the task stays blocked. This is rare, because verification asks through findings.
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Types & Signatures
```rust
// crates/factory-core/src/domain/task/errors.rs
pub enum AnswerError {
    // ...existing variants
    #[error("{waiting} wait(s) for an answer: factory answer {slug} {answers}")]
    QuestionsPending { slug: TaskSlug, waiting: String, answers: String }, // "questions-pending"
}
```
```rust
// crates/factory-core/src/domain/question/question.rs
// removed: pub fn left_to_recommendation(self) -> Self
```

## Call Stack
`Api::execute(Command::Answer)` → `commands::answer` (parses ids) → `TaskAnswerer::answer(slug, answers, decisions, comment)`:
1. `finder.find(slug)`; if `!answers.is_empty() && task.blocked.is_none()` → `TaskError::NotBlocked`
2. `ensure_unique(answers ids)`, `ensure_unique(decision ids)` → `ValidationError("<id> is given more than once")`
3. `answered(questions, answers)?`, `decided(task, decisions)?`, `undecided_after(...)`
4. `unanswered` = open questions not in `answers`
5. `resumes = task.blocked.is_some() && undecided.is_empty() && unanswered.is_empty()`
6. `resumes` → `task.answer(note, comment, now)`; else any answers/decisions given → `task.decide(note, comment, now)`; else `not_answerable(slug, undecided, unanswered)` → `NotBlocked` | `DecisionsPending` | `QuestionsPending`
7. save findings, questions, task (no defaulting step)

## Test Plan
Behaviour tests in `crates/factory-cli/src/cli/answer.rs` (drive the core API through the in-process client), then core and board:
1. `it_should_refuse_answers_with_decisions_on_a_task_that_is_not_blocked`: `F1=fix Q2=b` on a task in verification that is not blocked → `not-blocked`; F1 left, Q2 open, history unchanged.
2. `it_should_refuse_answers_on_a_task_that_is_not_blocked_before_checking_them`: `Q1=a` with Q1 already answered, task not blocked → `not-blocked`.
3. `it_should_refuse_a_question_answered_twice_in_one_call`: `Q1=a Q1=b` → `invalid-input` "Q1 is given more than once"; nothing saved. The existing `["Q2=a","Q2= "]` case becomes `["Q2= "]`.
4. `it_should_refuse_a_finding_decided_twice_in_one_call`: `F1=fix F1=plan` → `invalid-input` "F1 is given more than once"; nothing saved.
5. `it_should_keep_the_task_blocked_while_questions_are_open`: Q1, Q2 open, `Q1=b` → Q1 answered, Q2 open, task blocked, history `decided` note `Q1=b`, `open_questions: 1`. Replaces `it_should_leave_unanswered_questions_to_the_recommendation`.
6. `it_should_refuse_a_comment_while_questions_are_open`: Q1, Q2 open, comment only → `questions-pending` "Q1, Q2 wait(s) for an answer: factory answer <slug> Q1=<answer> Q2=<answer>"; nothing saved.
7. `it_should_refuse_with_decisions_pending_when_findings_and_questions_wait`: verification, F1 needs a decision and Q1 is open, comment only → `decisions-pending`.
8. `it_should_fail_to_answer_a_defaulted_question`: Q1 defaulted → `question-not-open` "Q1 is defaulted, so it cannot be answered again" (expected to pass already; kept as a regression test).
9. `it_should_give_every_answer_error_its_own_code` (crates/factory-core/src/domain/task/errors.rs): extended with `QuestionsPending` → `questions-pending`.
10. `it("should say in words everything the factory records in a task's history")` (apps/desktop/src/board/task-text.test.ts): `decided` reads "You decided: F2=fix.".
