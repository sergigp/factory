import type { ActivityEntry, HistoryDetails, Phase } from "../api/factory";

export type ActivityFilter = "all" | "needs-you" | "phase-moves" | "failures";

export const ACTIVITY_FILTERS: readonly { filter: ActivityFilter; label: string }[] = [
  { filter: "all", label: "All" },
  { filter: "needs-you", label: "Needs you" },
  { filter: "phase-moves", label: "Phase moves" },
  { filter: "failures", label: "Failures" },
];

/** The colour of a text row: amber for what waits on the human, red for failures. */
export type ActivityTone = "needs" | "failure" | "plain";

export type ActivityWhat =
  | { readonly kind: "text"; readonly phase: Phase; readonly text: string; readonly tone: ActivityTone }
  | { readonly kind: "move"; readonly from: Phase; readonly to: Phase; readonly note: string | undefined; readonly tone: ActivityTone };

export interface ActivityRow {
  readonly at: string;
  /** The task's number; undefined while it has none. */
  readonly number: number | undefined;
  /** The task's title, or its slug: the row's tooltip, never shown in the row. */
  readonly title: string;
  /** What happened, short: the full notes live on the task screen. */
  readonly what: ActivityWhat;
}

/** The history events that leave a task waiting on the human. */
const LEFT_WAITING_ON_YOU = ["needs-human", "round cap reached", "reported plan-gap"];

export function activityRow(activity: ActivityEntry): ActivityRow {
  const { entry } = activity;
  const base = { at: entry.at, number: activity.number ?? undefined, title: activity.title ?? activity.task };
  const said = (text: string, tone: ActivityTone = "plain"): ActivityWhat => ({ kind: "text", phase: entry.phase, text, tone });
  switch (entry.kind) {
    case "history":
      return { ...base, what: historyWhat(entry, said) };
    case "session":
      return { ...base, what: said("agent started") };
    case "gate":
      return { ...base, what: entry.passed ? said("checks passed") : said("checks failed", "failure") };
    case "run-failed":
      return { ...base, what: said("run failed", "failure") };
  }
}

type Said = (text: string, tone?: ActivityTone) => ActivityWhat;
type HistoryTimelineEntry = Extract<ActivityEntry["entry"], { kind: "history" }>;

/** What a history entry says in a row, in a few words: never its note. */
function historyWhat(entry: HistoryTimelineEntry, said: Said): ActivityWhat {
  if (entry.from !== entry.to) {
    return { kind: "move", from: entry.from, to: entry.to, note: moveNote(entry), tone: entry.event === "merge failed" ? "failure" : "plain" };
  }
  switch (entry.event) {
    case "needs-human":
      return said(waitingText(entry), "needs");
    case "reported done":
      return said("agent done");
    case "reported plan-gap":
      return said("plan gap", "needs");
    case "round cap reached":
      return said("too many rounds", "needs");
    case "gate failed":
      return said("checks failed", "failure");
    case "agent stalled":
      return said(stalledText(entry.details), "failure");
    case "worktree missing":
      return said("worktree missing", "failure");
    case "answered":
      return said("you answered");
    case "decided":
      return said("you decided");
    case "route auto":
      return said("auto-merge");
    case "route human":
      return said("needs a person");
    case "pull request closed":
      return said("PR closed");
  }
  const comment = /^comment \S+ (\S+)$/.exec(entry.event);
  return said(comment === null ? entry.event : `comment ${comment[1]}`);
}

/** How a stalled agent ended. */
function stalledText(details: HistoryDetails | null | undefined): string {
  if (details?.kind !== "agent-stalled") {
    return "agent stalled";
  }
  switch (details.exit) {
    case "failed":
      return "agent crashed";
    case "killed":
      return "agent killed";
    case "timed-out":
      return "agent timed out";
    case "ended":
      return "agent stalled";
  }
}

/** What a task stopped for you waits on: from its details, or else from its note. */
function waitingText({ details, note }: HistoryTimelineEntry): string {
  const on = details?.kind === "waiting" ? details.on : /^\d+ question\(s\)/.test(note ?? "") ? "questions" : /^\d+ finding\(s\) need a decision/.test(note ?? "") ? "findings" : "other";
  return on === "other" ? "stopped for you" : `${on} for you`;
}

/** The short word after a move, when its event says one. */
function moveNote({ event, to }: HistoryTimelineEntry): string | undefined {
  switch (event) {
    case "merged":
    case "merged outside":
      return "merged";
    case "merge failed":
      return "merge failed";
    case "approved":
    case "started":
    case "feedback":
    case "closed":
    case "cancelled":
      return "by you";
    case "done":
      if (to === "ready-to-build") {
        return "waits for you";
      }
      return to === "building" || to === "verification" || to === "publishing" ? "queued" : undefined;
    default:
      return undefined;
  }
}

export function matchesFilter(activity: ActivityEntry, filter: ActivityFilter): boolean {
  const { entry } = activity;
  switch (filter) {
    case "all":
      return true;
    case "phase-moves":
      return entry.kind === "history";
    case "failures":
      return entry.kind === "run-failed" || (entry.kind === "gate" && !entry.passed);
    case "needs-you":
      return entry.kind === "history" && (LEFT_WAITING_ON_YOU.includes(entry.event) || (entry.event === "done" && entry.to === "ready-to-build"));
  }
}

/** The `before` that reads the page after the oldest entry shown: a millisecond later, so entries sharing its time are read again, not lost. */
export function earlierPageBefore(oldest: ActivityEntry): string {
  return new Date(Date.parse(oldest.entry.at) + 1).toISOString();
}
