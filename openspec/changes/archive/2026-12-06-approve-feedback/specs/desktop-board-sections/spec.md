# Spec Delta

## ADDED Requirements

### Requirement: Approve and merge feedback
"Approve and merge" SHALL be disabled and read "Approving…" while the factory is asked to approve the task, then stay disabled and read "Approved, merging soon" once the factory accepts, with a notice that the merge waits for the next check: an approval only posts `/approve`. A refused approval SHALL leave the button enabled.

#### Scenario: Approved
- **WHEN** the user clicks "Approve and merge" and the factory accepts
- **THEN** the button reads "Approved, merging soon" and is disabled, and the notice "Approved. The factory merges it at its next check of the pull request, within a minute." is shown

#### Scenario: Refused
- **WHEN** the user clicks "Approve and merge" and the factory refuses
- **THEN** the refusal banner shows the factory's message and "Approve and merge" is enabled

### Requirement: Approvals remembered
An approval SHALL be remembered in memory for the task as last updated (its `updated_at`), and shared by the board's "Approve and merge" and the task screen's "Approve". A reload SHALL forget it.

#### Scenario: Task changed since
- **WHEN** a task approved from the board is updated again and still waits for approval
- **THEN** "Approve and merge" is enabled
