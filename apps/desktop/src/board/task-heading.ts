import type { ProjectBoard, Task } from "../api/factory";

/** What a task is called on screen: its title, or its description while it
 * has none, with trailing whitespace, ",", ":" and ";" trimmed. */
export function taskHeading(task: Task): string {
  return (task.title ?? task.description).replace(/[\s,:;]+$/, "");
}

/** "#53 Board redesign": the task's heading after its number; the heading alone while it has none. */
export function numberedHeading(task: Task): string {
  return task.number === undefined ? taskHeading(task) : `#${task.number} ${taskHeading(task)}`;
}

/** The title of a task of the board, or its slug when the board does not know it. */
export function queuedTaskHeading(projects: readonly ProjectBoard[], project: string, slug: string): string {
  const task = projects.find((candidate) => candidate.name === project)?.tasks.find((candidate) => candidate.slug === slug);
  return task === undefined ? slug : taskHeading(task);
}

/** Whether the card shows the skeleton: no title, and title_pending true. */
export function isTitlePending(task: Task): boolean {
  return task.title === undefined && task.title_pending === true;
}

/** "<slug>", followed by " · branch <branch>" only when the branch is named otherwise. */
export function slugAndBranch(slug: string, branch: string | undefined): string {
  return branch && branch !== slug ? `${slug} · branch ${branch}` : slug;
}
