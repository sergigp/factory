# pull-request-review Specification

## Purpose
TBD - created by archiving change take-pr-published-merged-review. Update Purpose after archive.

## Requirements

### Requirement: Watching a pull request in review
A task in `review` or `merging` SHALL be watched by the server (see `scheduler`): each watch reads the task's pull request with `gh` from the repository's main checkout (state, head commit and its commit date, mergeability, how far it is behind its base branch, the checks of the head commit, changed files, labels, reviews, inline review comments and conversation comments) and acts on it as the requirements below say. A watch SHALL save the task only when something changed. A watch that fails (`gh` or `git` failing) SHALL leave the task as its last saved move left it and SHALL fail with code `internal`, naming the command that failed.

#### Scenario: Nothing new
- **WHEN** a task in review is watched, its CI is still running and nothing else changed since the last watch
- **THEN** the task, its history and its `updated_at` are unchanged

#### Scenario: gh fails
- **WHEN** `gh` fails with `HTTP 502: Bad Gateway` while a task in review is watched
- **THEN** the watch fails with code `internal` and a message naming the `gh` command and `HTTP 502: Bad Gateway`, and the task is unchanged

### Requirement: Reasons for a revise round
A watch of a task in `review`, not blocked, whose pull request is open SHALL collect the round's reasons, in this order: `rebase` when GitHub says the pull request conflicts with its base branch, or when a rebase the factory tried could not be done (see "Bringing a pull request up to date"); `ci` when a check of the head commit failed, errored, was cancelled, timed out or needs an action; `comments` when a comment waits for an outcome (see "Comments of a pull request"). With at least one reason the task SHALL move to `revise` with history event `revise` whose note is the reasons joined by `, `, its `revise_reasons` set to them, its revise round count (what the round cap counts, see "Review round cap") increased by one, its revise round number increased by one, and every comment that waits for an outcome stamped with that round number. The round number SHALL never be reset, so that each round of a task has its own number. Pending checks and a mergeability GitHub has not computed yet SHALL be no reason: the task waits.

#### Scenario: Comments
- **WHEN** a person left an inline review comment that has no outcome
- **THEN** the task moves to `revise` with reasons `comments` and history `revise: comments`

#### Scenario: Changes requested
- **WHEN** a person submitted a review with changes requested and the summary "split this up"
- **THEN** the task moves to `revise` with reason `comments`, and the review summary is a comment of the round

#### Scenario: Conflicts
- **WHEN** GitHub says the pull request conflicts with its base branch
- **THEN** the task moves to `revise` with reason `rebase`

#### Scenario: Red CI
- **WHEN** the check `test` of the head commit failed
- **THEN** the task moves to `revise` with reason `ci`

#### Scenario: Several reasons in one round
- **WHEN** the pull request conflicts, the check `lint` failed and two comments wait for an outcome
- **THEN** the task moves to `revise` once, with history `revise: rebase, ci, comments`, `revise_reasons` `["rebase", "ci", "comments"]`, and both comments stamped with the round

#### Scenario: CI still running
- **WHEN** a check of the head commit is pending and nothing else is wrong
- **THEN** the task stays in review with `waiting_for` `checks`

### Requirement: Bringing a pull request up to date
When the pull request of a task in `review`, not blocked, is behind its base branch and GitHub does not say it conflicts, the factory SHALL rebase the task's branch itself, in its worktree, onto the base branch fetched from `origin`, and push it with `git push --force-with-lease`, with no agent and no revise round, recording history event `rebased` with note `onto <base branch>`. When the worktree has uncommitted files, the rebase stops on a conflict (it is then aborted) or the push is refused, the factory SHALL instead send the task to `revise` with reason `rebase`.

#### Scenario: Behind, no conflicts
- **WHEN** `main` moved, the pull request is 2 commits behind and does not conflict
- **THEN** the branch is rebased onto `origin/main` and force-pushed with lease, the history gains `rebased: onto main`, and the task stays in review with its revise round count unchanged

#### Scenario: Rebase stops on a conflict
- **WHEN** the pull request is behind and the rebase stops on a conflict GitHub did not report
- **THEN** the rebase is aborted, the branch is as it was, and the task moves to `revise` with reason `rebase`

