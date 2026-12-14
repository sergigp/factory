## MODIFIED Requirements

### Requirement: What an activity row says
A row SHALL say what happened as a short, natural sentence, never a note, a message, a count or a duration: the task screen has them. A phase named in a row SHALL be shown as its phase badge, where it falls in the sentence; a row SHALL name a phase only where the sentence needs it, and SHALL start with a phase only when it is a phase move.

A history entry whose `from` differs from its `to` SHALL be a phase move: the two phases as phase badges, "<From> → <To>", followed by a short grey note when its event says one: "merged" for `merged` and `merged outside`; "merge failed" for `merge failed`; "by you" for `approved`, `started`, `feedback`, `closed` and `cancelled`; "auto build" for `auto build`; "waits for you" for a `done` move to ready to build; "queued" for a `done` move to building, verification or publishing; no note otherwise.

Every other entry SHALL read, `[Phase]` being its phase (a history entry's `from`) as a badge:
- an agent session: "Agent started [Phase]"; a gate: "Checks passed on [Phase]" or "Checks failed on [Phase]"; a failed run: "Couldn't run [Phase]";
- `reported done`: "Agent finished [Phase]"; `reported plan-gap`: "Found a gap in the plan"; `round cap reached`: "Too many rounds in [Phase]"; `gate failed`: "Checks failed on [Phase]";
- `agent stalled`, by its details' `exit`: "Agent crashed on [Phase]" (`failed`), "Agent was killed on [Phase]" (`killed`), "Agent timed out on [Phase]" (`timed-out`), else "Agent gave up on [Phase]";
- `needs-human`, by its details' `on`: "Questions for you in [Phase]" (`questions`), "Findings to decide in [Phase]" (`findings`), "Stopped in [Phase], needs you" (`other`); an entry without details reads as `questions` when its note starts "<n> question(s)", as `findings` when it starts "<n> finding(s) need a decision", else as `other`;
- `answered`: "You answered"; `decided`: "You decided"; `created`: "Added to the backlog"; `edited`: "You edited the request"; `route auto`: "Will merge on its own"; `route human`: "Needs a person to merge"; `rebased`: "Branch rebased"; `worktree missing`: "Worktree missing"; `pull request closed`: "Pull request closed"; `comment <id> <outcome>`: "Comment <outcome>"; `closed`: "Closed"; `cancelled`: "Cancelled";
- any other event: the event's name, capitalised.

The words SHALL be in amber for what left the task waiting on the human (`needs-human`, `round cap reached`, `reported plan-gap`), in the failure red for failures (a failed run, a failed gate, `gate failed`, `agent stalled`, `worktree missing`, and the note of a `merge failed` move), and in the default text colour otherwise.

#### Scenario: Phase move
- **WHEN** an entry is a `done` history entry from verification to publishing
- **THEN** its row shows a "Verification" badge, "→", a "Publishing" badge and the note "queued", and no "Moved here"

#### Scenario: Closed
- **WHEN** an entry is a `merged` history entry from merging to closed
- **THEN** its row shows a "Merging" badge, "→", a "Closed" badge and the note "merged"

#### Scenario: Cancelled by you
- **WHEN** an entry is a `cancelled` history entry from planning to cancelled
- **THEN** its row shows a "Planning" badge, "→", a "Cancelled" badge and the note "by you"

#### Scenario: Plan waits for you
- **WHEN** an entry is a `done` history entry from planning to ready to build
- **THEN** its row shows a "Planning" badge, "→", a "Ready to build" badge and the note "waits for you"

#### Scenario: Auto build
- **WHEN** an entry is an `auto build` history entry from planning to building
- **THEN** its row shows a "Planning" badge, "→", a "Building" badge and the note "auto build"

#### Scenario: Move without a note
- **WHEN** an entry is a `revise` history entry from review to revise
- **THEN** its row shows a "Review" badge, "→" and a "Revise" badge, and no note

#### Scenario: Checks passed
- **WHEN** an entry is a gate in verification that passed
- **THEN** its row reads "Checks passed on" then a "Verification" badge, in the default text colour

#### Scenario: Gate failed
- **WHEN** an entry is a gate in building that failed
- **THEN** its row reads "Checks failed on" then a "Building" badge, in the failure red

#### Scenario: Agent finished
- **WHEN** an entry is a `reported done` history entry in building
- **THEN** its row reads "Agent finished" then a "Building" badge

#### Scenario: Agent crashed
- **WHEN** an entry is an `agent stalled` history entry in building with details `exit` `failed`
- **THEN** its row reads "Agent crashed on" then a "Building" badge, in the failure red, and no part of its note

#### Scenario: Agent timed out
- **WHEN** an entry is an `agent stalled` history entry in verification with details `exit` `timed-out`
- **THEN** its row reads "Agent timed out on" then a "Verification" badge

#### Scenario: Stalled before details
- **WHEN** an entry is an `agent stalled` history entry in building with no details
- **THEN** its row reads "Agent gave up on" then a "Building" badge

#### Scenario: Questions waiting
- **WHEN** an entry is a `needs-human` history entry in planning with details `on` `questions`
- **THEN** its row reads "Questions for you in" then a "Planning" badge, in amber

#### Scenario: Findings waiting
- **WHEN** an entry is a `needs-human` history entry in verification with no details, noted "7 finding(s) need a decision: factory finding list board-redesign"
- **THEN** its row reads "Findings to decide in" then a "Verification" badge, in amber

#### Scenario: Stopped for you
- **WHEN** an entry is a `needs-human` history entry in publishing with details `on` `other`
- **THEN** its row reads "Stopped in", a "Publishing" badge, then ", needs you", in amber

#### Scenario: Route
- **WHEN** an entry is a `route human` history entry in review noted "finding F7 needed a decision"
- **THEN** its row reads "Needs a person to merge", with no badge and no "F7"

#### Scenario: Plain event
- **WHEN** an entry is an agent session in building
- **THEN** its row reads "Agent started" then a "Building" badge, in the default text colour
