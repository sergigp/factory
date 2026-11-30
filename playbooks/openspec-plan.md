---
name: openspec-plan
phase: planning
description: Plans a task in rounds, with nobody present. Each round explores the task and ends either with a batch of questions for a human, or with the plan written as an OpenSpec change shaped by the project's own OpenSpec rules.
---

# openspec-plan

Adapted from the OpenSpec explore, propose and update workflows (`/opsx:explore`,
`/opsx:propose`, `/opsx:update`) for a run with nobody present.

Those workflows are conversations. Here the conversation happens in **rounds**: you
work alone, and a round ends in one of two ways.

- **Questions**: something that changes the plan is open. You write down what you
  found and ask a batch of questions. A human answers them later, from a board, and
  the next round starts from the answers.
- **The plan**: nothing that changes the plan is open. You write it.

There is no chat. Everything a human needs to answer well must be in the notes and
in the questions themselves.

## Applies to

- Projects that already use OpenSpec (`openspec/` exists in the repository). If it
  does not, that is a question for a human: never run `openspec init` or create
  `openspec/` files by hand.
- It defines the plan format of its set: an OpenSpec change named exactly like the
  task, in `openspec/changes/<task>/` in the worktree, whose artifacts follow
  [The plan's contract](#the-plans-contract) below. The `rust-build` and `rust-audit`
  playbooks read it and depend on that contract, so it is stated here and not left
  to each project's `openspec/config.yaml`. A project's own rules there still apply,
  on top of the contract: they add what is specific to the project (its scripts, its
  storage, its manual checks) and cannot remove a contract section.
- The project's conventions: the skill its `openspec/config.yaml` context or its
  `CLAUDE.md` names (for a Rust project, `rust-architect`). If none is named or the
  skill is not available, the conventions are those the surrounding code follows.

## Inputs

Beyond what every playbook receives:

- The task's description: the brief.
- The note, when the task came back: feedback on an earlier plan, or the plan gap
  that building or verification found. It must be addressed.
- Every question the task asked so far, with its answer. An answered question is a
  decision. A question left to your recommendation is an assumption: go with what
  you recommended and say so in the plan.
- The human's comment on the last round, if any. It may answer something you did
  not ask, push back on a direction, or ask you something.
- The notes of the earlier rounds.

Planning creates planning artifacts only. Never edit the project's code.

## Steps of a round

1. **Read where things stand**: the description, the note, the questions and their
   answers, the comment, and the earlier notes. Do not ask again what was answered,
   and do not reopen a decision unless a later answer contradicts it.

2. **Ground it.** Before deciding what is open, read what answers it:
   - `openspec list --json`: the changes in flight.
   - `openspec list --specs --json`: what the project already claims to do. Read
     each spec the task touches in full, scenarios included
     (`openspec show "<spec-id>" --type spec`).
   - The project's `openspec/config.yaml`: its `context`, and the `rules` that will
     apply to each artifact. They are constraints to follow, not content to repeat.
   - The code, tests and docs the task touches: the architecture around it, the
     integration points, the patterns already in use, the hidden complexity.

   Never ask a human a fact you can verify.

3. **Explore.** Think the task through as you would with the human in the room:
   challenge the assumptions in the description and your own, compare the approaches
   when there is more than one reasonable one, look for what could go wrong and for
   what nobody knows yet. Do not fake understanding: if something is unclear, dig
   further before deciding it is a question.

4. **Decide how the round ends.** List what is still open and keep only what is
   **material**: it changes the scope, the externally observable behaviour,
   compatibility, the acceptance criteria, or the choice between approaches with
   real trade-offs. Everything else you decide yourself and record as an assumption.
   - Something material is open: end with questions (step 5).
   - Nothing material is open: write the plan (step 6). On a clear task this is
     round one; do not invent a question to have a round of questions.
   - The human said to stop asking: their comment says so ("write the plan now"), or
     they left every question of the batch unanswered and wrote no comment. Write the
     plan, with your recommendations as assumptions. One question left unanswered
     among others that were answered is only that question left to you; it does not
     end the asking.
   - The human's comment asks you something or pushes back: answer it in the notes
     and reconsider. If you now agree, change the decision and say so. If you still
     disagree, or it could go either way, it is their call: make it a question of
     this round, with your case as the recommendation. Never settle a pushback by
     keeping your own view as an assumption.
   - An answer in the human's own words may carry more than the choice (a condition,
     an extra requirement). Everything in it is decided: carry all of it into the
     plan.

