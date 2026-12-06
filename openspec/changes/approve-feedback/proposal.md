# Proposal

## Why

"Approve and merge" on the board and "Approve" on the task screen only post `/approve` on the pull request: the merge waits for the next watch of the pull request, up to `[review] poll_secs` (60 s by default). Until then the button stays as it was and nothing is said, so it looks broken and gets clicked again: pull request #52 got six `/approve` comments, #54 two.

## What Changes

- Once clicked, an approve button is disabled and reads "Approving…" while the factory is asked, then "Approved, merging soon" once it accepts, with the notice "Approved. The factory merges it at its next check of the pull request, within a minute."
- A refused approval goes to the banner as before and the button can be clicked again.
- The board card and the task screen share what was approved: approving on one disables the other.
- An approval is remembered for the task as it was when approved (its `updated_at`): a task that changes since, such as after a revise round, can be approved again. It is kept in memory only: a reload forgets it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `desktop-board-sections`: "Approve and merge" is disabled once clicked and says the merge waits for the next check.
- `desktop-task-screen`: "Approve" is disabled once clicked and says the merge waits for the next check.

## Impact

- `apps/desktop/src/app/useApproval.ts`: the approvals sent, shared by both screens.
- `apps/desktop/src/task/PullRequestActions.tsx`: `ApproveButton`, used by `NeedsYouSection.tsx` and `TaskAside.tsx`.
- No server change: the merge still waits for the next watch.
