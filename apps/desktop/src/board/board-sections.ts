import type { ProjectBoard, SchedulerStatus, Task } from "../api/factory";

export type SectionName = "needs-you" | "running" | "pull-requests" | "queue" | "not-started" | "done-today";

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
  /** Latest update first. */
  readonly doneToday: readonly Task[];
}

export interface BoardCounts {
  readonly needYou: number;
  readonly agentsRunning: number;
  readonly pullRequestsOpen: number;
  readonly queued: number;
  readonly doneToday: number;
}

/** The section that takes the task, or undefined when none does (closed before today, or nobody's move).
 * `queued` is whether the scheduler's queue holds it. */
export function sectionOf(task: Task, queued: boolean, now: Date): SectionName | undefined {
  if (task.phase === "closed" || task.phase === "cancelled") {
    return sameDay(task.updated_at, now) ? "done-today" : undefined;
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
  return undefined;
}

export function boardSections(tasks: readonly Task[], project: string, scheduler: SchedulerStatus | null, now: Date): BoardSections {
  const queue = scheduler?.queue ?? [];
  const placeOf = (task: Task) => queue.findIndex((entry) => entry.project === project && entry.task === task.slug);
  const sectioned = tasks.map((task) => ({ task, section: sectionOf(task, placeOf(task) >= 0, now) }));
  const inSection = (name: SectionName) => sectioned.filter(({ section }) => section === name).map(({ task }) => task);
  const latestFirst = (list: readonly Task[]) => [...list].sort((a, b) => b.updated_at.localeCompare(a.updated_at));

  const queued = new Set(inSection("queue").map((task) => task.slug));
  const rows = queue.flatMap((entry, position): QueueRow[] => {
    const task = tasks.find((candidate) => candidate.slug === entry.task);
    return entry.project === project && task !== undefined && queued.has(task.slug) ? [{ task, entry, position }] : [];
  });

  return {
    needsYou: inSection("needs-you"),
    running: [...inSection("running")].sort((a, b) => startedAt(a) - startedAt(b)),
    pullRequests: latestFirst(inSection("pull-requests")),
    queue: rows,
    notStarted: latestFirst(inSection("not-started")),
    doneToday: latestFirst(inSection("done-today")),
  };
}

/** pullRequestsOpen counts tasks in review, revise or merging. */
export function boardCounts(sections: BoardSections, tasks: readonly Task[]): BoardCounts {
  return {
    needYou: sections.needsYou.length,
    agentsRunning: sections.running.length,
    pullRequestsOpen: tasks.filter((task) => task.phase === "review" || task.phase === "revise" || task.phase === "merging").length,
    queued: sections.queue.length,
    doneToday: sections.doneToday.length,
  };
}

/** ["3 need you", "2 agents running · 2 pull requests open · 3 queued · 2 done today"]. */
export function countsText(counts: BoardCounts): readonly [lead: string, rest: string] {
  const plural = (amount: number, noun: string) => `${amount} ${noun}${amount === 1 ? "" : "s"}`;
  return [
    `${counts.needYou} need you`,
    [
      `${plural(counts.agentsRunning, "agent")} running`,
      `${plural(counts.pullRequestsOpen, "pull request")} open`,
      `${counts.queued} queued`,
      `${counts.doneToday} done today`,
    ].join(" · "),
  ];
}

/** Each other project with tasks in its Needs you, and how many. */
export function waitingElsewhere(
  projects: readonly ProjectBoard[],
  current: string,
  scheduler: SchedulerStatus | null,
  now: Date,
): readonly { name: string; waiting: number }[] {
  return projects
    .filter((project) => project.name !== current)
    .map((project) => ({ name: project.name, waiting: boardSections(project.tasks, project.name, scheduler, now).needsYou.length }))
    .filter((project) => project.waiting > 0);
}

function sameDay(iso: string, now: Date): boolean {
  return new Date(iso).toDateString() === now.toDateString();
}

/** When the task's agent started, in milliseconds; one whose start is not known sorts last. */
function startedAt(task: Task): number {
  const time = new Date(task.agent_started_at ?? "").getTime();
  return Number.isNaN(time) ? Number.POSITIVE_INFINITY : time;
}
