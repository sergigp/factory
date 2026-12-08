import type { PlanSource, Task } from "../api/factory";

/** "Read from <folder>/ on <branch>." or "Read from <folder>/ in the worktree." */
export function planSourceLine(_source: PlanSource): string {
  return "";
}

/** `<repo>/blob/<branch>/<folder>/<path>` from the task's pull request URL; undefined without a PR or a branch. */
export function planFileUrl(_task: Task, _source: PlanSource | undefined, _path: string): string | undefined {
  return undefined;
}
