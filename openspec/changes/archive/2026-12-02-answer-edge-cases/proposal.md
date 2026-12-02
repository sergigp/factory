# Proposal

## Why

`factory answer` has three holes. It saves question answers on a task that is not blocked
whenever a finding decision comes with them. It silently keeps only the last of two values
given for the same id. And it resumes a blocked task with questions still open, deciding
them for the human ("left to the recommendation"). When the factory stops for a human,
that human must settle every question, even if only by picking the recommendation.

## What Changes

- `answer` on a task that is not blocked SHALL refuse any question answer with
  `not-blocked`, even alongside finding decisions; decisions alone still overrule findings.
  The blocked check comes before the answers are checked.
- **BREAKING** A question or finding id given more than once in one `answer` SHALL be
  refused with `invalid-input` (`Q1 is given more than once`), recording nothing.
- **BREAKING** A blocked task SHALL resume only once no question is open and no finding
  waits for a decision. Answers to some of the open questions SHALL be recorded, the task
  staying blocked with history `decided`, like partial finding decisions. A call with
  neither answers nor decisions while questions are open SHALL be refused with a new code
  `questions-pending`, naming the open ids and the command to answer them.
- No question is ever marked `defaulted` again. `defaulted` stays a valid stored status, so
  existing `questions.json` files are read unchanged, and it is still refused with
  `question-not-open`.
- The history note no longer lists `Q<n> left to the recommendation`.
- The board's sentence for `decided` becomes "You decided[note]." since it now also covers
  answers.
- README: `question-not-open` means the question is answered or was left to the
  recommendation; `questions-pending` is added. Docs, skills and the planning playbook drop
  "a question you skip is left to the recommendation": to stop the asking, a human answers
  every question and says so in the comment.

## Capabilities

### New Capabilities

### Modified Capabilities
- `questions`: statuses (`defaulted` no longer written), answering (duplicate ids refused),
  resuming (all questions answered; partial answers recorded; `questions-pending`),
  answering a task that is not blocked (answers refused even with decisions).
- `findings`: decisions (duplicate ids refused); overruling on a task that is not blocked
  takes decisions only; a blocked task stays blocked while questions are open.
- `desktop-task-screen`: history sentence for `decided`.

## Impact

- `crates/factory-core`: the answering service, the question entity, answer errors and
  their codes.
- `crates/factory-cli`: `answer` tests; `question list` unchanged.
- HTTP API: `POST …/answer` gains the `questions-pending` refusal (409) and the duplicate
  refusal (400); body shape unchanged.
- `apps/desktop`: one history sentence. The questions panel already answers every open
  question.
- Stored files: none change format. Old `defaulted` questions are read as they are.
- README, `docs/playbooks.md`, `docs/implementation-notes.md`, `skills/factory-next`,
  `skills/factory-plan`, `playbooks/openspec-plan.md`.

```mermaid
---
title: Modules touched by answer-edge-cases
---
flowchart LR
  classDef changed fill:#fff1c2,stroke:#b58900
  subgraph core[factory-core]
    answerer[task answerer]:::changed
    question[question entity]:::changed
    errors[answer errors and codes]:::changed
    api[api answer command]
  end
  subgraph cli[factory-cli]
    answerCli[answer verb]
  end
  subgraph server[factory-server]
    http[POST answer route]
  end
  subgraph desktop[apps/desktop]
    history[history sentences]:::changed
    qpanel[questions panel]
  end
  docs[README, docs, skills, planning playbook]:::changed
  answerCli --> api
  http --> api
  api --> answerer
  answerer --> question
  answerer --> errors
  qpanel --> http
```
Colours: yellow = changed, plain = unchanged.
