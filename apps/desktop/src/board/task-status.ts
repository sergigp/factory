import { clock, elapsed, lasted } from "../app/time";
import type { Phase, Readiness, ReviewWait, SchedulerStatus, Task } from "../api/factory";
import { count } from "./count";
import { needOf, type Tone } from "./need";
import { phaseLabel } from "./phase-label";
import type { QueueEntry } from "./queue-entry";

const AGENT_WORK: Partial<Record<Phase, string>> = {
  planning: "planning",
  building: "building",
  verification: "verifying",
  publishing: "opening the pull request",
  revise: "revising the pull request",
};

/** Where the task stands, in one sentence, ending with the task's phase time when it is known. */
export function statusOf(
  task: Task,
  readiness: Readiness,
  now: Date,
  queued?: QueueEntry,
): { text: string; tone: Tone } {
  const status = needStatus(task, readiness, now, queued);
  return { ...status, text: withTime(status.text, phaseTime(task, now)) };
}

/** What a task in review waits for, in words. */
export function reviewStatus(wait: ReviewWait | undefined): string {
  switch (wait) {
    case "checks":
      return "In review: waiting for CI";
    case "mergeability":
      return "In review: waiting for GitHub to check for conflicts";
    case "approval":
      return "Waiting on you: approve the pull request";
    case undefined:
      return "In review: the factory watches the pull request";
  }
}

/** "Agent is planning|building|verifying|opening the pull request", by phase. */
export function agentStatus(task: Task): string {
  return `Agent is ${AGENT_WORK[task.phase]}`;
}

/** Where the task stands with the scheduler, or undefined when it is nowhere
 * in it. A problem is said in danger tone: no agent will start until the
 * task changes or someone asks again. */
export function schedulerLine(
  status: SchedulerStatus,
  project: string,
  slug: string,
  task: Task,
  now: Date,
): { text: string; danger: boolean } | undefined {
  const isTask = (entry: { project: string; task: string }) =>
    entry.project === project && entry.task === slug;
  if (status.running.some(isTask)) {
    const time = agentElapsed(task, now);
    const text =
      time === undefined
        ? "An agent is at work."
        : `An agent has been at work for ${time}.`;
    return { text, danger: false };
  }
  const place = status.queue.findIndex(isTask);
  const queued = status.queue[place];
  if (queued === undefined) {
    return undefined;
  }
  if (queued.problem !== undefined) {
    return { text: `No agent started: ${queued.problem}`, danger: true };
  }
  if (queued.paused) {
    return { text: "Waiting: the scheduler is paused.", danger: false };
  }
  if (status.usage_limit_resets_at !== undefined) {
    return {
      text: `${usageLimitWait(status.usage_limit_resets_at, now)}.`,
      danger: false,
    };
  }
  return {
    text: `Waiting for an agent: ${place + 1} of ${status.queue.length} in the queue.`,
    danger: false,
  };
}

/** Where the task stands according to its need, without its phase time. */
function needStatus(
  task: Task,
  readiness: Readiness,
  now: Date,
  queued?: QueueEntry,
): { text: string; tone: Tone } {
  switch (needOf(task, readiness, queued)) {
    case "questions":
      return {
        text: `Waiting on you: ${count(task.open_questions, "question")}`,
        tone: "human",
      };
    case "findings":
      return {
        text: `Waiting on you: ${count(task.findings_awaiting_decision, "finding")} to decide`,
        tone: "human",
      };
    case "plan-gap":
      return { text: "Waiting on you: decide how the plan changes", tone: "human" };
    case "blocked":
      return { text: `Waiting on you: ${task.blocked}`, tone: "human" };
    case "plan":
      return { text: "Waiting on you: approve the plan", tone: "human" };
    case "agent":
      return { text: agentStatus(task), tone: "agent" };
    case "not-ready":
      return {
        text: "Waiting on you: the project is not ready",
        tone: "human",
      };
    case "agent-idle":
      return {
        text: `Waiting on you: ${task.problem ?? "no agent is running"}`,
        tone: "human",
      };
    case "review":
      return { text: reviewStatus(task.waiting_for), tone: "neutral" };
    case "approve":
      return { text: reviewStatus("approval"), tone: "human" };
    case "merging":
      return { text: "Merging the pull request", tone: "neutral" };
    case "queued":
      return {
        text: `Waiting for an agent: ${queued ? `${queued.place} of ${queued.of} in the queue` : ""}`,
        tone: "neutral",
      };
    case "paused":
      return { text: "Waiting: the scheduler is paused", tone: "neutral" };
    case "limited":
      return { text: usageLimitWait(queued?.usage_limit_resets_at ?? "", now), tone: "neutral" };
    case "start":
      return { text: "Not started", tone: "neutral" };
    case "nothing":
      return { text: phaseLabel(task.phase), tone: "neutral" };
  }
}

/** "Waiting: the Claude usage limit resets at <time>", the time as the app's clock times say it. */
function usageLimitWait(resetsAt: string, now: Date): string {
  return `Waiting: the Claude usage limit resets at ${clock(resetsAt, now)}`;
}

/** The task's phase time, or undefined when not known: phase_clock absent, or since not a valid time. */
function phaseTime(task: Task, now: Date): string | undefined {
  const clock = task.phase_clock;
  if (clock === undefined) {
    return undefined;
  }
  if (clock.since === undefined) {
    return lasted(clock.seconds);
  }
  const since = instant(clock.since);
  return since === undefined
    ? undefined
    : lasted(clock.seconds + (now.getTime() - since) / 1000);
}

/** For how long the agent at work has run, or undefined when its start is absent or not a valid time. */
function agentElapsed(task: Task, now: Date): string | undefined {
  const started = task.agent_started_at;
  return started === undefined || instant(started) === undefined
    ? undefined
    : elapsed(started, now);
}

/** The time `iso` says, in milliseconds, or undefined when it is not a valid time. */
function instant(iso: string): number | undefined {
  const time = new Date(iso).getTime();
  return Number.isNaN(time) ? undefined : time;
}

/** `text`, followed by " · <time>" when the time is known. */
function withTime(text: string, time: string | undefined): string {
  return time === undefined ? text : `${text} · ${time}`;
}
