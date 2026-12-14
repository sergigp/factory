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

/** A piece of a row's sentence: words, or a phase shown as its badge. */
export type ActivityPart = string | { readonly phase: Phase };

export type ActivityWhat =
  | { readonly kind: "text"; readonly parts: readonly ActivityPart[]; readonly tone: ActivityTone }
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

type Said = (parts: ActivityPart[], tone?: ActivityTone) => ActivityWhat;
type HistoryTimelineEntry = Extract<ActivityEntry["entry"], { kind: "history" }>;

export function activityRow(activity: ActivityEntry): ActivityRow {
  const { entry } = activity;
  const base = { at: entry.at, number: activity.number ?? undefined, title: activity.title ?? activity.task };
  const phase = { phase: entry.phase };
  const said = (parts: ActivityPart[], tone: ActivityTone = "plain"): ActivityWhat => ({ kind: "text", parts, tone });
  switch (entry.kind) {
    case "history":
      return { ...base, what: historyWhat(entry, phase, said) };
    case "session":
      return { ...base, what: said(["Agent started ", phase]) };
    case "gate":
      return { ...base, what: entry.passed ? said(["Checks passed on ", phase]) : said(["Checks failed on ", phase], "failure") };
    case "run-failed":
      return { ...base, what: said(["Couldn't run ", phase], "failure") };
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

/** The `before` that reads the page after one whose oldest entry is at `oldestAt`: a millisecond later, so entries sharing its time are read again, not lost. */
export function earlierPageBefore(oldestAt: string): string {
  return new Date(Date.parse(oldestAt) + 1).toISOString();
}

/** What a history entry says in a row, as a short sentence: never its note. */
function historyWhat(entry: HistoryTimelineEntry, phase: ActivityPart, said: Said): ActivityWhat {
  if (entry.from !== entry.to) {
    return { kind: "move", from: entry.from, to: entry.to, note: moveNote(entry), tone: entry.event === "merge failed" ? "failure" : "plain" };
  }
  switch (entry.event) {
    case "needs-human":
      return said(waitingParts(entry, phase), "needs");
    case "reported done":
      return said(["Agent finished ", phase]);
    case "reported plan-gap":
      return said(["Found a gap in the plan"], "needs");
    case "round cap reached":
      return said(["Too many rounds in ", phase], "needs");
    case "gate failed":
      return said(["Checks failed on ", phase], "failure");
    case "agent stalled":
      return said([`${stalledText(entry.details)} on `, phase], "failure");
    case "worktree missing":
      return said(["Worktree missing"], "failure");
    case "answered":
      return said(["You answered"]);
    case "decided":
      return said(["You decided"]);
    case "created":
      return said(["Added to the backlog"]);
    case "edited":
      return said(["You edited the request"]);
    case "route auto":
      return said(["Will merge on its own"]);
    case "route human":
      return said(["Needs a person to merge"]);
    case "rebased":
      return said(["Branch rebased"]);
    case "pull request closed":
      return said(["Pull request closed"]);
    case "closed":
      return said(["Closed"]);
    case "cancelled":
      return said(["Cancelled"]);
  }
  const comment = /^comment \S+ (\S+)$/.exec(entry.event) ?? undefined;
  return said([comment === undefined ? capitalised(entry.event) : `Comment ${comment[1]}`]);
}

function capitalised(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

/** How a stalled agent ended. */
function stalledText(details: HistoryDetails | undefined): string {
  const exit = details?.kind === "agent-stalled" ? details.exit : "ended";
  switch (exit) {
    case "failed":
      return "Agent crashed";
    case "killed":
      return "Agent was killed";
    case "timed-out":
      return "Agent timed out";
    case "ended":
      return "Agent gave up";
    default: {
      const unknown: never = exit;
      return unknown;
    }
  }
}

/** What a task stopped for you waits on: from its details, or else from its note. */
function waitingParts({ details, note }: HistoryTimelineEntry, phase: ActivityPart): ActivityPart[] {
  const on = details?.kind === "waiting" ? details.on : /^\d+ question\(s\)/.test(note ?? "") ? "questions" : /^\d+ finding\(s\) need a decision/.test(note ?? "") ? "findings" : "other";
  switch (on) {
    case "questions":
      return ["Questions for you in ", phase];
    case "findings":
      return ["Findings to decide in ", phase];
    case "other":
      return ["Stopped in ", phase, ", needs you"];
  }
}

/** The short word after a move, when its event says one. */
function moveNote({ event, to }: HistoryTimelineEntry): string | undefined {
  switch (event) {
    case "merged":
    case "merged outside":
      return "merged";
    case "merge failed":
      return "merge failed";
    case "auto build":
      return "auto build";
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
