# Playbooks

How one kind of project does the work of each phase. The factory knows nothing about
OpenSpec, Rust or GitHub; these files do. What a playbook is and the rules it follows
are in [docs/playbooks.md](../docs/playbooks.md).

| Playbook | Phase | Built from |
|---|---|---|
| `openspec-plan` | Planning | The OpenSpec explore, propose and update workflows, as rounds with nobody present: each ends with questions for a human or with the plan. |
| `rust-build` | Building | The OpenSpec apply workflow, with the `rust-architect` conventions. |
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
checks = { "plan validates" = "openspec validate {task} --type change --no-interactive" }

[building]
playbook = "rust-build"
checks = { "all tasks ticked" = "test -f openspec/changes/{task}/tasks.md && ! grep -Eq '^[[:space:]]*[-*] \\[ \\]' openspec/changes/{task}/tasks.md" }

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

`factory status <task>` then shows the playbook of the task's phase, or why the phase
has none it can use.
