# Factory skills

What an agent follows to do the work of a phase. The rules themselves (legal moves,
gates, round caps) live in the `factory` binary; these skills only say how to do the
work and how to report it.

| Skill | Phase | Runs |
|---|---|---|
| `factory-next` | any | The driver: reads the task's phase and runs the right skill. |
| `factory-plan` | Planning | In the conversation, with the user. |
| `factory-build` | Building | In a fresh subagent. |
| `factory-verify` | Verification | In a fresh subagent, never the one that built. |
| `factory-publish` | Publishing | In a fresh subagent. |
| `factory-review` | Ready to review | In the conversation: merging needs the user. |

Each skill is named after its phase, like the binary's `factory plan`.

They are kept here to be reviewed. To use them, link them into `~/.claude/skills/`:

```bash
ln -s "$PWD"/skills/factory-* ~/.claude/skills/
```
