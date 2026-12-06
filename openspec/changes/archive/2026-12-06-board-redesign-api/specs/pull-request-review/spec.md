## ADDED Requirements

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
