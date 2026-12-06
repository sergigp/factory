## MODIFIED Requirements

### Requirement: List archived flags
`factory list` SHALL take `--archived`, with `--sort <newest|cost|longest>` for the order and `--offset <N>` and `--limit <N>` for paging, and answer the archived list (see `task-lifecycle`). `--archived` combined with `--waiting` or `--all`, or `--sort`, `--offset` or `--limit` without `--archived`, SHALL be a usage error. An unknown `--sort` value SHALL fail as the list refuses it.

#### Scenario: Archived with all
- **WHEN** the user runs `factory list --archived --all`
- **THEN** it fails as a usage error

#### Scenario: Sort without archived
- **WHEN** the user runs `factory list --sort cost`
- **THEN** it fails as a usage error

#### Scenario: Next page
- **WHEN** the user runs `factory list --archived --offset 50`
- **THEN** the archived list is asked for with `offset` 50 and the default `limit`

#### Scenario: Most expensive
- **WHEN** the user runs `factory list --archived --sort cost`
- **THEN** the archived list is asked for with `sort` `cost`

### Requirement: Archived list text
`list --archived` SHALL print one line per task: the UTC date of `closed_at` (`YYYY-MM-DD`), two spaces, the outcome padded to 9, a space, `PR #<n>` (or `-` without a pull request) padded to 8, a space, the agent time padded to 9 ("<1 m" under a minute, "<m> m" under an hour, "<h> h <mm> m" above, `-` for none), a space, the cost as `$<dollars>.<cents>` padded to 8, a space, the slug, then two spaces and the title when it has one. With `more`, a last line SHALL say `more: factory list --archived[ --sort <sort>] --offset <next offset>`, the sort only when it is not `newest`. With no task it SHALL print `no archived tasks`.

#### Scenario: Two archived tasks
- **WHEN** `pin-todos` "Pin todos" merged on 2026-12-01 with pull request 41 after 11400 agent seconds costing $31.20, and `remote-sync` without a title was cancelled on 2026-11-28 with no agent session
- **THEN** `factory list --archived` prints `2026-12-01  merged    PR #41   3 h 10 m  $31.20   pin-todos  Pin todos` then `2026-11-28  cancelled -        -         $0.00    remote-sync`

#### Scenario: More to read
- **WHEN** 60 tasks are archived and the user runs `factory list --archived`
- **THEN** 50 lines are printed, then `more: factory list --archived --offset 50`

#### Scenario: More to read by cost
- **WHEN** 60 tasks are archived and the user runs `factory list --archived --sort cost`
- **THEN** 50 lines are printed, most expensive first, then `more: factory list --archived --sort cost --offset 50`

#### Scenario: Empty archive
- **WHEN** no task is archived
- **THEN** `factory list --archived` prints `no archived tasks`
