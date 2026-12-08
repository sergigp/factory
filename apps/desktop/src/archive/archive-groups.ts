import type { ArchivedTask } from "../api/factory";
import { weekdayMonthDay } from "../app/time";
import { count } from "../board/count";
import { wholeDollars } from "./archive-text";

export interface ArchiveGroup {
  readonly heading: string;
  readonly tasks: readonly ArchivedTask[];
  /** The summed cost of the tasks listed. */
  readonly costUsd: number;
}

/** The local day is a calendar one: a day is not always 24 hours long, so days are counted on dates. */
const DAY_MS = 24 * 60 * 60 * 1000;
/** Days, today included, whose tasks are grouped by day; older ones are grouped by month. */
const DAILY_DAYS = 14;

/** A group per local day of `closed_at` for the last two weeks ("Fri, Dec 5th"), then "<Month>" this year and
 * "<Month> <year>" before; newest first, empty ones left out. */
export function archiveGroups(tasks: readonly ArchivedTask[], now: Date): readonly ArchiveGroup[] {
  const firstDaily = localDay(now) - (DAILY_DAYS - 1) * DAY_MS;
  const groups = [...tasks]
    .sort((a, b) => Date.parse(b.closed_at) - Date.parse(a.closed_at))
    .reduce((byHeading, task) => {
      const heading = headingOf(new Date(task.closed_at), now, firstDaily);
      return byHeading.set(heading, [...(byHeading.get(heading) ?? []), task]);
    }, new Map<string, ArchivedTask[]>());
  return [...groups].map(([heading, grouped]) => ({ heading, tasks: grouped, costUsd: summedCost(grouped) }));
}

/** "Fri, Dec 5th · 2 tasks · $14". */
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

/** "Pin todos": the title, or the request while there is no title. */
export function archivedHeading(task: ArchivedTask): string {
  return (task.title ?? task.description).replace(/[\s,:;]+$/, "");
}

/** The local calendar day of `date`, as a UTC-day number scaled to milliseconds. */
function localDay(date: Date): number {
  return Date.UTC(date.getFullYear(), date.getMonth(), date.getDate());
}

/** Summed in cents, so that the total does not drift. */
function summedCost(tasks: readonly ArchivedTask[]): number {
  return tasks.reduce((cents, task) => cents + Math.round(task.cost_usd * 100), 0) / 100;
}

function headingOf(closed: Date, now: Date, firstDaily: number): string {
  if (localDay(closed) >= firstDaily) {
    return weekdayMonthDay(closed);
  }
  return closed.toLocaleDateString("en-GB", { month: "long", year: closed.getFullYear() === now.getFullYear() ? undefined : "numeric" });
}
