## MODIFIED Requirements

### Requirement: Timeline text form
As text, the timeline SHALL print one line per entry, oldest first, as `YYYY-MM-DD HH:MM:SS  [<phase>]  <what>`: a history entry's `<what>` as `history` prints it, a session as `session <log>: <ended or "no end recorded">[, <m>m <s>s], reported <outcome or "nothing">`, a run failure as `run failed: <message>`, a gate as `gate passed` or `gate failed` followed by its checks. The duration SHALL be left out when the session has none recorded. A task with no entry SHALL print `<slug>  nothing logged`.

#### Scenario: Session line
- **WHEN** a building session logging to `20261202T115000Z-building.jsonl` exited with status 1 after 75 seconds and reported nothing
- **THEN** its line ends `[building]  session 20261202T115000Z-building.jsonl: the agent exited with status 1, 1m 15s, reported nothing`

#### Scenario: Failed gate lines
- **WHEN** a building gate failed on `lint` with detail "`cargo clippy` failed:\nwarning: unused"
- **THEN** it prints `[building]  gate failed`, then one line per check, `    pass  build`, `    pass  test`, `    FAIL  lint`
- **AND** after the failed check its detail, "`cargo clippy` failed:" and `warning: unused`, each line indented 10 spaces
