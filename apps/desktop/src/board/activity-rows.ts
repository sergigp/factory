import type { ActivityEntry, Phase } from "../api/factory";
import { historySentence } from "./task-text";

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
      return { ...base, what: said("Agent started") };
    case "gate":
      return { ...base, what: entry.passed ? said("Checks passed") : said("Checks failed", "failure") };
    case "run-failed":
      return { ...base, what: said(`Run failed: ${entry.message}`, "failure") };
  }
}

type Said = (text: string, tone?: ActivityTone) => ActivityWhat;

/** What a history entry says in a row: never its note, but how many questions or findings wait, or where the task went. */
function historyWhat(entry: Extract<ActivityEntry["entry"], { kind: "history" }>, said: Said): ActivityWhat {
  switch (entry.event) {
    case "needs-human":
      return said(stoppedText(entry.note), "needs");
    case "reported plan-gap":
      return said("Found a gap in the plan", "needs");
    case "plan-gap":
      return said("Back for a gap in the plan");
    case "round cap reached":
      return said("Too many rounds: stopped for you", "needs");
    case "gate failed":
      return said("Checks failed", "failure");
  }
  if (entry.from !== entry.to) {
    return { kind: "move", from: entry.from, to: entry.to, note: moveNote(entry), tone: entry.event === "merge failed" ? "failure" : "plain" };
  }
  if (entry.to === "closed") {
    return said("Closed");
  }
  if (entry.to === "cancelled") {
    return said("Cancelled");
  }
  return said(historySentence({ ...entry, note: null }).replace(/\.$/, ""), entry.event === "merge failed" ? "failure" : "plain");
}

/** The short word after a move, when its event says one. */
function moveNote({ event, to }: Extract<ActivityEntry["entry"], { kind: "history" }>): string | undefined {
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

/** "2 questions for you", "7 findings need your decision", or "Stopped for you". */
function stoppedText(note: string | null): string {
  const questions = /^(\d+) question\(s\)/.exec(note ?? "");
  if (questions) {
    const count = Number(questions[1]);
    return `${count} ${count === 1 ? "question" : "questions"} for you`;
  }
  const findings = /^(\d+) finding\(s\) need a decision/.exec(note ?? "");
  if (findings) {
    const count = Number(findings[1]);
    return count === 1 ? "1 finding needs your decision" : `${count} findings need your decision`;
  }
  return "Stopped for you";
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
