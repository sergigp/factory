import type { Finding, Phase, Question, Readiness, Task } from "../api/factory";
import { addedAgo, elapsed, shortDate } from "../app/time";
import { count } from "../board/count";
import type { Need } from "../board/need";
import { phaseLabel } from "../board/phase-label";
import type { QueueEntry } from "../board/queue-entry";
import { statusOf } from "../board/task-status";
import { needWaitsOnYou } from "../board/waiting-on-you";
import { runningProgress } from "../board/running-progress";

const ASKED_WHEN: Partial<Record<Phase, string>> = {
  planning: "You'll be asked if the planner has questions, then to approve the plan.",
  building: "You'll be asked only if the build gets stuck.",
  verification: "You'll be asked only if a finding needs your call.",
  publishing: "You'll be asked to approve the pull request if it needs a person.",
  revise: "You'll be asked only if a review comment needs your answer.",
};

/** "Needs you · publishing is paused", "… · the plan waits for your verdict", "… · the pull request waits for your approval". */
export function needsYouHeading(task: Task, need: Need): string {
  const what =
    need === "plan"
      ? "the plan waits for your verdict"
      : need === "approve"
        ? "the pull request waits for your approval"
        : `${phaseLabel(task.phase).toLowerCase()} is paused`;
  return `Needs you · ${what}`;
}

/** "asked 18 m ago · question 7" or "asked 18 m ago · questions 7–9". */
export function askedLine(task: Task, open: readonly Question[], now: Date): string {
  const numbers = open.map((question) => question.id.replace(/^Q/, ""));
  const which = numbers.length === 1 ? `question ${numbers[0]}` : `questions ${numbers[0]}–${numbers[numbers.length - 1]}`;
  return `asked ${elapsed(task.updated_at, now)} ago · ${which}`;
}

/** "Building agent running", then "· <elapsed>" and "· <progress>" when known. */
export function runningLine(task: Task, now: Date): string {
  const started = task.agent_started_at;
  const running = started && !Number.isNaN(Date.parse(started)) ? elapsed(started, now) : undefined;
  return [`${phaseLabel(task.phase)} agent running`, running, runningProgress(task)].filter((part) => part !== undefined).join(" · ");
}

/** The "You'll be asked …" sentence by phase, with " So far: <n> finding(s)." in verification. */
export function askedWhen(task: Task, findings: readonly Finding[]): string {
  const sentence = ASKED_WHEN[task.phase] ?? "";
  return task.phase === "verification" && findings.length > 0 ? `${sentence} So far: ${count(findings.length, "finding")}.` : sentence;
}

/** The side's status under the title, and its tone. */
export function asideStatus(
  task: Task,
  need: Need,
  created: string | undefined,
  now: Date,
  readiness: Readiness = { ready: true, missing: [] },
  queued?: QueueEntry,
  merged = false,
): { text: string; tone: "human" | "running" | "done" | "muted" } {
  if (task.phase === "closed") {
    const day = shortDate(task.updated_at);
    return merged ? { text: `✓ merged ${day}`, tone: "done" } : { text: `closed ${day}`, tone: "muted" };
  }
  if (task.phase === "cancelled") {
    return { text: `✕ cancelled ${shortDate(task.updated_at)}`, tone: "muted" };
  }
  if (needWaitsOnYou(need)) {
    return { text: `● waiting on you · ${elapsed(task.updated_at, now)}`, tone: "human" };
  }
  if (need === "agent") {
    const time = task.agent_started_at ? ` · ${elapsed(task.agent_started_at, now)}` : "";
    return { text: `● agent running${time}`, tone: "running" };
  }
  if (need === "start") {
    return { text: created === undefined ? "not started" : `not started · added ${addedAgo(created, now)}`, tone: "muted" };
  }
  return { text: statusOf(task, readiness, now, queued).text, tone: "muted" };
}