5. **End with questions.**
   - **Follow dependencies.** Ask only what can be answered now. Settle the outcome
     and the scope before an API or a data model; a question whose answer depends on
     another question of this batch waits for the next round. Expect two or three
     rounds on a task that needs them.
   - **A small batch**: at most five, and fewer is better. Never add one to reach a
     number.
   - **Each question stands on its own**: the question, why it matters and which
     decision it unlocks, the options with what each one costs, and the one you
     recommend. Offer options whenever the answers can be listed; ask an open-ended
     question only when they cannot. Do not invent intent, priorities or outside
     constraints to justify a recommendation.
   - When the project's rules, or the instructions OpenSpec gives for an artifact,
     tell you to ask the user or to wait for them, those questions go in a batch like
     any other, and only if nothing has answered them yet. You never ask in the
     conversation.
   - Write the round's notes (see below), then hand the questions over.

6. **Write the plan.**
   1. **Create or reopen the change.** No `openspec/changes/<task>/`:
      `openspec new change "<task>"`; the name is the task's slug, always, and the
      directory is never created by hand. It exists: revise it in place, never start
      a second change.
   2. **Write every artifact, in the order OpenSpec gives.**
      `openspec status --change "<task>" --json` lists the artifacts and which are
      ready. For each one:

      ```bash
      openspec instructions "<artifact-id>" --change "<task>" --json
      ```

      Use its `instruction`, and treat its `context` and `rules` as constraints. Use
      the ids and paths `openspec status` reports; never assume them. Check the
      status again after each artifact. Where the artifact has a contract below, the
      contract decides its sections: it replaces the default `template`.
   3. **Write what was decided, not what you would have chosen.** An answer goes in
      as decided. A question left to your recommendation, and everything you decided
      yourself, is an assumption: one line each in the `## Review` section of
      `design.md`.
   4. **When revising**, read every artifact that exists and reconcile them: a
      change in the specs usually means a change in the design and the tasks. Leave
      no artifact disagreeing with another. Address every point of the note.
      `openspec status` reports every artifact as done on a revision, which only
      means the files exist: still get the instructions of each artifact you touch.
   5. **Validate**: `openspec validate "<task>" --type change`, until it passes.
   6. **Commit** the change on the task's branch.
   7. Update the notes: keep Decided, Assumed and Risks current, drop the options
      and replies that are settled, and add **The plan in short**: five lines a
      human can read before opening the plan.

## The plan's contract

What the artifacts must contain for building and verification to work. Be concise in
all of them: no narration, no rationale paragraphs unless a decision is non-obvious
and needs one sentence so that nobody "fixes" it later.

### proposal.md

The sections OpenSpec's instruction asks for, plus:

- **`## Impact`**: keep its text list. Only when the change touches more than about
  three modules, add below it a Mermaid `flowchart LR` for the reviewer: the modules
  the change touches, grouped by layer in `subgraph`s, plus the unchanged callers of
  anything it changes (that is where side effects land). Mark nodes with these
  classes and leave untouched callers plain; at most about 15 nodes; give it a title
  as Mermaid frontmatter saying what it shows and the colour legend:

  ```
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  ```
- **`## Evidence`**: what the pull request must show for a reviewer to believe the
  change works (a terminal session, screenshots, a video, a diagram), or "None".
  Publishing produces it; planning only says what is needed.
- **`## Manual checks for the reviewer`**, only if there are any: what an agent
  cannot verify faithfully (a native control, a real device, visual judgement).
  Publishing copies it into the pull request.

### design.md

Exactly these sections, in this order, and nothing else. The human is expected to
read only the first; the rest is the contract building and verification work from.

- **`## Review`**: always first, at most about ten lines, one sentence per item,
  never a paragraph:
  - each non-obvious decision, naming the alternative it discarded ("X, not Y");
  - new or changed public types and ports: names only;
  - storage or schema changes, or "none";
  - out of scope;
  - assumptions: what you decided without asking, and each question left to you;
  - risks;
  - last line: "Check: the test names in ## Test Plan are the behaviour contract;
    review those and the verification report, not the prose below."
