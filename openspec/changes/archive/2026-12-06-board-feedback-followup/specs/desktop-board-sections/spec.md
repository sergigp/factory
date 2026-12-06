## MODIFIED Requirements

### Requirement: Task titles on the board
Every card and row SHALL show the task's "#<number>" (left out while it has none) then its title, or its description while it has none, without a trailing ",", ":" or ";", as a button in regular weight that opens the task screen, clamped to 2 lines, with the full description as its tooltip. A task without a title whose `title_pending` is true SHALL instead show a spinner and "Naming the task…", with no action.

#### Scenario: Title being made
- **WHEN** a backlog task has no title and `title_pending` true
- **THEN** its row in Not started shows "Naming the task…" and no "Plan" button

#### Scenario: Trailing punctuation
- **WHEN** a task with no title, number 7, is described "Add a --due flag to the add command, and:"
- **THEN** its title button reads "#7 Add a --due flag to the add command, and"

#### Scenario: Number in every section
- **WHEN** task number 53 titled "Board redesign" is in Needs you, Running, Pull requests, Queue, Not started or Done today
- **THEN** its title button reads "#53 Board redesign" and opens its task screen

#### Scenario: Task without a number
- **WHEN** a task's `number` is null
- **THEN** its title button reads its title alone

### Requirement: Pull request rows
Pull requests SHALL show one row per task with the phase badge, the title, a line saying what the factory waits for, the CI checks summary ("✓ <passed>", "<n> running", "<n> failed", each left out at 0), the review state ("no review yet", "approved" or "changes requested"), a "PR #<n> ↗" link opening the pull request outside the app, and the time since its last update.

#### Scenario: Waiting for CI
- **WHEN** a task in review waits for checks, 2 checks passed, 1 is pending and nobody reviewed
- **THEN** its row reads "watching for CI and review comments", "✓ 2", "1 running", "no review yet" and "PR #48 ↗"

#### Scenario: Merging
- **WHEN** a task is merging with 3 checks passed and an approved review
- **THEN** its row reads "merges when CI is green", "✓ 3" and "approved"

#### Scenario: Status not read yet
- **WHEN** a task in review has no `pull_request_status`
- **THEN** its row shows no checks summary and no review state

### Requirement: Done today rows
Done today SHALL show one row per task closed or cancelled today, latest first, with the phase badge, the title, its pull request when it has one ("merged · PR #<n> ↗" for a closed task whose `pull_request_status.state` is `merged`, "PR #<n> ↗" otherwise), and the time of day it ended. It SHALL NOT repeat what the badge says ("closed", "cancelled").

#### Scenario: Merged and cancelled
- **WHEN** one task closed at 11:30 today with pull request #41 in state `merged` and one was cancelled at 09:12 today
- **THEN** Done today lists the first with a "Closed" badge, "merged · PR #41 ↗" and "11:30", then the second with a "Cancelled" badge and "09:12" only

#### Scenario: Closed without a merge
- **WHEN** a task closed today has pull request #53 whose `pull_request_status.state` is `closed`, or has no `pull_request_status`
- **THEN** its row says "PR #53 ↗", never "merged" nor "✓ closed"

## ADDED Requirements

### Requirement: Pull request links
Every pull request reference on the board and the task screen ("PR #<n> ↗") SHALL be a link (role `link`, name "PR #<n> ↗", `href` the pull request's URL) that opens the pull request outside the app, the way the app opens other outside links; a failure to open it SHALL be said as a notice.

#### Scenario: Open from Done today
- **WHEN** the user clicks "PR #53 ↗" in Done today
- **THEN** the app asks to open the task's `pull_request_url` outside the app
