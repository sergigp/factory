# Factory skills

The shell around the work of a phase: check the task's status, follow the project's
playbook, report the outcome. The rules themselves (legal moves, gates, round caps)
live in the `factory` binary, and how a project does the work lives in its playbooks
([../playbooks](../playbooks), [../docs/playbooks.md](../docs/playbooks.md)). So these
skills name no tool: no OpenSpec, no language, no pull request skill.

| Skill | Phase | Runs |
|---|---|---|
| `factory-next` | any | The driver: reads the task's phase, runs the right skill, and advances the task once it reported. |
| `factory-plan` | Planning | In a fresh subagent, one round at a time: it ends with questions or with the plan. |
| `factory-build` | Building | In a fresh subagent. |
| `factory-verify` | Verification | In a fresh subagent, never the one that built. |
| `factory-publish` | Publishing | In a fresh subagent. |
| `factory-revise` | Revise | In a fresh subagent, one round at a time: the comments, conflicts or red CI of the task's pull request. |

Each skill is named after its phase, like the binary's `factory plan`. A phase skill
ends by reporting how the phase went and stops; it never moves the task. Whoever
started it checks the gate and moves it: the server's scheduler, or `factory-next`
with `factory advance`.

## Two ways they are used

- **By the server.** The scheduler of `factory serve` starts a fresh `claude -p` for
  each phase of every task whose next move is an agent's, and sends that phase's skill
  as the prompt (`factory run <task>` only asks it to start one now): the five phase
  skills are compiled into the binary, so this needs nothing installed.
  `factory instructions <task>` prints the prompt. `factory-next` is not used here: the
  server is the driver.
- **By hand, in a conversation.** Linked into `~/.claude/skills/`, they let an agent
  session run a phase, with `factory-next` as the driver that picks the phase and starts
  a subagent for it. Pause the scheduler for the project first
  (`factory --project <p> scheduler pause`), or the server starts its own agent for the
  same task.

A change to a phase skill reaches the server's agents when the binary is built again
and the running server reinstalled (`scripts/update-factory.sh`).

To use them in a conversation, link them into `~/.claude/skills/`:

```bash
ln -s "$PWD"/skills/factory-* ~/.claude/skills/
```
