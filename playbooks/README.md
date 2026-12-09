# Playbooks

How one kind of project does the work of each phase. The factory knows nothing about
OpenSpec, Rust or GitHub; these files do. What a playbook is and the rules it follows
are in [docs/playbooks.md](../docs/playbooks.md).

| Playbook | Phase | Built from |
|---|---|---|
| `openspec-plan` | Planning | The OpenSpec explore, propose and update workflows, as rounds with nobody present: each ends with questions for a human or with the plan. It also states the plan's contract: what the design, the tasks and the proposal must contain. |
| `rust-build` | Building | The OpenSpec apply workflow, with a walking skeleton and one red-green-refactor cycle per test, and the `rust-architect` conventions. |
| `rust-audit` | Verification | The `/rust:audit-change` command. |
| `pr-with-evidence` | Publishing | The `create-pull-request` skill. |

The first three are one set: they share a plan format, an OpenSpec change named after
the task.

They are kept here to be reviewed. To use them, link the whole directory as the
factory's playbooks directory, as you would any other library, once the server has
started (it creates the factory's home, `~/.factory`):

```bash
ln -s "$PWD"/playbooks ~/.factory/playbooks
```

The skills they name (`rust-architect`, `create-pull-request`) need the `Skill` tool,
which is not in the agent's default `allowed_tools`: in a run with nobody present they
are refused, and the playbook's fallback applies, unless the project allows the tool.

and declare them in the project's config (`factory init` shows where it is), with
the checks this set needs. The factory knows no plan format, so "the plan validates"
and "every task is ticked" are commands the project declares; without them those
gates check nothing.

```toml
[planning]
playbook = "openspec-plan"
plan = "openspec/changes/{task}"

[planning.checks]
"plan validates" = "openspec validate {task} --type change --no-interactive"
"design has the contract" = "grep -q '^## Review' openspec/changes/{task}/design.md && grep -q '^## Test Plan' openspec/changes/{task}/design.md"

[building]
playbook = "rust-build"

[building.checks]
"all tasks ticked" = "test -f openspec/changes/{task}/tasks.md && ! grep -Eq '^[[:space:]]*[-*] \\[ \\]' openspec/changes/{task}/tasks.md"
"format" = "cargo fmt --check"

[verification]
playbook = "rust-audit"
checks = { "format" = "cargo fmt --check" }

[publishing]
playbook = "pr-with-evidence"
checks = { "ci green" = "gh pr checks {task}" }

[commands]
build = "cargo build"
test = "cargo test"
lint = "cargo clippy --all-targets -- -D warnings"
```

`{task}` stands for the task's slug, which also names its branch and its OpenSpec
change. The `[commands]` are added to the gates of building and verification.

- **`plan`** says where a task's plan goes, relative to its worktree. The factory
  never reads the plan; it only shows the path in `factory status`, so a driver or a
  board can open it without knowing the planning tool.
- **"design has the contract"** is what makes a plan without a test plan fail at the
  plan's gate, before anyone approves or builds it, instead of in verification.
- **"format"** is there because CI usually checks formatting and the lint command
  does not. It is declared for building and for verification, since both commit
  code. Make the gate run whatever your CI runs.
- **"design has the contract"** cannot know whether a change adds types, so it does
  not require `## Types & Signatures`: a design that needs it and lacks it is still
  caught in verification, as a plan gap.

The plan's contract (what `design.md`, `tasks.md` and the proposal must contain) is
in the `openspec-plan` playbook, so a project's `openspec/config.yaml` does not need
to repeat it. Keep there only what is specific to the project: its scripts, its
storage, the manual checks it needs.

`factory status <task> --full` then shows the playbook of the task's phase, or why the phase
has none it can use.