### Requirement: Comments of a pull request
Each watch SHALL store every comment of the pull request in `<project home>/tasks/<slug>/comments.json`, keeping the outcomes already recorded: inline review comments (id `r<GitHub id>`, with file and line), conversation comments (`c<GitHub id>`), and review summaries (`v<GitHub id>`) that request changes, or that have a body and do not approve. The body of an approving review, and a pending review not submitted yet, SHALL NOT be a comment. Each comment SHALL carry its author's login and whether the author is a `bot`: GitHub says the account is a bot, its login ends with `[bot]`, or it is listed in `[review] bots`; otherwise a `person`. A comment SHALL wait for an outcome when it has none, unless the factory posted it (a `--reply`, see "Recording a comment's outcome") or it is an approval command (see "Approval of a human route"). A comment with an outcome SHALL never wait again; a new comment in its thread, by its author or anyone, is a comment of its own that waits.

#### Scenario: Author adds to an answered thread
- **WHEN** comment `r12` has outcome `done` and its author replies in the same thread
- **THEN** the reply is a new comment `r13` that waits for an outcome, and the next watch sends the task to `revise` with reason `comments`

#### Scenario: Approval with a body
- **WHEN** alice approves the head commit on GitHub with the body "LGTM"
- **THEN** no comment is stored for that review, nothing waits for an outcome, and the task is not sent to `revise`

#### Scenario: Factory replies are not comments to answer
- **WHEN** the factory posted a reply `r14` to `r12`
- **THEN** `r14` never waits for an outcome and `factory comments` does not list it

#### Scenario: Bot author
- **WHEN** `[review] bots = ["coderabbit"]` and comments come from `coderabbit`, `dependabot[bot]` and `alice`
- **THEN** their authors are `bot`, `bot` and `person`

### Requirement: Listing comments
`factory comments <task>` SHALL list the task's stored comments, oldest first, leaving out the ones the factory posted, as `[{ "id", "kind", "author", "bot", "path", "line", "body", "created_at", "round", "outcome" }]`, `kind` being `inline`, `conversation` or `review`, `path` and `line` null when not inline, `round` the revise round the comment was handed to (or null), and `outcome` null or `{ "kind", "note", "finding", "question", "follow_up", "reply" }`. As text it SHALL print one line per comment: `<id>  <author>[ (bot)]  [<path>:<line>]  <outcome kind>: <note>` or `waiting`, then the body indented. It SHALL fail with `not-found` for a missing task.

#### Scenario: A task with two comments
- **WHEN** `r12` by alice on `src/todo.rs:42` is done with note "renamed" and `c7` by bob has no outcome
- **THEN** the text lists `r12  alice  src/todo.rs:42  done: renamed` and `c7  bob  waiting`, each followed by its body

### Requirement: Revise round instructions
The instructions of a task in `revise` (see `agent-runs`) SHALL say, after the brief, the round's number (the never-reset round number) and reasons (`Revise round <n>: <reasons>`), then each comment stamped with that round number, and no other, with its id, author and whether a person or a bot, file and line when inline, and its body, before the skill's text.

#### Scenario: Round with a comment
- **WHEN** a task is in revise round 2 for `ci, comments` with comment `r12` by `alice` on `src/todo.rs:42` reading "rename this"
- **THEN** its instructions show "Revise round 2: ci, comments" and a comment entry `r12 · alice (person) · src/todo.rs:42` followed by "rename this"

#### Scenario: Round after a person answered the round cap
- **WHEN** `r12` was answered in round 1, the task was blocked at the round cap after round 3, a person answered it, and the next watch sends it to revise for a new comment `c20`
- **THEN** its instructions show "Revise round 4: comments" and list `c20` only, and the `comments answered` gate check of that round looks only at `c20`

### Requirement: Recording a comment's outcome
`factory comment <task> <comment-id> <done|question|follow-up|finding> --note "<line>" [--reply "<text>"] [--finding <id>] [--question <id>]` SHALL record the outcome of a stored comment of a task in `revise`, not blocked, and reply with the comment. The note MUST NOT be blank. `question` SHALL need `--question` naming a question of the task, and `finding` `--finding` naming a finding of the task. With `--reply`, the factory SHALL first post the text as a reply in the comment's thread (an inline comment's thread, or a conversation comment quoting the comment for the other kinds), remember the posted comment as its own, and record its id as the outcome's `reply`; if posting fails nothing is recorded. `follow-up` SHALL create, the first time a comment gets it, a backlog task whose description is the note, whose slug is derived from it (with `-2`, `-3`… when taken) and whose `follow_up_of` is this task, recorded as the outcome's `follow_up`. An outcome MAY be replaced while the task is in `revise`. Each record SHALL add history event `comment <id> <outcome>` with the note, followed by ` (follow-up <slug>)` for a follow-up.

