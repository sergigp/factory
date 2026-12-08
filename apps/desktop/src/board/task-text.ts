import { clock, elapsed, lasted } from "../app/time";
import type {
  AgentSession,
  HistoryEntry,
  Outcome,
  Phase,
  ProjectBoard,
  Question,
  Readiness,
  ReviewWait,
  SchedulerStatus,
  Task,
} from "../api/factory";

/** What a task is waiting for, which decides what the app offers on it. */
export type Need =
  | "start"
  | "questions"
  | "findings"
  | "plan-gap"
  | "blocked"
  | "plan"
  | "agent"
  | "not-ready"
  | "agent-idle"
  | "review"
  | "approve"
  | "merging"
  | "queued"
  | "paused"
  | "limited"
  | "nothing";

export type Tone = "human" | "agent" | "neutral";

/** A task's place in the scheduler's queue: its entry, the place it holds
 * (from 1), how many wait, and until when the usage limit holds them. */
export type QueueEntry = SchedulerStatus["queue"][number] & {
  place: number;
  of: number;
  usage_limit_resets_at: string | undefined;
};

const PHASE_LABELS: Record<Phase, string> = {
  backlog: "Backlog",
  planning: "Planning",
  "ready-to-build": "Ready to build",
  building: "Building",
  verification: "Verification",
  publishing: "Publishing",
  review: "Review",
  revise: "Revise",
  merging: "Merging",
  closed: "Closed",
  cancelled: "Cancelled",
};

const AGENT_WORK: Partial<Record<Phase, string>> = {
  planning: "planning",
  building: "building",
  verification: "verifying",
  publishing: "opening the pull request",
  revise: "revising the pull request",
};

/** Readiness does not decide whether a task waits on the human: a task
 * with no agent waits on them either way (not-ready or agent-idle). */
const READY: Readiness = { ready: true, missing: [] };

const MOVE_TONES: Record<Need, Tone> = {
  start: "human",
  questions: "human",
  findings: "human",
  "plan-gap": "human",
  blocked: "human",
  plan: "human",
  agent: "agent",
  "not-ready": "human",
  "agent-idle": "human",
  review: "neutral",
  approve: "human",
  merging: "neutral",
  queued: "neutral",
  paused: "neutral",
  limited: "neutral",
  nothing: "neutral",
};

/** What a task is called on screen: its title, or its description while it
 * has none, with trailing whitespace, ",", ":" and ";" trimmed. */
export function taskHeading(task: Task): string {
  return (task.title ?? task.description).replace(/[\s,:;]+$/, "");
}

/** "#53 Board redesign": the task's heading after its number; the heading alone while it has none. */
export function numberedHeading(task: Task): string {
  return task.number === undefined ? taskHeading(task) : `#${task.number} ${taskHeading(task)}`;
}

export function phaseLabel(phase: Phase): string {
  return PHASE_LABELS[phase];
}

/** When the task entered `phase`: the `at` of the latest history entry that
 * moved it there (from another phase), or of its `created` entry for the
 * backlog; undefined when the history does not say. */
export function phaseEnteredAt(
  history: readonly HistoryEntry[],
  phase: Phase,
): string | undefined {
  const entered = (entry: HistoryEntry) =>
    entry.to === phase &&
    (entry.from !== entry.to || entry.event === "created");
  return history.findLast(entered)?.at;
}

/** The task's entry in the scheduler's queue, or undefined when it waits in
 * none or the scheduler is not known. */
export function queueEntry(
  status: SchedulerStatus | undefined,
  project: string,
  slug: string,
): QueueEntry | undefined {
  const place =
    status?.queue.findIndex(
      (entry) => entry.project === project && entry.task === slug,
    ) ?? -1;
  const entry = status?.queue[place];
  return status === undefined || entry === undefined
    ? undefined
    : {
        ...entry,
        place: place + 1,
        of: status.queue.length,
        usage_limit_resets_at: status.usage_limit_resets_at,
      };
}

