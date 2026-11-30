---
name: openspec-plan
phase: planning
description: Turns a task into an OpenSpec change (proposal, specs, design, tasks) shaped by the project's own OpenSpec rules.
---

# openspec-plan

Adapted from the OpenSpec propose and update workflows (`/opsx:propose`,
`/opsx:update`).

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
- `openspec context --json`: the project's context and where its specs live.

## Steps

Planning creates planning artifacts only. Never edit the project's code.

1. **Understand the request.** Read the description and the note, then the code and
   the existing specs the change touches.

2. **Ask what you cannot settle.** Planning runs in a conversation with a human, so
   ask there. Ask only what changes the plan: scope, externally observable
   behaviour, compatibility, acceptance criteria, or what the project's rules tell
   you to ask before a given artifact. Decide yourself whatever the code, the specs
   or the project's rules already answer, and record those choices as assumptions
   where the project's rules say to. Put all questions in one message, each with
   your recommended answer. Do not invent requirements, and do not add questions to
   reach a number.

3. **Create or reopen the change.**
   - No `openspec/changes/<task>/`: `openspec new change "<task>"`. The name is the
     task's slug, always.
   - It exists (the task came back): revise it in place. Never start a second
     change.

4. **Write every artifact, in the order OpenSpec gives.**
   `openspec status --change "<task>" --json` lists the artifacts and which are
   ready. For each one:

   ```bash
   openspec instructions "<artifact-id>" --change "<task>" --json
   ```

   Use its `instruction` and `template`, and treat its `context` and `rules` as
   constraints: they are the authoritative guidance, even for a familiar artifact
   name. Use the ids and paths `openspec status` reports; never assume them. Check
   the status again after each artifact.

5. **When revising**, read every artifact that exists and reconcile them: a change in
   the specs usually means a change in the design and the tasks. Leave no artifact
   disagreeing with another. If the feedback changes the change's intent rather than
   refining it, say so to the human before rewriting.

6. **State the evidence.** In the proposal, say which evidence the pull request must
   carry (screenshots, command output, diagrams), or that none is needed.

7. **Validate**: `openspec validate "<task>" --type change`, until it passes.

8. **Commit** the change on the task's branch.

## Results

A validated OpenSpec change, committed, complete enough to be built without further
questions.

## When to stop for a human

Planning is interactive, so most questions are asked and answered in the
conversation. Stop with a question for a human when the person is not answering and
the plan cannot be finished without the answer.
