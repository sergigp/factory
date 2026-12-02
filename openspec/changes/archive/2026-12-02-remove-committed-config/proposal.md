# Proposal

## Why

A repository with a committed `.factory/config.toml` and no project home config can't be fully set up. `init` treats it as already initialised and writes nothing. `projects` only lists home configs. So the project is missing from the listing, can't be named with `--project`, doesn't appear on the board, and the server's scheduler never runs its tasks. The committed override is left over from before state moved to the factory home. Its `repository` key is never checked. The factory is still in alpha, so we remove the override rather than make it work alongside the home config.

## What Changes

- **BREAKING**: the factory no longer reads `.factory/config.toml` from the repository. The only configuration is `<FACTORY_HOME>/<project>/config.toml`. A committed file is left where it is and is no longer read.
- `init` in a repository that has a committed `.factory/config.toml` but no home config now creates the home config (`created: true`, `base_branch: "main"`), as in any other repository. After that the project is listed, can be named with `--project`, appears on the board and is scheduled.
- Settings declared only in a committed file (base branch, playbooks, checks, commands, agent) stop applying. To keep them, the user copies them into the home config.
- README and `docs/implementation-notes.md` stop telling teams to commit `.factory/config.toml`.

## Capabilities

### New Capabilities

### Modified Capabilities
- `project-setup`: "Committed configuration override" is removed. "Initialisation" no longer mentions a configuration being in effect: it checks only the project home's config. "Projects listing" drops the clause about committed configs.

## Impact

- `factory-core`: the TOML config repository (stops reading the repository's file) and the factory paths (`repository_config_file` is removed).
- CLI, HTTP API and stored formats are unchanged. For a repository that has a committed config, `init`'s reply and the config in effect change.
- Docs: `README.md` and `docs/implementation-notes.md`.
- Migration: a project with only a committed config runs `factory init` once and copies over any settings it wants to keep. Home configs and task files are untouched.
