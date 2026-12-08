import type { PlanSource, Task } from "../api/factory";

/** "Read from <folder>/ on <branch>." or "Read from <folder>/ in the worktree." */
export function planSourceLine({ folder, branch }: PlanSource): string {
  return `Read from ${folder}/ ${branch === undefined ? "in the worktree" : `on ${branch}`}.`;
}

/** `<repo>/blob/<branch>/<folder>/<path>` from the task's pull request URL; undefined without a PR or a branch. */
export function planFileUrl(task: Task, source: PlanSource | undefined, path: string): string | undefined {
  const repository = /^(.*)\/pull\/\d+/.exec(task.pull_request_url ?? "")?.[1];
  return repository === undefined || source?.branch === undefined ? undefined : encodeURI(`${repository}/blob/${source.branch}/${source.folder}/${path}`);
}
