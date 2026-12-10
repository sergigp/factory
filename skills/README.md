# Skills

`factory` is a Claude Code skill for using the CLI on the user's behalf in any
repository: capture tasks, see what is in flight or blocked, read a task's documents,
answer questions and findings, approve or send back a plan, start, cancel or close
tasks. It never does a phase's work: the server's agents do, with the prompts in
[../prompts](../prompts).

Link it at user level, from this checkout, on every machine where Claude Code should
know the CLI:

```bash
ln -sfn "$PWD/skills/factory" ~/.claude/skills/factory
```

A `git pull` here updates it.
