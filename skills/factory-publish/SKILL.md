---
name: factory-publish
description: Publishing phase of a factory task. Pushes the verified branch and opens or updates the pull request with its description, verification report and evidence. Use when a factory task is in `publishing`, or when factory-next sends you here.
argument-hint: "<task-slug>"
---

# Factory: publishing

**Deliverable:** branch pushed; pull request open with title, description,
verification report and evidence. **Gate (checked by the binary):** the task's branch
has an open pull request.

Do not archive the OpenSpec change here. It stays live until the review is approved,
so that building has something to work from if changes are requested. This is the
one step of `/openspec:finish` that publishing leaves out.

You work without a human present.

`factory` commands work from the main checkout and from any of its worktrees.

## Steps

1. `factory status <task> --json`. Stop unless `phase` is `publishing` and
   `needs_human` is null.
2. Work in the `worktree` path from the status.
3. Make sure nothing is uncommitted, then `git push -u origin HEAD`. If the remote
   moved, `git pull --rebase` and push again. Never force-push.
4. Produce the evidence the change's proposal asks for (screenshots, command output,
   diagrams). Command output is run for real, never written from memory.
5. Create the pull request with the `create-pull-request` skill, or update it if
   `pull_request_url` is already set in the status (the task is back after requested
   changes: never open a second one). The description contains:
   - why, from the change's proposal;
   - what changed;
   - the verification report from `<task_dir>/verification.md` (`task_dir` is in the
     status);
   - the evidence;
   - after requested changes, how each requested point was addressed.
6. Report one outcome:
   - Pull request open and complete: `factory report <task> done --advance`.
   - Evidence cannot be produced, or the pull request cannot be opened (no remote, no
     permission): `factory report <task> needs-human --reason "<what failed>"`.

The binary allows one retry after a failed gate, then raises needs human itself.

The task is now in `ready-to-review`. End with the pull request link.
