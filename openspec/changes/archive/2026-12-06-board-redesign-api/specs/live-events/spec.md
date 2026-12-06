## ADDED Requirements

### Requirement: Following the last lines of a log
`GET …/logs?follow=true` SHALL take `tail=N`, a whole number: the stream SHALL then start with only the last N whole lines written so far (all of them when fewer, none for 0), then go on as "Following a live log" says; for a log that is over, its last N lines, then `end`. Without `tail` the log SHALL be sent from its first line.

#### Scenario: Tail of a live log
- **WHEN** a session has written `one\ntwo\nthree\n`, a client follows with `tail=2`, and the session then writes `four\n` and ends
- **THEN** the client receives `data: two`, `data: three`, `data: four`, then `event: end`

#### Scenario: Tail of a log that is over
- **WHEN** a task's newest log is `one\ntwo\n`, no session is at work, and a client follows with `tail=1`
- **THEN** it receives `data: two` then `event: end`