/** The title of a task of the board, or its slug when the board does not know it. */
export function queuedTaskHeading(projects: readonly ProjectBoard[], project: string, slug: string): string {
  const task = projects.find((candidate) => candidate.name === project)?.tasks.find((candidate) => candidate.slug === slug);
  return task === undefined ? slug : taskHeading(task);
}

export function needOf(
  task: Task,
  readiness: Readiness,
  queued?: QueueEntry,
): Need {
  if (task.phase === "closed" || task.phase === "cancelled") {
    return "nothing";
  }
  if (task.blocked !== undefined) {
    return task.open_questions > 0
      ? "questions"
      : task.findings_awaiting_decision > 0
        ? "findings"
        : task.plan_gap
          ? "plan-gap"
          : "blocked";
  }
  if (task.phase === "backlog") {
    return "start";
  }
  if (task.phase === "ready-to-build") {
    return "plan";
  }
  if (task.phase === "review") {
    return task.waiting_for === "approval" ? "approve" : "review";
  }
  if (task.phase === "merging") {
    return "merging";
  }
  if (task.agent_running) {
    return "agent";
  }
  if (!readiness.ready) {
    return "not-ready";
  }
  if (!queued || queued.problem !== undefined) {
    return "agent-idle";
  }
  if (queued.paused) {
    return "paused";
  }
  return queued.usage_limit_resets_at !== undefined ? "limited" : "queued";
}

/** Whether the task belongs in "Waiting on you": something stopped and only
 * a human gets it going again. That includes a task that is an agent's to
 * move while no agent runs, unless it waits in the scheduler's queue
 * (queued or paused): with no `scheduler` known, it counts. The backlog is
 * not there: nothing is stopped. */
export function isWaitingOnYou(
  task: Task,
  scheduler: SchedulerStatus | undefined,
  project: string,
): boolean {
  return needWaitsOnYou(
    needOf(task, READY, queueEntry(scheduler, project, task.slug)),
  );
}

