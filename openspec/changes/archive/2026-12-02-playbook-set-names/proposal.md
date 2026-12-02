# Proposal

## Why

Playbooks are moving to their own repository, `factory-playbooks`, organised as one folder
per set (`typescript/`, `rust/`) plus `shared/`, each with a `references/` folder the
playbooks point to by relative path. Today a playbook name is a single kebab-case word
that resolves to `~/.factory/playbooks/<name>.md`, so a playbook cannot live in a set
folder.

## What Changes

- A playbook name is `<name>` (as today) or `<set>/<name>`. Each part keeps today's rules
  (kebab-case, starts with a letter, no trailing `-`, no `--`) and is at most 50
  characters. At most one `/`; no empty part, no `.`/`..`, no leading or trailing `/`,
  so a name can never leave the playbooks directory.
- `<set>/<name>` resolves to `~/.factory/playbooks/<set>/<name>.md`; `<name>` still
  resolves to `~/.factory/playbooks/<name>.md`. Existing configs need no migration.
- The `invalid-input` message for a bad name states the new rule. `playbook-not-found`
  names the file it expected relative to the playbooks directory
  (`create typescript/build.md in the playbooks directory`).
- The playbooks directory and a set folder may be symlinks to directories.
- Config stays per phase; no set-level key. Names are still validated when a phase's
  playbook is looked up (readiness, `factory status`, runs), not when the config is
  parsed.
- The frontmatter `name` is not read by the factory and stays unused; `phase` still must
  match the declaring table.
- The factory never lists, reads or validates files next to a playbook (`references/`),
  and never scans the playbooks directory.
- `factory init`'s commented config hint mentions both forms.
- `factory serve` creates the factory home (`~/.factory`, or `$FACTORY_HOME`) when it
  starts, if missing, but never the playbooks directory, so a library can be linked in as
  `~/.factory/playbooks` once the server has started.
- Docs: docs/playbooks.md (resolution, sets as folders, `shared/`, references, rule 7),
  README.md (configuration example, "Where things live", install by linking the whole
  directory after `scripts/update-factory.sh` has started the server),
  playbooks/README.md (same install step), docs/todo.md (playbooks are linked, not
  copied).

## Capabilities

### New Capabilities

### Modified Capabilities
- `agent-runs`: "Playbook resolution" accepts `<set>/<name>`, resolves it into the set
  folder, follows symlinked directories, and states the new name rule in the
  invalid-name message.
- `server-runtime`: "Serve command" creates the factory home when it starts, never the
  playbooks directory.

## Impact

- `factory-core`: `PlaybookName` validation; `FilePlaybookRepository` (test-support
  `write` creates the set folder); `PLAYBOOKS_HINT` in the TOML config repository.
- `factory-server`: `server::launch` creates the factory home before binding.
- Messages surfaced unchanged in shape by `factory status` (`playbook`,
  `playbook_problem`), readiness (`missing`), `factory projects` and runs.
- No HTTP, CLI flag, stored-file or desktop change: the board does not show or parse
  playbook names. Agent permissions unchanged.
- Docs: docs/playbooks.md, README.md, playbooks/README.md, docs/todo.md. The four playbooks in
  `playbooks/` and the phase skills are not changed (no skill says a playbook is a
  single file with no companions).
