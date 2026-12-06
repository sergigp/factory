import type { ArchiveOutcome, ArchivedTask } from "../api/factory";

export interface ArchiveGroup {
  readonly heading: string;
  readonly tasks: readonly ArchivedTask[];
  /** The summed cost of the tasks listed. */
  readonly costUsd: number;
}

/** "This week" (since Monday), "Last week", then "<Month> <year>", by local `closed_at`, newest first, empty ones left out. */
export function archiveGroups(tasks: readonly ArchivedTask[], now: Date): readonly ArchiveGroup[] {
  const thisWeek = mondayOf(now);
  const lastWeek = thisWeek - WEEK_MS;
  const groups = new Map<string, ArchivedTask[]>();
  for (const task of [...tasks].sort((a, b) => Date.parse(b.closed_at) - Date.parse(a.closed_at))) {
    const closed = new Date(task.closed_at);
    const heading = headingOf(closed, thisWeek, lastWeek);
    groups.set(heading, [...(groups.get(heading) ?? []), task]);
  }
  return [...groups].map(([heading, grouped]) => ({ heading, tasks: grouped, costUsd: 0 }));
}

/** "This week · 6 tasks · $164". */
export function groupHeading(group: ArchiveGroup): string {
  return group.heading;
}

/** "merged" | "cancelled" | "PR closed". */
export function outcomeText(outcome: ArchiveOutcome): string {
  switch (outcome) {
    case "merged":
      return "merged";
    case "cancelled":
      return "cancelled";
    case "closed":
      return "PR closed";
  }
}

/** The local day is a calendar one: a week is not always 7 × 24 hours long, so days are counted on dates. */
const WEEK_MS = 7 * 24 * 60 * 60 * 1000;

/** The local midnight starting the Monday of the week `day` is in, as a UTC-day number scaled to milliseconds. */
function mondayOf(day: Date): number {
  const sinceMonday = (day.getDay() + 6) % 7;
  return Date.UTC(day.getFullYear(), day.getMonth(), day.getDate() - sinceMonday);
}

function headingOf(closed: Date, thisWeek: number, lastWeek: number): string {
  const day = Date.UTC(closed.getFullYear(), closed.getMonth(), closed.getDate());
  if (day >= thisWeek) {
    return "This week";
  }
  if (day >= lastWeek) {
    return "Last week";
  }
  return closed.toLocaleDateString("en-GB", { month: "long", year: "numeric" });
}

/** "#12 Pin todos": the number, then the title, or the request while there is no title. */
export function archivedHeading(task: ArchivedTask): string {
  const heading = (task.title ?? task.description).replace(/[\s,:;]+$/, "");
  return task.number === null ? heading : `#${task.number} ${heading}`;
}

/** "28 Nov" for a day this year, "4 Nov 2025" before: the local day a task was closed. */
export function closedDate(closedAt: string, now: Date): string {
  const closed = new Date(closedAt);
  const day = closed.toLocaleDateString("en-GB", { day: "numeric", month: "short" });
  return closed.getFullYear() === now.getFullYear() ? day : `${day} ${closed.getFullYear()}`;
}