#### Scenario: Done with a reply
- **WHEN** an agent runs `factory comment add-due-dates r12 done --note "renamed" --reply "Renamed in 3f2a1c0."` on a task in revise
- **THEN** the reply is posted in `r12`'s thread, `r12`'s outcome is `done` with note `renamed` and the posted reply's id, and the history gains `comment r12 done: renamed`

#### Scenario: Follow-up creates a linked task
- **WHEN** an agent records `follow-up --note "Export todos as CSV"` for `c7`
- **THEN** a backlog task `export-todos-csv` is created with description "Export todos as CSV" and `follow_up_of` `add-due-dates`, `c7`'s outcome names it, and the history gains `comment c7 follow-up: Export todos as CSV (follow-up export-todos-csv)`

#### Scenario: Finding outcome
- **WHEN** an agent records `finding --finding F3 --note "behaviour change, left to a person"` for `r15` and F3 exists
- **THEN** `r15`'s outcome is `finding` naming F3

#### Scenario: Question without its id
- **WHEN** an agent records `question --note "which format?"` without `--question`
- **THEN** it fails with code `invalid-input` and message `a question outcome needs --question <id>`, and nothing is recorded

#### Scenario: Unknown comment
- **WHEN** an agent records an outcome for `r99`, which the task does not have
- **THEN** it fails with code `comment-not-found` and message `comment 'r99' not found`

#### Scenario: Outside revise
- **WHEN** an outcome is recorded on a task in review
- **THEN** it fails with code `illegal-move` and message `cannot record a comment outcome on a task in review`

#### Scenario: Reply cannot be posted
- **WHEN** posting the reply fails
- **THEN** the command fails with code `internal` and the comment keeps no outcome

