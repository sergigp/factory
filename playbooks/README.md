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

They are kept here to be reviewed. To use them, link them into the factory's
playbooks directory:

```bash
mkdir -p ~/.factory/playbooks
ln -s "$PWD"/playbooks/{openspec-plan,rust-build,rust-audit,pr-with-evidence}.md ~/.factory/playbooks/
```

and declare them in the project's config (`factory init` shows where it is), with
the checks this set needs. The factory knows no plan format, so "the plan validates"
and "every task is ticked" are commands the project declares; without them those
gates check nothing.

```toml
[planning]
playbook = "openspec-plan"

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

- **"design has the contract"** is what makes a plan without a test plan fail at the
  plan's gate, before anyone approves or builds it, instead of in verification.
- **"format"** is there because CI usually checks formatting and the lint command
  does not. Make the gate run whatever your CI runs.

The plan's contract (what `design.md`, `tasks.md` and the proposal must contain) is
in the `openspec-plan` playbook, so a project's `openspec/config.yaml` does not need
to repeat it. Keep there only what is specific to the project: its scripts, its
storage, the manual checks it needs.

`factory status <task>` then shows the playbook of the task's phase, or why the phase
has none it can use.
