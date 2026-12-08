import type { ProjectBoard, SchedulerStatus, Task } from "../api/factory";
import { boardStart } from "../shared/board-days";

export type SectionName = "needs-you" | "running" | "pull-requests" | "queue" | "not-started" | "other" | "done-recently";

/** A queued task of the project, with its entry and its 0-based place in the whole queue. */
export interface QueueRow {
  readonly task: Task;
  readonly entry: SchedulerStatus["queue"][number];
  readonly position: number;
}

export interface BoardSections {
  /** The factory's order. */
  readonly needsYou: readonly Task[];
  /** Oldest agent start first. */
  readonly running: readonly Task[];
  /** Latest update first. */
  readonly pullRequests: readonly Task[];
  /** The scheduler's order. */
  readonly queue: readonly QueueRow[];
  /** Latest update first. */
  readonly notStarted: readonly Task[];
  /** In a phase, or waiting on someone, the app does not know; latest update first. */
  readonly other: readonly Task[];
  /** Latest update first. */
  readonly doneRecently: readonly Task[];
}

/** The section that takes the task, or undefined when none does (closed before the board's days, or nobody's move).
 * A task in a phase the app does not know goes to "other", whatever else it says: each other section offers
 * moves by phase. `queued` is whether the scheduler's queue holds it. */
export function sectionOf(task: Task, queued: boolean, now: Date): SectionName | undefined {
  if (task.phase === "unknown") {
    return "other";
  }
  if (task.phase === "closed" || task.phase === "cancelled") {
    return Date.parse(task.updated_at) >= boardStart(now).getTime() ? "done-recently" : undefined;
  }
  if (task.phase === "backlog") {
    return "not-started";
  }
  if (task.agent_running) {
    return "running";
  }
  if (task.waits_on === "human") {
    return "needs-you";
  }
  if (task.phase === "review" || task.phase === "merging") {
    return "pull-requests";
  }
  if (task.waits_on === "agent") {
    return queued ? "queue" : "needs-you";
  }
  if (task.waits_on === "unknown") {
    return "other";
  }
  return undefined;
}

export function boardSections(tasks: readonly Task[], project: string, scheduler: SchedulerStatus | undefined, now: Date): BoardSections {
  const queue = scheduler?.queue ?? [];
  const placeOf = (task: Task) => queue.findIndex((entry) => entry.project === project && entry.task === task.slug);
  const sectioned = tasks.map((task) => ({ task, section: sectionOf(task, placeOf(task) >= 0, now) }));
  const inSection = (name: SectionName) => sectioned.filter(({ section }) => section === name).map(({ task }) => task);
  const latestFirst = (list: readonly Task[]) => list.toSorted((a, b) => b.updated_at.localeCompare(a.updated_at));

  const queued = new Set(inSection("queue").map((task) => task.slug));
  const rows = queue.flatMap((entry, position): QueueRow[] => {
    const task = tasks.find((candidate) => candidate.slug === entry.task);
    return entry.project === project && task !== undefined && queued.has(task.slug) ? [{ task, entry, position }] : [];
  });

  return {
    needsYou: inSection("needs-you"),
    running: inSection("running").toSorted((a, b) => startedAt(a) - startedAt(b)),
    pullRequests: latestFirst(inSection("pull-requests")),
    queue: rows,
    notStarted: latestFirst(inSection("not-started")),
    other: latestFirst(inSection("other")),
    doneRecently: latestFirst(inSection("done-recently")),
  };
}

/** Each other project with tasks in its Needs you, and how many. */
export function waitingElsewhere(
  projects: readonly ProjectBoard[],
  current: string,
  scheduler: SchedulerStatus | undefined,
  now: Date,
): readonly { name: string; waiting: number }[] {
  return projects
    .filter((project) => project.name !== current)
    .map((project) => ({ name: project.name, waiting: boardSections(project.tasks, project.name, scheduler, now).needsYou.length }))
    .filter((project) => project.waiting > 0);
}

/** When the task's agent started, in milliseconds; one whose start is not known sorts last. */
function startedAt(task: Task): number {
  const time = new Date(task.agent_started_at ?? "").getTime();
  return Number.isNaN(time) ? Number.POSITIVE_INFINITY : time;
}