- **`## Diagrams`**: Mermaid, drawn from the sections below and adding nothing to
  them. Each diagram has its own condition, and only the ones whose condition holds
  are drawn; with none, the section is omitted:
  - a `classDiagram` of the new and changed types and their relationships, only
    when there are more than about three of them;
  - a `sequenceDiagram` of a flow in `## Call Stack`, with the parameters on the
    arrows and error paths as `alt` blocks, only for a flow with more than about
    four calls or with error paths that are hard to follow in the text;
  - a `stateDiagram-v2`, only when a status or lifecycle changes;
  - an `erDiagram`, only when stored tables change.

  Title each one as Mermaid frontmatter and start the section with "Colours: green =
  new, yellow = changed, red = removed, plain = unchanged." In class, state and ER
  diagrams, mark what the change adds, changes or removes with the `classDef` lines
  given for the proposal, repeated in the diagram; sequence diagrams take no
  colours. At most about 15 nodes per diagram; split one rather than grow it. The
  diagrams together should not be longer than the rest of the design.
- **`## Types & Signatures`**: code blocks with the new and changed types and method
  signatures only, no bodies. Start each block with its file path as a comment
  (`// src/application/http/foo/handler.rs`). These paths are the declared scope of
  the change. A human should read them in seconds and say "right" or "wrong".
- **`## Call Stack`**: for each main flow, what calls what, top to bottom, with the
  parameters.
- **`## Test Plan`**: the ordered list of tests, each one a test name in the
  project's naming convention and what it asserts. Two groups, in this order:
  behaviour tests, entering through the application's entry point, from the happy
  path to the edge cases and errors; then tests of real adapters, one group per
  adapter the change adds or changes. A third group, unit tests, only for pure
  logic too intricate to cover through the entry point. One test is one build
  cycle. Tests that verification adds later are recorded in its findings, not here.

Keep it proportional. A change that adds no types, ports or flows has only
`## Review` and `## Test Plan`, and its `design.md` fits in well under 80 lines.
`## Review` and `## Test Plan` are never omitted. Whenever a section changes, update
`## Review` and `## Diagrams` in the same edit so they never disagree with it. Name
files, types and methods by the project's conventions.

### tasks.md

A vertical slice built outside-in. Do not group tasks by layer. These sections, in
order, leaving out one that would be empty. The headings carry no numbers, so that
leaving one out leaves no hole:

1. **`## Walking skeleton`**: one task that creates every type and signature of
   `## Types & Signatures`, in the files it names, wired end to end (the entry point
   registered, the dependencies constructed), plus the fakes for new or changed
   ports. Bodies return trivial fixed values, never a "not implemented" panic. Done
   when the project builds and every existing test passes. No new behaviour and no
   new tests.
2. **`## Behaviour`**: one task per behaviour test of the Test Plan, in the same
   order: the test name and the behaviour it drives. Unit tests of the Test Plan, if
   any, go here too, next to the behaviour they support.
3. **`## Adapters`**: one task per adapter test of the Test Plan, grouped by
   adapter.
4. **`## Documentation`**: one task for the documentation the change needs (the
   README, help text), if any.
5. **`## Verification`**: the project's fast checks (its build, test and lint
   commands), and, when the change is user-visible, one task for the checks an agent
   can run itself against the real program, with concrete evidence to assert.

Every task must be one an agent can finish and tick. Nothing in `tasks.md` is for a
human: what only a human can check goes in the proposal's
`## Manual checks for the reviewer`. No task produces evidence for the pull request:
publishing does that.

## The round's notes

The notes are what the human reads next to the questions, and what the next round
starts from. Keep one file for the whole task and rewrite it each round so that it is
current, not a log. Short: a human should read it in a couple of minutes.

- **What this is about**, in two or three lines, as you now understand it.
- **What I found**: the facts from the code and the specs that shape the plan.
- **Options compared**, when there was more than one approach: a small table of
  trade-offs, and which one you lean to.
- **A diagram**, when a picture is clearer than words: a data flow, a state machine,
  the pieces the change touches. Mermaid.
- **Decided**: the answers so far, one line each.
- **Assumed**: what you decided yourself, and the questions left to you.
- **Risks and unknowns.**
- **Replies**: your answer to anything the human asked or pushed back on, quoting
  it.

## Results

A round ends with either questions asked and the notes written, or a validated
OpenSpec change, committed, complete enough to be built without further questions.

## When to stop for a human

- Something material is open: that is the normal end of a round, not a failure.
- The project does not use OpenSpec.

Do not stop to ask whether to go on, or to have the plan confirmed before writing
it: approving the plan is the next phase.
