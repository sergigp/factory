---
name: factory-review
description: Ready-to-review phase of a factory task. Reads the review verdict on the task's pull request and acts on it - sends requested changes back to building, or archives the change and merges after approval. Use when a factory task is in `ready-to-review`, or when factory-next sends you here.
argument-hint: "<task-slug>"
---

# Factory: ready to review

**Deliverable:** a review verdict acted on; on approval, the change archived and the
pull request merged. **Gate (checked by the binary):** the pull request is merged.

Run this in the conversation: merging needs the user's confirmation.

## Steps

1. `factory status <task> --json`. Stop unless `phase` is `ready-to-review` and
   `needs_human` is null.
2. `gh pr view <task> --json reviewDecision,state,statusCheckRollup,url`.
3. Act on the verdict:
   - **No verdict yet:** say the pull request is waiting for review and stop.
   - **Changes requested:** collect the review comments into one summary, then
     `factory report <task> changes-requested --reason "<summary>" --advance`. The
     task returns to building.
   - **Approved:** show the user what will happen and ask before doing it. In the
     `worktree` from the status: `openspec archive <task> -y`, commit it as
     `openspec: archive <task>`, push, wait for CI to be green, merge the pull
     request. Then `factory report <task> review-approved --advance`.

The change is archived only here, after approval, so that building still has it if
changes are requested.

Finish with what `factory status <task>` says now.