### Requirement: Merge route
Each task SHALL have a `route`, `auto` or `human`, with its `reasons`, decided by the factory when a watch first sees the task in review and again, before anything else the watch does with an open pull request, whenever any of these changed since the last decision: the pull request's head commit, the reported risks, the findings of the task that ever needed a decision, or the comments' `finding` outcomes (with the severity of the finding each names). A task in `merging` SHALL have its route brought up to date the same way on the pull request read again just before the merge, and the merge SHALL use that route. The route SHALL be `human` when any of these applies, each one a reason:
- no complexity was reported (`no complexity reported`);
- `[review] auto_merge` is `never` (`auto_merge is never`), or the highest complexity ever reported for the task is above it (`complexity <c> is above auto_merge = <limit>`);
- the pull request changes a file matching a glob of `[review] human_paths` (`touches <file> (<glob>)`);
- the last report has deploy steps (`the last report has deploy steps`) or needs a manual rollback (`the last report needs a manual rollback`);
- a finding of the task was ever `needs-decision`, even if decided since (`finding <id> needed a decision`);
- a comment's `finding` outcome points at a finding above `low` (`revise finding <id> is <severity>`);
- a command of `[review] human_checks`, run with `sh -c` in the task's worktree, exits non-zero (`human check '<name>' failed`);
- a person forced it (`forced by a person[: <reason>]`).
Otherwise the route SHALL be `auto`. A route that is `human` SHALL stay `human`, keeping its reasons and adding new ones, until a person sets it to `auto` (see "Setting the route by hand"). Each change of the route or its reasons SHALL add history event `route <auto|human>` with the reasons joined by `; ` as note (`set by a person` for a person's `auto`).

#### Scenario: Low change on a solo project
- **WHEN** `auto_merge = "high"`, publishing reported `--complexity low`, nothing matches `human_paths` and no finding ever needed a decision
- **THEN** the route is `auto` with no reasons and the history gains `route auto`

#### Scenario: Above the project limit
- **WHEN** `auto_merge = "low"` and the report said `medium`
- **THEN** the route is `human` with reason `complexity medium is above auto_merge = low`

#### Scenario: Human paths
- **WHEN** `human_paths = ["migrations/**"]` and the pull request changes `migrations/0003_due.sql`
- **THEN** the route is `human` with reason `touches migrations/0003_due.sql (migrations/**)`

#### Scenario: Agent cannot lower the complexity
- **WHEN** publishing reported `high` and a later revise round reports `low`, with `auto_merge = "medium"`
- **THEN** the task's `complexity` stays `high` and the route stays `human`

#### Scenario: Human stays human
- **WHEN** the route became `human` because `human check 'coverage'` failed, and a later push makes that check pass
- **THEN** the route stays `human` with that reason

#### Scenario: Finding decided long ago
- **WHEN** verification recorded F2 as `needs-decision` and a person decided `leave`
- **THEN** the route is `human` with reason `finding F2 needed a decision`

#### Scenario: Revise finding above low
- **WHEN** a comment's outcome is `finding` F4, of severity `medium`
- **THEN** the route is `human` with reason `revise finding F4 is medium`

#### Scenario: Finding outcome recorded without a push
- **WHEN** a task with route `auto` is sent to revise, the agent records `factory comment … r15 finding --finding F4` (F4 `medium`) and reports `done` without pushing and without `--complexity`, and the pull request is green and mergeable
- **THEN** the next watch decides the route again on the same head: it is `human` with reason `revise finding F4 is medium`, the history gains `route human: revise finding F4 is medium`, and the task waits for `approval` instead of merging

#### Scenario: Needs-decision finding recorded in revise without a push
- **WHEN** a task with route `auto` records finding F5 as `needs-decision` in revise, a person decides it, and the task is back in review with the same head
- **THEN** the next watch decides the route `human` with reason `finding F5 needed a decision`

#### Scenario: Deploy steps
- **WHEN** the last report has `--deploy-steps`
- **THEN** the route is `human` with reason `the last report has deploy steps`

#### Scenario: Task stored before routes
- **WHEN** a task stored as `published` with no reported complexity is watched
- **THEN** it is read as `review` and its route is `human` with reason `no complexity reported`

### Requirement: Route label on the pull request
After deciding a route the factory SHALL make the pull request carry the label `route:auto` or `route:human` matching it, and not the other, creating the label in the repository when it does not exist. It SHALL change labels only when the pull request's labels do not already match.

#### Scenario: Route changes to human
- **WHEN** a pull request labelled `route:auto` gets route `human`
- **THEN** it is labelled `route:human` and no longer `route:auto`

### Requirement: Setting the route by hand
`factory route <task> <human|auto> [--reason "<text>"]` SHALL let a person set the route of a task in any phase but `backlog`, `closed` and `cancelled`, and reply with the task. `human` SHALL always be accepted, with reason `forced by a person[: <reason>]`. `auto` SHALL be accepted only when, evaluated afresh, no rule of "Merge route" applies; otherwise it SHALL fail with code `human-route-required` and message `the route stays human: <reasons joined by "; ">`. After a person's `auto`, the next decisions start afresh and turn the route `human` again if a rule applies.

#### Scenario: Force human
- **WHEN** a person runs `factory route add-due-dates human --reason "I want to see it"` on a task in review whose route is `auto`
- **THEN** its route is `human` with reason `forced by a person: I want to see it` and the history gains that change

#### Scenario: Back to auto
- **WHEN** a person forced `human` on a task whose report is `low`, with `auto_merge = "medium"` and no other rule applying, and then runs `factory route add-due-dates auto`
- **THEN** its route is `auto` and the history gains `route auto: set by a person`

#### Scenario: Auto refused by a hard rule
- **WHEN** the pull request touches `migrations/0003_due.sql`, matching `human_paths`, and a person runs `factory route add-due-dates auto`
- **THEN** it fails with code `human-route-required` and message `the route stays human: touches migrations/0003_due.sql (migrations/**)`

#### Scenario: Auto refused above the limit
- **WHEN** `auto_merge = "never"` and a person runs `factory route add-due-dates auto`
- **THEN** it fails with code `human-route-required`

### Requirement: Ready to merge
A task in `review`, not blocked, SHALL be ready to merge when its pull request is open, every check of the head commit passed (no checks at all counts as passed), GitHub says it is mergeable, it is not behind its base branch, and no comment waits for an outcome; and, for route `human`, a person approved after the last push (see "Approval of a human route"). A ready task SHALL move to `merging` with history event `ready to merge` (note `route auto`, or `route human, approved by <login>`) and be merged in the same watch (see "Merging"). A task that is not ready SHALL show what it waits for in `waiting_for`: `checks`, `mergeability` or `approval`.

#### Scenario: Auto route, all green
- **WHEN** a task with route `auto` has all checks passed, is mergeable, up to date, and no comment waits
- **THEN** it moves to `merging` with `ready to merge: route auto`, and on to `closed` once merged

#### Scenario: Human route without approval
- **WHEN** a task with route `human` is green, mergeable and up to date, and nobody approved
- **THEN** it stays in review with `waiting_for` `approval`, waiting on `human`

### Requirement: Approval of a human route
Only reviews and comments by authors who are not bots SHALL count. Each person's standing verdict SHALL be their latest submitted GitHub review in state `APPROVED` or `CHANGES_REQUESTED` (reviews in state `COMMENTED`, `DISMISSED` or `PENDING` are no verdict) or their latest valid `/approve` comment, whichever is later; a valid `/approve` comment is a conversation comment whose first line is `/approve`, not posted by the factory, created after the head commit's commit date and after the task last entered `review`, and it counts as an approval of the head commit. A human route SHALL be approved when no person's standing verdict is `CHANGES_REQUESTED` of the head commit and at least one person's standing verdict is an approval of the head commit; the approver named is that person (the earliest such one). `factory approve <task>` SHALL post a `/approve` conversation comment on the task's pull request as the logged-in `gh` user and reply with the task; it SHALL be refused with `illegal-move` outside `review`. An approval command comment SHALL never wait for an outcome.

#### Scenario: Approve from the command line
- **WHEN** a person runs `factory approve add-due-dates` on a green, mergeable task in review with route `human`
- **THEN** a comment `/approve` is posted on its pull request, and the next watch moves the task to `merging` with `ready to merge: route human, approved by <login>`

#### Scenario: Approval before the last push
- **WHEN** alice approved commit `a1b2c3` on GitHub and the factory then pushed a rebase
- **THEN** the approval does not count and the task waits for `approval`

#### Scenario: Approval from a bot
- **WHEN** only `ci-bot[bot]` approved the head commit
- **THEN** the task waits for `approval`

#### Scenario: Approved, then changes requested by the same reviewer
- **WHEN** alice approved head `3f2a1c0` and later requested changes on `3f2a1c0`, and the revise round answers her summary without pushing
- **THEN** the task waits for `approval`; it does not merge

#### Scenario: Changes requested by another reviewer
- **WHEN** alice approved head `3f2a1c0` and bob then requested changes on `3f2a1c0`
- **THEN** the task waits for `approval` while bob's request stands, and is ready once bob approves `3f2a1c0` or posts a valid `/approve`

#### Scenario: A comment-only review does not lift an approval
- **WHEN** alice approved head `3f2a1c0` and later left a `COMMENTED` review on it
- **THEN** alice's standing verdict is still her approval

#### Scenario: Approve outside review
- **WHEN** a person runs `factory approve` on a task in building
- **THEN** it fails with code `illegal-move` and message `cannot approve a task in building`

### Requirement: Merging
A task in `merging` SHALL be merged by the factory: it SHALL read the pull request again and go back to `review`, not blocked, with history event `merge postponed` and the reason as note, when it is no longer open and green, mergeable and ready for its route; otherwise it SHALL run `gh pr merge` with the method of `[merging] method` (`squash`, `merge` or `rebase`) or, when none is set, the first the repository allows in that order, pinned with `--match-head-commit` to the head commit it checked. Once merged the factory SHALL do the close cleanup (see `worktrees-and-pull-requests`) and move the task to `closed` with history event `merged` and the method as note. A merge that `gh` refuses SHALL move the task back to `review`, blocked with `merge failed: <gh's error>`, with history event `merge failed`; the factory SHALL NOT try again until a person answers. A cleanup that finds uncommitted files SHALL leave the task in `merging`, blocked with the `work-would-be-lost` message, for a person to clean up and `factory close` it.

#### Scenario: Merged by the factory
- **WHEN** a task in merging is still ready and `[merging] method = "squash"`
- **THEN** the factory runs `gh pr merge <url> --squash --match-head-commit <sha>`, removes the worktree and the branch, and the task is `closed` with `merged: squash`

#### Scenario: Repository's own method
- **WHEN** no method is set and the repository allows only merge commits
- **THEN** the factory merges with `--merge`

#### Scenario: A push raced the merge
- **WHEN** `gh pr merge` fails because the head moved
- **THEN** the task is in `review`, blocked with `merge failed: <gh's error>`, and no second merge is tried

#### Scenario: Not ready any more
- **WHEN** a task is in merging and a new comment arrived since it became ready
- **THEN** it goes back to `review`, not blocked, with `merge postponed`, and the next watch sends it to `revise`

### Requirement: Merged or closed outside the factory
A watch of a task in `review` or `merging`, blocked or not, SHALL move it to `closed` when its pull request was merged by someone else (history event `merged outside`) or closed without merging (history event `pull request closed`), doing the close cleanup as for a merge; uncommitted files block it in its phase as in "Merging".

#### Scenario: Merged on GitHub by a person
- **WHEN** a person merged the pull request of a task in review
- **THEN** the next watch removes its worktree and branch and the task is `closed` with `merged outside`

#### Scenario: Closed without merging
- **WHEN** the pull request of a blocked task in review was closed
- **THEN** the next watch moves it to `closed` with `pull request closed`

### Requirement: Review round cap
The revise rounds of a task SHALL be capped by `[review] max_rounds` (default 3), counted since the task entered `review` from `publishing` or a person last answered it in `review`. When a watch finds reasons for a round and the cap is reached, the task SHALL stay in `review`, blocked with `round cap reached in review: <n> revise round(s); <reasons>`, with history event `round cap reached`. Answering it SHALL reset the count, not the round number, and the next watch SHALL start a round.

#### Scenario: Fourth round refused
- **WHEN** a task with `max_rounds = 3` went to revise three times and a new comment arrives
- **THEN** it is blocked in review with `round cap reached in review: 3 revise round(s); comments`, waiting on `human`

#### Scenario: Answered
- **WHEN** a person answers it
- **THEN** its count is 0 and the next watch moves it to `revise`

### Requirement: Review in the task view
Every task view SHALL carry `route` (`{ "kind": "auto"|"human", "reasons": [<text>], "set_by_person": <bool> }` or null), `complexity` (the highest complexity reported, or null), `revise_rounds` and `review_round_cap` (the count and `[review] max_rounds`), `revise_reasons` (the reasons of the last revise round), `waiting_for` (`checks`, `mergeability`, `approval` or null), `comments_waiting` (how many comments wait for an outcome) and `follow_up_of` (or null). As text, `factory status` SHALL show `route: <kind>` followed by its reasons, and `waiting for: <what>` in review.

#### Scenario: Status of a human-route task
- **WHEN** a task in review has route `human` for `touches migrations/0003_due.sql (migrations/**)` and waits for approval
- **THEN** its view has that route, `waiting_for` `approval`, `waits_on` `human`, and its text shows `route: human (touches migrations/0003_due.sql (migrations/**))` and `waiting for: approval`

### Requirement: Pull request status in the task view
Each watch of a task's pull request SHALL record on the task the status it read: `state` (`open`, `merged`, `closed`), `review` (`approved` when the latest decision of every reviewer who decided is an approval, `changes-requested` when any reviewer's latest decision requests changes, `none` otherwise), `up_to_date` (the branch has every commit of its base), and `checks`, each `{name, result}` with `result` one of `passed`, `failed`, `pending`, `skipped`, in the order GitHub lists them. Recording it SHALL add no history entry and SHALL leave `updated_at` alone. The task view SHALL carry it as `pull_request_status`, null for a task never watched; a stored task without it SHALL be read as never watched. A watch whose only change is the status SHALL still publish `changed` for the task.

#### Scenario: Status after a watch
- **WHEN** a task in review is watched and its pull request is open, approved by alice, one commit behind its base, with check `lint` that succeeded and check `test` still running
- **THEN** its view has `pull_request_status` `{"state": "open", "review": "approved", "up_to_date": false, "checks": [{"name": "lint", "result": "passed"}, {"name": "test", "result": "pending"}]}`, and its `updated_at` and history are unchanged

#### Scenario: Changes requested after an approval
- **WHEN** alice approved and bob then requested changes
- **THEN** `review` is `changes-requested`

#### Scenario: Never watched
- **WHEN** a task in publishing has a pull request no watch has read yet
- **THEN** its view has `pull_request_status: null`

#### Scenario: Only the checks changed
- **WHEN** a watch finds the task as before except that check `test` passed
- **THEN** listeners receive `changed` for the task
