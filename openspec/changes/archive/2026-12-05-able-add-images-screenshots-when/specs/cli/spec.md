## MODIFIED Requirements

### Requirement: Task and project verbs
The binary SHALL be named `factory` and SHALL accept these verbs: `init [--repository <PATH>]`, `projects`, `config`, `add <DESCRIPTION> [--slug <SLUG>] [--image <PATH>]...`, `edit <TASK> <DESCRIPTION>`, `list [--waiting] [--all]`, `status|instructions|history|log|plan|build|gate|advance|close|remove <TASK>`, `feedback <TASK> <TEXT> [--image <PATH>]...`, `report <TASK> <OUTCOME> [--reason <REASON>]`, `cancel <TASK> [--force]`, `answer <TASK> [ANSWERS]... [--image <PATH>]...`, `run [TASK] [--follow]` and `scheduler status|pause|resume`.

#### Scenario: Help and version
- **WHEN** the user runs `factory --help`, `factory <verb> --help` or `factory --version`
- **THEN** the help or `factory <version>` (e.g. `factory 0.1.0`) is printed and the exit status is 0

#### Scenario: Outcome validated by the server
- **WHEN** the user runs `factory report t finished`
- **THEN** the outcome `finished` is sent as typed and the server's refusal is reported (outcomes are `done`, `plan-gap`, `needs-human`; see `phase-gates`)

#### Scenario: Follow needs a task
- **WHEN** the user runs `factory run --follow`
- **THEN** it fails as a usage error because `<TASK>` is required

#### Scenario: Log of a task
- **WHEN** the user runs `factory log add-due-dates`
- **THEN** the task's timeline is printed in its text form (see `task-timeline`), or as its JSON view with `--json`

#### Scenario: Edit needs a description
- **WHEN** the user runs `factory edit add-due-dates`
- **THEN** it fails as a usage error because `<DESCRIPTION>` is required

#### Scenario: Edit prints the task
- **WHEN** the user runs `factory edit add-due-dates "Add due dates and an overdue filter"` on a backlog task
- **THEN** the task view is printed with the new description, or as JSON with `--json` (see `task-lifecycle`)

### Requirement: Task view text
The human view of a task (`status`, `add`, `plan`, `build`, `feedback`, `report`, `answer`, `close`, `cancel`, `run`) SHALL be a line `<slug>  [<phase>]` followed by indented lines with labels padded to 14 characters, each only when it has a value, ending with `waits on:` and one `next:` line per legal command.

#### Scenario: New task
- **WHEN** the user runs `factory add "Add due dates to todos"`
- **THEN** stdout is `add-due-dates-todos  [backlog]`, `  description:  Add due dates to todos`, `  waits on:     human`, `  next:         factory plan add-due-dates-todos`

#### Scenario: Optional lines in order
- **WHEN** a task has values for them
- **THEN** `title:` comes before `description:`, and after `description:` come `note:`, `comment:`, `blocked:`, `reported:`, `failed gates: <n> (a human is needed at <cap+1>)`, `failed on:`, `pull request:`, `worktree:`, `branch:`, `task files:`, one `attachment:` line per attachment, `plan:`, `playbook:` (or `playbook:     none, the phase cannot run: <problem>`), `waits on:`, `agent:        running`, `problem:`, then the `next:` lines

#### Scenario: Titled task
- **WHEN** the user runs `factory status add-due-dates-todos` on a task titled "Due dates for todos"
- **THEN** the line after `add-due-dates-todos  [backlog]` is `  title:        Due dates for todos`, followed by `  description:  Add due dates to todos`

#### Scenario: Attachments in the status
- **WHEN** the user runs `factory status add-due-dates` on a task with `01-screenshot.png`
- **THEN** after `  task files:   <task dir>` comes `  attachment:   <task dir>/attachments/01-screenshot.png`

## ADDED Requirements

### Requirement: Images on add, answer and feedback
`--image <PATH>`, repeatable, SHALL attach each image to the task (see `task-attachments`), in the order given, its media type taken from the file's extension (`.png`, `.jpg`, `.jpeg`, `.gif`, `.webp`, any case) and its given name from the file name. Every image SHALL be read and checked before anything is sent, so a bad image changes nothing. `add` SHALL attach after adding the task; `answer` and `feedback` SHALL attach before their move. What is printed is the verb's usual task view.

#### Scenario: Add with a screenshot
- **WHEN** the user runs `factory add "Fix the overflowing list" --image ~/shots/bug.png`
- **THEN** the task is added, `bug.png` is attached as `01-bug.png`, and the new task's view is printed

#### Scenario: Answer and feedback with images
- **WHEN** the user runs `factory answer add-due-dates Q1=b --image mockup.jpg` on a blocked task, or `factory feedback add-due-dates "match this" --image mockup.jpg` on a task in `ready-to-build`
- **THEN** `mockup.jpg` is attached, then the task is answered or sent back, and its view is printed

#### Scenario: Not an image
- **WHEN** the user runs `factory add "Fix it" --image notes.txt`
- **THEN** it fails with `invalid-input` "'notes.txt' is not a PNG, JPEG, GIF or WebP image" and no task is added

#### Scenario: Image that cannot be read
- **WHEN** the user runs `factory add "Fix it" --image missing.png` and there is no such file
- **THEN** it fails with `invalid-input` "could not read the image 'missing.png': <reason>" and no task is added

#### Scenario: Image too large
- **WHEN** the user runs `factory feedback add-due-dates "see this" --image huge.png` and the file has more than 10 MiB
- **THEN** it fails with `invalid-input` "an image must be at most 10 MiB, not <n> bytes" and the task stays in `ready-to-build`
