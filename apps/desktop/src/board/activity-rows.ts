import type { ActivityEntry, Phase } from "../api/factory";
import { historySentence } from "./task-text";

export type ActivityFilter = "all" | "needs-you" | "phase-moves" | "failures";

export const ACTIVITY_FILTERS: readonly { filter: ActivityFilter; label: string }[] = [
  { filter: "all", label: "All" },
  { filter: "needs-you", label: "Needs you" },
  { filter: "phase-moves", label: "Phase moves" },
  { filter: "failures", label: "Failures" },
];

export type ActivityWhat =
  | { readonly kind: "text"; readonly text: string }
  | { readonly kind: "move"; readonly from: Phase; readonly to: Phase };

export interface ActivityRow {
  readonly at: string;
  /** The task's number; undefined while it has none. */
  readonly number: number | undefined;
  /** The task's title, or its slug. */
  readonly title: string;
  /** A short text: the full notes live on the task screen. */
  readonly text: string;
  readonly what?: ActivityWhat;
  /** The phase the entry is about, shown as a badge. */
  readonly phase: Phase;
}

/** The history events that leave a task waiting on the human. */
const LEFT_WAITING_ON_YOU = ["needs-human", "round cap reached", "reported plan-gap"];

export function activityRow(activity: ActivityEntry): ActivityRow {
  const { entry } = activity;
  const base = { at: entry.at, number: activity.number ?? undefined, title: activity.title ?? activity.task };
  switch (entry.kind) {
    case "history":
      return { ...base, text: historyText(entry), phase: entry.to };
    case "session":
      return { ...base, text: "Agent started", phase: entry.phase };
    case "gate":
      return { ...base, text: entry.passed ? "Checks passed" : "Checks failed", phase: entry.phase };
    case "run-failed":
      return { ...base, text: `Run failed: ${entry.message}`, phase: entry.phase };
  }
}

/** What a history entry says in a row: never its note, but how many questions or findings wait. */
function historyText(entry: Extract<ActivityEntry["entry"], { kind: "history" }>): string {
  if (entry.to === "closed") {
    return "Closed";
  }
  if (entry.to === "cancelled") {
    return "Cancelled";
  }
  switch (entry.event) {
    case "needs-human":
      return stoppedText(entry.note);
    case "reported plan-gap":
      return "Found a gap in the plan";
    case "plan-gap":
      return "Back for a gap in the plan";
    case "round cap reached":
      return "Too many rounds: stopped for you";
    case "gate failed":
      return "Checks failed";
  }
  return entry.from !== entry.to ? "Moved here" : historySentence({ ...entry, note: null }).replace(/\.$/, "");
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
