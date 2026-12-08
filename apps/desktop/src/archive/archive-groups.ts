import type { ArchivedTask } from "../api/factory";
import { count } from "../board/count";
import { wholeDollars } from "./archive-text";

export interface ArchiveGroup {
  readonly heading: string;
  readonly tasks: readonly ArchivedTask[];
  /** The summed cost of the tasks listed. */
  readonly costUsd: number;
}

/** The local day is a calendar one: a week is not always 7 × 24 hours long, so days are counted on dates. */
const DAY_MS = 24 * 60 * 60 * 1000;
const WEEK_MS = 7 * DAY_MS;

/** "Yesterday", "This week" (since Monday), "Last week", then "<Month>" this year and "<Month> <year>" before, by local `closed_at`, newest first, empty ones left out. */
export function archiveGroups(tasks: readonly ArchivedTask[], now: Date): readonly ArchiveGroup[] {
  const yesterday = localDay(now) - DAY_MS;
  const thisWeek = mondayOf(now);
  const lastWeek = thisWeek - WEEK_MS;
  const groups = [...tasks]
    .sort((a, b) => Date.parse(b.closed_at) - Date.parse(a.closed_at))
    .reduce((byHeading, task) => {
      const heading = headingOf(new Date(task.closed_at), now, yesterday, thisWeek, lastWeek);
      return byHeading.set(heading, [...(byHeading.get(heading) ?? []), task]);
    }, new Map<string, ArchivedTask[]>());
  return [...groups].map(([heading, grouped]) => ({ heading, tasks: grouped, costUsd: summedCost(grouped) }));
}

/** "This week · 6 tasks · $164". */
export function groupHeading(group: ArchiveGroup): string {
  return `${group.heading} · ${count(group.tasks.length, "task")} · ${wholeDollars(group.costUsd)}`;
}

/** "✓ Merged" | "✕ Cancelled" | "✕ PR closed" | "Unknown". */
export function outcomeText(outcome: ArchivedTask["outcome"]): string {
  switch (outcome) {
    case "merged":
      return "✓ Merged";
    case "cancelled":
      return "✕ Cancelled";
    case "closed":
      return "✕ PR closed";
    case "unknown":
      return "Unknown";
  }
}

/** "#12 Pin todos": the number, then the title, or the request while there is no title. */
export function archivedHeading(task: ArchivedTask): string {
  const heading = (task.title ?? task.description).replace(/[\s,:;]+$/, "");
  return task.number === undefined ? heading : `#${task.number} ${heading}`;
}

/** The local day a task was closed: "Thu 4 Dec" this week and last (yesterday is in one of them), "18 Nov" before, "4 Nov 2025" another year. */
export function closedDate(closedAt: string, now: Date): string {
  const closed = new Date(closedAt);
  const day = closed.toLocaleDateString("en-GB", { day: "numeric", month: "short" });
  if (localDay(closed) >= mondayOf(now) - WEEK_MS) {
    return `${closed.toLocaleDateString("en-GB", { weekday: "short" })} ${day}`;
  }
  return closed.getFullYear() === now.getFullYear() ? day : `${day} ${closed.getFullYear()}`;
}

/** The local midnight starting the Monday of the week `day` is in, as a UTC-day number scaled to milliseconds. */
function mondayOf(day: Date): number {
  const sinceMonday = (day.getDay() + 6) % 7;
  return Date.UTC(day.getFullYear(), day.getMonth(), day.getDate() - sinceMonday);
}

/** The local calendar day of `date`, as a UTC-day number scaled to milliseconds. */
function localDay(date: Date): number {
  return Date.UTC(date.getFullYear(), date.getMonth(), date.getDate());
}

/** Summed in cents, so that the total does not drift. */
function summedCost(tasks: readonly ArchivedTask[]): number {
  return tasks.reduce((cents, task) => cents + Math.round(task.cost_usd * 100), 0) / 100;
}

function headingOf(closed: Date, now: Date, yesterday: number, thisWeek: number, lastWeek: number): string {
  const day = localDay(closed);
  if (day === yesterday) {
    return "Yesterday";
  }
  if (day >= thisWeek) {
    return "This week";
  }
  if (day >= lastWeek) {
    return "Last week";
  }
  return closed.toLocaleDateString("en-GB", { month: "long", year: closed.getFullYear() === now.getFullYear() ? undefined : "numeric" });
}
