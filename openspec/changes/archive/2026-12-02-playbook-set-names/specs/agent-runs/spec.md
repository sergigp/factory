## MODIFIED Requirements

### Requirement: Playbook resolution
For an agent phase the system SHALL resolve the playbook declared under the phase's table
in the configuration in effect, shared by every project, with no built-in fallback. A
name SHALL be `<name>` or `<set>/<name>`, each part lowercase letters, digits and single
hyphens, starting with a letter, not ending with a hyphen and at most 50 characters.
`<name>` SHALL resolve to `<factory home>/playbooks/<name>.md` and `<set>/<name>` to
`<factory home>/playbooks/<set>/<name>.md`; the playbooks directory and a set folder MAY
be symlinks to directories. Resolution SHALL fail when the playbook is not declared, its
name is invalid, the file is missing or unusable, or it is written for another phase.
The system SHALL NOT list, read or validate any other file in the playbooks directory.

#### Scenario: Declared and present
- **WHEN** `[building] playbook = "rust-build"` and `<factory home>/playbooks/rust-build.md` says `phase: building`
- **THEN** the building phase's playbook is that file

#### Scenario: Declared in a set and present
- **WHEN** `[building] playbook = "typescript/build"` and `<factory home>/playbooks/typescript/build.md` says `phase: building`
- **THEN** the building phase's playbook is that file, and `factory status <task> --json` of a task in `building` shows its absolute path as `playbook`

#### Scenario: Symlinked playbooks directory and set folder
- **WHEN** `<factory home>/playbooks` is a symlink to a directory whose `typescript` is itself a symlink to a directory holding `build.md` with `phase: building`, and `[building] playbook = "typescript/build"`
- **THEN** the building phase's playbook is `<factory home>/playbooks/typescript/build.md`

#### Scenario: Not initialised
- **WHEN** there is no configuration
- **THEN** resolution fails with code `not-initialised`

#### Scenario: Not declared
- **WHEN** `[publishing]` declares no playbook
- **THEN** resolution fails with code `playbook-not-declared` and "no playbook declared for publishing; set `playbook` under [publishing] in the config"

#### Scenario: Invalid name
- **WHEN** the declared name is empty, has more than one `/`, an empty part, a part longer than 50 characters, or a part that is not lowercase letters, digits and single hyphens starting with a letter and not ending with a hyphen (e.g. `../audit`, `audit.md`, `Rust`, `rust_audit`, `1-audit`, `audit-`, `rust--audit`, `a/b/c`, `/x`, `x/`, `x//y`, `X/y`, `x/.y`)
- **THEN** resolution fails with code `invalid-input` and "playbook name must be <name> or <set>/<name>, each part kebab-case, starting with a letter and at most 50 characters: '<name>'"

#### Scenario: File missing
- **WHEN** `rust-audit.md` does not exist in the playbooks directory
- **THEN** resolution fails with code `playbook-not-found` and "playbook 'rust-audit' not found; create rust-audit.md in the playbooks directory (~/.factory/playbooks, or $FACTORY_HOME/playbooks)"

#### Scenario: File missing in a set
- **WHEN** `[building] playbook = "typescript/build"` and `typescript/build.md` does not exist in the playbooks directory
- **THEN** resolution fails with code `playbook-not-found` and "playbook 'typescript/build' not found; create typescript/build.md in the playbooks directory (~/.factory/playbooks, or $FACTORY_HOME/playbooks)"
- **AND** the project is not ready, with that message among `missing`

#### Scenario: Written for another phase
- **WHEN** `[building] playbook = "openspec-plan"` and that file says `phase: planning`
- **THEN** resolution fails with code `playbook-wrong-phase` and "playbook 'openspec-plan' is written for planning, but it is declared for building"

#### Scenario: Files next to a playbook are not read
- **WHEN** `typescript/build` resolves and `typescript/references/conventions.md` is unreadable or has no frontmatter
- **THEN** resolution succeeds; the agent is handed only the playbook's path