/** Whether a task with this need waits on the human. */
export function needWaitsOnYou(need: Need): boolean {
  return [
    "questions",
    "findings",
    "plan-gap",
    "blocked",
    "plan",
    "approve",
    "not-ready",
    "agent-idle",
  ].includes(need);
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

/** The tone of the side's box: "human" when the move is the human's
 * (start, plan, blocked, questions, findings, not-ready, agent-idle, merge),
 * "agent" for an agent at work, "neutral" otherwise (queued, paused, limited, nothing). */
export function moveTone(need: Need): Tone {
  return MOVE_TONES[need];
}

/** "<slug>", followed by " · branch <branch>" only when the branch is named otherwise. */
export function slugAndBranch(slug: string, branch: string | undefined): string {
  return branch && branch !== slug ? `${slug} · branch ${branch}` : slug;
}

/** The task "Next waiting" opens from `slug`: the next waiting one after it,
 * wrapping to the first; undefined when no other task waits. */
export function nextWaiting(waiting: readonly Task[], slug: string): Task | undefined {
  const position = waiting.findIndex((task) => task.slug === slug);
  return (
    waiting.find((task, index) => task.slug !== slug && index > position) ??
    waiting.find((task) => task.slug !== slug)
  );
}

/** The chosen option's text, the answer as written, or undefined while open. */
export function answerText(question: Question): string | undefined {
  if (question.status === "open" || question.answer === undefined) {
    return undefined;
  }
  return question.options.find((option) => option.key === question.answer)?.text ?? question.answer;
}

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

/** Whether the card shows the skeleton: no title, and title_pending true. */
export function isTitlePending(task: Task): boolean {
  return task.title === undefined && task.title_pending === true;
}

/** Whether any task of the board is in building with an agent running. */
export function anyAgentBuilding(projects: ProjectBoard[]): boolean {
  return projects.some((project) => project.tasks.some((task) => task.phase === "building" && task.agent_running));
}

export function count(amount: number, noun: string): string {
  return `${amount} ${noun}${amount === 1 ? "" : "s"}`;
}

/** A history entry as a sentence. The events are the ones the factory
 * records (`Task` in the core); one this does not know is shown as it is. */
export function historySentence(entry: HistoryEntry): string {
  const note = entry.note ? `: ${entry.note}` : "";
  switch (entry.event) {
    case "created":
      return "Task added to the backlog.";
    case "edited":
      return "You edited the description.";
    case "started":
      return "You started planning.";
    case "approved":
      return `You approved the plan${note}.`;
    case "feedback":
      return `You sent the plan back${note}.`;
    case "answered":
      return `You answered${note}.`;
    case "decided":
      return `You decided${note}.`;
    case "agent started":
      return `An agent started ${phaseLabel(entry.to).toLowerCase()}.`;
    case "agent stalled":
      return `The agent ended with nothing to act on${note}.`;
    case "reported done":
      return `The agent said it is done${note}.`;
    case "reported plan-gap":
      return `The agent found a gap in the plan${note}.`;
    case "needs-human":
      return `Stopped for you${note}.`;
    case "gate failed":
      return `Checks failed${note}.`;
    case "done":
      return `Moved to ${phaseLabel(entry.to)}${note}.`;
    case "plan-gap":
      return `Back to ${phaseLabel(entry.to)} for a gap in the plan${note}.`;
    case "closed":
      return "You closed the task.";
    case "cancelled":
      return "You cancelled the task.";
    case "revise":
      return `Sent to revise${note}.`;
    case "rebased":
      return `The factory rebased the branch${note}.`;
    case "round cap reached":
      return `Too many revise rounds: stopped for you${note}.`;
    case "route auto":
      return `Route: merges alone${note}.`;
    case "route human":
      return `Route: needs a person${note}.`;
    case "ready to merge":
      return `Ready to merge${note}.`;
    case "merge postponed":
      return `Merge put off${note}.`;
    case "merge failed":
      return `The merge failed${note}.`;
    case "merged":
      return `Merged${note}.`;
    case "merged outside":
      return "Merged outside the factory.";
    case "pull request closed":
      return "The pull request was closed.";
    default:
      return commentSentence(entry.event, note) ?? `${entry.event}${note}.`;
  }
}

/** A session as "<Phase> agent: <how it ended>, <duration>, <reported
 * outcome>". One with no end recorded is at work when `running`, and
 * otherwise was cut short, as by a server that stopped. */
export function sessionSentence(
  session: AgentSession,
  running: boolean,
  now: Date,
): string {
  const agent = `${phaseLabel(session.phase)} agent`;
  if (session.ended === undefined && running) {
    return `${agent}: running for ${elapsed(session.at, now)}`;
  }
  const parts = [
    session.ended ?? "no end recorded",
    duration(session.seconds),
    outcomeWords(session.outcome),
  ];
  return `${agent}: ${parts.filter((part) => part !== undefined).join(", ")}`;
}

/** What an agent reported, in words. */
export function outcomeWords(outcome: Outcome | undefined): string {
  switch (outcome) {
    case "done":
      return "reported done";
    case "plan-gap":
      return "reported a gap in the plan";
    case "needs-human":
      return "stopped for you";
    case undefined:
      return "reported nothing";
  }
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

/** "1m 15s", or undefined when not known. */
export function duration(seconds: number | undefined): string | undefined {
  return seconds === undefined
    ? undefined
    : `${Math.floor(seconds / 60)}m ${seconds % 60}s`;
}

/** "Comment <id>: <outcome><note>." for a `comment <id> <outcome>` event; undefined for any other. */
function commentSentence(event: string, note: string): string | undefined {
  const comment = /^comment (\S+) (\S+)$/.exec(event) ?? undefined;
  return comment === undefined ? undefined : `Comment ${comment[1]}: ${comment[2]}${note}.`;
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
