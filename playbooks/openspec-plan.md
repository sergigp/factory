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
  task, in `openspec/changes/<task>/` in the worktree. The `rust-build` and
  `rust-audit` playbooks read it. What each artifact must contain (for example the
  contract sections of `design.md`) comes from the project's `openspec/config.yaml`,
  not from this playbook.

## Inputs

Beyond what every playbook receives:

- The task's description: the brief.
- The note, when the task came back: feedback on an earlier plan, or the plan gap
  that building or verification found. It must be addressed.
- Every question the task asked so far, with its answer. An answered question is a
  decision. A question left to your recommendation is an assumption: go with what
  you recommended and say so in the plan.
- The human's comment on the last round, if any (it is in the task's history, with
  the answers). It may answer something you did not ask, push back on a direction,
  or ask you something.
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
   - The human said to stop asking ("write the plan now", or they left the questions
     unanswered): write the plan, with your recommendations as assumptions.
   - The human's comment asks you something or pushes back: answer it in the notes,
     reconsider, and then decide as above.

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
   - When the project's rules tell you to ask the user before writing an artifact,
     those questions go in a batch like any other, and only if nothing has answered
     them yet.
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

      Use its `instruction` and `template`, and treat its `context` and `rules` as
      constraints: they are the authoritative guidance, even for a familiar artifact
      name. Use the ids and paths `openspec status` reports; never assume them.
      Check the status again after each artifact.
   3. **Write what was decided, not what you would have chosen.** An answer goes in
      as decided. A question left to your recommendation, and everything you decided
      yourself, is recorded as an assumption, where the project's rules say
      assumptions go.
   4. **When revising**, read every artifact that exists and reconcile them: a
      change in the specs usually means a change in the design and the tasks. Leave
      no artifact disagreeing with another. Address every point of the note.
   5. **State the evidence.** In the proposal, say which evidence the pull request
      must carry (screenshots, command output, diagrams), or that none is needed.
   6. **Validate**: `openspec validate "<task>" --type change`, until it passes.
   7. **Commit** the change on the task's branch.
   8. Update the notes with what was decided in this round.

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
- **Replies**: your answer to anything the human asked or pushed back on.

## Results

A round ends with either questions asked and the notes written, or a validated
OpenSpec change, committed, complete enough to be built without further questions.

## When to stop for a human

- Something material is open: that is the normal end of a round, not a failure.
- The project does not use OpenSpec.

Do not stop to ask whether to go on, or to have the plan confirmed before writing
it: approving the plan is the next phase.
