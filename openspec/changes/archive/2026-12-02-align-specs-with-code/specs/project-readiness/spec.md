## MODIFIED Requirements

### Requirement: What readiness checks
Readiness SHALL list what is missing in this order:
1. `git` is not on the `PATH`;
2. the agent's command cannot be run;
3. `gh` cannot be run, is not logged in, or its login cannot be checked (`gh auth status` fails for another reason or does not answer in time; see `worktrees-and-pull-requests`);
4. a config value that would break a run (`[agent] timeout_minutes` under 1);
5. each program of a declared check or command that cannot be found, in the order they are written;
6. the playbook of each agent phase that does not resolve, in phase order.

A run-time item SHALL use the same sentence the run preflight used before.

#### Scenario: Fresh init
- **WHEN** a project's config was just written by `init` and `git`, `gh` (logged in) and `claude` are installed
- **THEN** `missing` is exactly "no playbook declared for planning; set `playbook` under [planning] in the config", then the same for building, verification and publishing

#### Scenario: Everything missing
- **WHEN** `claude` is not installed, `gh` is not logged in, `[commands] test = "cargo test"` and `cargo` is not on the `PATH`, and verification's playbook `rust-audit` does not exist
- **THEN** `missing` lists, in this order: "the agent's command `claude` was not found; install it, or set `command` under [agent] in the config", "`gh` is not logged in to GitHub; run `gh auth login`", the `cargo` item, then "playbook 'rust-audit' not found; create rust-audit.md in the playbooks directory (~/.factory/playbooks, or $FACTORY_HOME/playbooks)"

#### Scenario: Missing git
- **WHEN** `git` is not on the server's `PATH`
- **THEN** `missing` starts with "`git` was not found in the factory server's PATH; install it"

