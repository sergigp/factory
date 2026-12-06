## ADDED Requirements

### Requirement: Project activity
The factory SHALL answer the activity of a project: the timeline entries (see "Timeline query") of every task of the project, closed and cancelled ones included, merged newest first, each with the slug (`task`) and title (`title`, null while untitled) of its task. Questions asked and answered SHALL appear as the history entries that record them (`needs-human`, `answered`). Session entries SHALL carry no `usage`. The activity SHALL hold at most `limit` entries (1 to 200, 50 when not given), and with `before` only entries strictly older than that time. A `limit` outside 1–200 SHALL be refused with `invalid-input` "limit must be between 1 and 200, not <n>", a `before` that is not an RFC 3339 time with `invalid-input` "before must be an RFC 3339 time, not '<value>'".

#### Scenario: Newest first across tasks
- **WHEN** task `add-due-dates` (title "Add due dates") was created at 10:00 and task `json-output` (no title) was created at 11:00, and the activity is read
- **THEN** the entries are the `history` entry `created` of `json-output` with `title: null`, then the `history` entry `created` of `add-due-dates` with `title: "Add due dates"`

#### Scenario: A page before a time
- **WHEN** the activity is read with `limit=1` and `before` the time of the newest entry
- **THEN** it holds only the next older entry

#### Scenario: Limit out of range
- **WHEN** the activity is read with `limit=0`
- **THEN** it is refused with `invalid-input` "limit must be between 1 and 200, not 0"

#### Scenario: Unreadable before
- **WHEN** the activity is read with `before=yesterday`
- **THEN** it is refused with `invalid-input` "before must be an RFC 3339 time, not 'yesterday'"
