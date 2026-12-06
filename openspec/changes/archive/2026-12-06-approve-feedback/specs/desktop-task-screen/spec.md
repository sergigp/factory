# Spec Delta

## ADDED Requirements

### Requirement: Approve feedback
The side's "Approve" SHALL be disabled and read "Approving…" while the factory is asked to approve the task, then stay disabled and read "Approved, merging soon" once the factory accepts, with the notice "Approved. The factory merges it at its next check of the pull request, within a minute.". A refused approval SHALL leave it enabled. It SHALL share what was approved with the board's "Approve and merge" (see `desktop-board-sections`).

#### Scenario: Approved on the board
- **WHEN** a task was approved with "Approve and merge" on the board and its task screen is opened before it merges
- **THEN** the side's button reads "Approved, merging soon" and is disabled
