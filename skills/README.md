# Factory skills

The shell around the work of a phase: check the task's status, follow the project's
playbook, report the outcome. The rules themselves (legal moves, gates, round caps)
live in the `factory` binary, and how a project does the work lives in its playbooks
([../playbooks](../playbooks), [../docs/playbooks.md](../docs/playbooks.md)). So these
skills name no tool: no OpenSpec, no language, no pull request skill.

The one exception is `factory-review`, which still archives the OpenSpec change
before merging; that step has no playbook slot yet.

| Skill | Phase | Runs |
|---|---|---|
| `factory-next` | any | The driver: reads the task's phase and runs the right skill. |
| `factory-plan` | Planning | In a fresh subagent, one round at a time: it ends with questions or with the plan. |
| `factory-build` | Building | In a fresh subagent. |
| `factory-verify` | Verification | In a fresh subagent, never the one that built. |
| `factory-publish` | Publishing | In a fresh subagent. |
| `factory-review` | Ready to review | In the conversation: merging needs the user. |

Each skill is named after its phase, like the binary's `factory plan`.

They are kept here to be reviewed. To use them, link them into `~/.claude/skills/`:

```bash
ln -s "$PWD"/skills/factory-* ~/.claude/skills/
```
