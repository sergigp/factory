import {
  Refusal,
  type ActivityEntry,
  type AgentSession,
  type Answer,
  type Archive,
  type ArchiveOutcome,
  type ArchiveQuery,
  type ArchiveStats,
  type CostByPhase,
  type ArchivedTask,
  type Attachment,
  type Decision,
  type Finding,
  type HistoryEntry,
  type Outcome,
  type Phase,
  type PhaseClock,
  type PlanFile,
  type PlanGap,
  type Question,
  type Route,
  type Task,
  type TaskDetail,
  type TimelineEntry,
} from "./factory";
import { boardStart } from "../shared/board-days";

/** The status each decision leaves a finding in. */
const DECIDED_STATUS: Record<Decision, Finding["status"]> = { fix: "to-fix", leave: "left", amend: "to-amend", plan: "plan-gap" };

/** A run the factory could not make, as its factory log keeps it. */
export interface RunFailure {
  at: string;
  phase: Phase;
  message: string;
}

/** A task of the fake factory: what the app sees, plus what only the fake
 * knows, to play the part of git, GitHub and the agents. */
export interface FakeTask extends TaskDetail {
  uncommitted_files: number;
  pull_request_merged: boolean;
  /** Whether planning already asked its questions. */
  asked: boolean;
  /** Whether verification already raised its findings. */
  audited: boolean;
  /** The runs the factory could not make, oldest first. */
  run_failures: RunFailure[];
  /** The bytes of the task's images, by attachment name. */
  images: Record<string, Blob>;
}

/** What a failed check prints, in the fake. */
export const LINT_OUTPUT = `error: unused import: \`clap_complete::Shell\`
 --> src/cli/completions.rs:3:5
  |
3 | use clap_complete::Shell;
  |     ^^^^^^^^^^^^^^^^^^^^
  = note: \`-D unused-imports\` implied by \`-D warnings\``;

/** The checks of a gate round, in the fake. */
const GATE_CHECKS = ["build", "test", "lint"];

/** The extension the factory gives an image of each type it takes. */
const IMAGE_EXTENSIONS: Partial<Record<string, string>> = {
  "image/png": "png",
  "image/jpeg": "jpg",
  "image/gif": "gif",
  "image/webp": "webp",
};

/** How long a fake agent's session lasts, as the fake factory times it. */
const AGENT_SECONDS = 6;

const AGENT_PHASES: Phase[] = ["planning", "building", "verification", "publishing"];

/** How long a task's slug may be, as the factory takes it. */
const MAX_SLUG_LENGTH = 50;

/** How many gate rounds each phase allows, as the factory caps them. */
const ROUND_CAPS: Partial<Record<Phase, number>> = { planning: 2, building: 2, verification: 2, revise: 2, publishing: 1 };

/** The phases whose time the factory clocks: those with an agent's playbook. */
const CLOCKED_PHASES: Phase[] = ["planning", "building", "verification", "publishing", "revise"];
const FILLER_WORDS = ["a", "an", "the", "to", "of", "in", "on", "for", "and", "or", "with", "by", "it", "is", "be", "as", "at"];

export function createTask(description: string, slug: string | undefined, taken: string[], now: Date, number?: number, autoBuild = false): FakeTask {
  const text = description.trim();
  if (text === "") {
    throw new Refusal("task description must not be empty");
  }
  const name = slug?.trim() || deriveSlug(text);
  if (!/^[a-z][a-z0-9]*(-[a-z0-9]+)*$/.test(name) || name.length > MAX_SLUG_LENGTH) {
    throw new Refusal(`task slug must be kebab-case, start with a letter and be at most ${MAX_SLUG_LENGTH} characters: '${name}'`);
  }
  if (taken.includes(name)) {
    throw new Refusal(`task '${name}' already exists`, "already-exists");
  }
  const task: Task = {
    slug: name,
    number,
    title: undefined,
    title_pending: false,
    description: text,
    auto_build: autoBuild,
    phase: "backlog",
    blocked: undefined,
    failed_gates: 0,
    failed_checks: undefined,
    problem: undefined,
    pull_request_url: undefined,
    worktree: undefined,
    branch: undefined,
    plan: undefined,
    waits_on: "human",
    agent_running: false,
    agent_started_at: undefined,
    phase_clock: undefined,
    round_cap: undefined,
    open_questions: 0,
    findings_awaiting_decision: 0,
    plan_progress: undefined,
    comments_waiting: 0,
    updated_at: now.toISOString(),
  };
  const fresh: FakeTask = {
    task,
    questions: [],
    findings: [],
    history: [],
    plan_files: [],
    sessions: [],
    attachments: [],
    images: {},
    run_failures: [],
    uncommitted_files: 0,
    pull_request_merged: false,
    asked: false,
    audited: false,
  };
  return record(fresh, "created", "backlog", undefined, now);
}

/** Refuses outside the backlog and a blank description; the same text changes nothing. */
export function edit(fake: FakeTask, description: string, now: Date): FakeTask {
  requirePhase(fake, "edit", ["backlog"]);
  const text = description.trim();
  if (text === "") {
    throw new Refusal("task description must not be empty");
  }
  if (text === fake.task.description) {
    return fake;
  }
  const edited = { ...fake, task: { ...fake.task, description: text, title: undefined } };
  return record(edited, "edited", "backlog", undefined, now);
}

export function plan(fake: FakeTask, project: string, now: Date): FakeTask {
  requirePhase(fake, "plan", ["backlog"]);
  const slug = fake.task.slug;
  const withWorktree = {
    ...fake,
    task: { ...fake.task, worktree: `~/.factory/${project}/worktrees/${slug}`, branch: slug },
  };
  return record(withWorktree, "started", "planning", undefined, now);
}

export function build(fake: FakeTask, now: Date): FakeTask {
  requirePhase(fake, "build", ["ready-to-build"]);
  return record(fake, "approved", "building", undefined, now);
}

export function feedback(fake: FakeTask, text: string, now: Date): FakeTask {
  requirePhase(fake, "send feedback on", ["ready-to-build"]);
  if (text.trim() === "") {
    throw new Refusal("feedback needs some text");
  }
  return record(fake, "feedback", "planning", text.trim(), now);
}

export function answer(fake: FakeTask, given: Answer, now: Date): FakeTask {
  if (fake.task.blocked === undefined) {
    throw new Refusal("task is not blocked");
  }
  const questions = fake.questions.map((question) => answered(question, given));
  const findings = fake.findings.map((finding) => decided(finding, given));
  const undecided = findings.filter((finding) => finding.status === "needs-decision").length;
  const planGaps = findings.filter((finding) => finding.status === "plan-gap" && given.findings[finding.id] === "plan");
  const note = answerNote(fake, given);
  const next = { ...fake, questions, findings };
  if (undecided > 0) {
    return record(next, "decided", fake.task.phase, note, now);
  }
  const unblocked = { ...next, task: { ...next.task, blocked: undefined, failed_gates: 0, failed_checks: undefined } };
  const resumed = record(unblocked, "answered", fake.task.phase, note, now);
  return planGaps.length > 0 ? sentBackForPlanGap(resumed, planGaps, now) : resumed;
}

export function close(fake: FakeTask, now: Date): FakeTask {
  requirePhase(fake, "close", ["review", "merging"]);
  if (!fake.pull_request_merged) {
    const slug = fake.task.slug;
    throw new Refusal(
      `the pull request of '${slug}' is not merged; merge it first, or drop the task with \`factory cancel ${slug}\``,
      "pull-request-not-merged",
    );
  }
  const closed = { ...fake, task: { ...fake.task, worktree: undefined, branch: undefined, blocked: undefined } };
  return record(closed, "closed", "closed", undefined, now);
}

/** A person sets the route; a person's human route says so in its reasons. */
export function setRoute(fake: FakeTask, kind: Route["kind"], now: Date): FakeTask {
  requirePhase(fake, "route", ["review", "revise", "merging"]);
  const reasons = kind === "human" ? [...(fake.task.route?.reasons ?? []), "forced by a person"] : [];
  const routed = { ...fake, task: { ...fake.task, route: { kind, reasons, set_by_person: true } } };
  return record(routed, `route ${kind}`, fake.task.phase, undefined, now);
}

/** Refused unless the task is in review: only its pull request can be approved. */
export function ensureApprovable(fake: FakeTask): void {
  requirePhase(fake, "approve", ["review"]);
}

/** The factory's check of the pull request sees a person's `/approve`: it
 * waits for the factory to merge it. */
export function approve(fake: FakeTask, now: Date): FakeTask {
  requirePhase(fake, "approve", ["review"]);
  const approved = { ...fake, task: { ...fake.task, waits_on: "pull-request" as const, waiting_for: undefined } };
  return record(approved, "approved", "review", "pull request", now);
}

export function cancel(fake: FakeTask, discardWork: boolean, now: Date): FakeTask {
  if (fake.task.phase === "closed" || fake.task.phase === "cancelled") {
    throw new Refusal(`cannot cancel a task in ${fake.task.phase}`);
  }
  if (fake.uncommitted_files > 0 && !discardWork) {
    throw new Refusal(
      `the task's worktree has ${fake.uncommitted_files} uncommitted file(s) that would be lost; commit them or pass --force`,
      "work-would-be-lost",
    );
  }
  const cancelled = {
    ...fake,
    uncommitted_files: 0,
    task: { ...fake.task, worktree: undefined, branch: undefined, kept_branch: fake.task.worktree ? fake.task.slug : undefined, blocked: undefined, agent_running: false },
  };
  return record(cancelled, "cancelled", "cancelled", undefined, now);
}

/** Somebody merged the pull request on GitHub. The task does not change:
 * the factory only finds out when asked to close it. */
export function mergePullRequest(fake: FakeTask): FakeTask {
  return { ...fake, pull_request_merged: true };
}

/** Refused unless the task waits on a human; numbered as the factory does. */
export function attach(fake: FakeTask, project: string, image: File): FakeTask {
  if (fake.task.waits_on !== "human") {
    throw new Refusal(`cannot attach images to a task in ${fake.task.phase}`);
  }
  const extension = IMAGE_EXTENSIONS[image.type];
  if (extension === undefined) {
    throw new Refusal(`an image must be PNG, JPEG, GIF or WebP, not '${image.type}'`);
  }
  const number = Math.max(0, ...fake.attachments.map((attachment) => Number.parseInt(attachment.name, 10))) + 1;
  const name = `${String(number).padStart(2, "0")}-${attachmentStem(image.name)}.${extension}`;
  const attachment: Attachment = {
    name,
    media_type: image.type,
    bytes: image.size,
    path: `~/.factory/${project}/tasks/${fake.task.slug}/attachments/${name}`,
  };
  return { ...fake, attachments: [...fake.attachments, attachment], images: { ...fake.images, [name]: image } };
}

/** Without the image `name`; refuses outside the backlog and for a name the task does not list. */
export function detach(fake: FakeTask, name: string): FakeTask {
  if (fake.task.phase !== "backlog") {
    throw new Refusal(`cannot remove images from a task in ${fake.task.phase}`);
  }
  if (!fake.attachments.some((attachment) => attachment.name === name)) {
    throw new Refusal(`attachment '${name}' not found for task '${fake.task.slug}'`);
  }
  const images = Object.fromEntries(Object.entries(fake.images).filter(([kept]) => kept !== name));
  return { ...fake, attachments: fake.attachments.filter((attachment) => attachment.name !== name), images };
}

export function ensureRemovable(fake: FakeTask): void {
  requirePhase(fake, "remove", ["backlog", "closed", "cancelled"]);
}

export function startAgent(fake: FakeTask, now: Date): FakeTask {
  if (!AGENT_PHASES.includes(fake.task.phase)) {
    throw new Refusal(`no agent works in ${fake.task.phase}: there is nothing to run`);
  }
  if (fake.task.blocked !== undefined) {
    throw new Refusal(`task is blocked: ${fake.task.blocked}`);
  }
  if (fake.task.agent_running) {
    throw new Refusal(`an agent is already running task '${fake.task.slug}'`);
  }
  const phase = fake.task.phase;
  const open: AgentSession = { at: now.toISOString(), phase, log: logName(now, phase), ended: undefined, seconds: undefined, outcome: undefined, usage: undefined };
  const started = record({ ...fake, sessions: [...fake.sessions, open] }, "agent started", phase, undefined, now);
  return settle({ ...started, task: { ...started.task, agent_running: true } });
}

/** What the fake agent of the task's phase leaves behind when it ends. */
export function endAgent(fake: FakeTask, now: Date): FakeTask {
  const stopped = { ...fake, task: { ...fake.task, agent_running: false } };
  switch (fake.task.phase) {
    case "planning":
      return fake.asked ? planReady(stopped, now) : questionsAsked(stopped, now);
    case "building":
      return session(record(stopped, "done", "verification", "checks passed", now), "building", "done", now);
    case "verification":
      return fake.audited ? verified(stopped, now) : findingsRaised(stopped, now);
    case "publishing":
      return published(stopped, now);
    case "backlog":
    case "ready-to-build":
    case "review":
    case "revise":
    case "merging":
    case "closed":
    case "cancelled":
    case "unknown":
      return settle(stopped);
    default: {
      const unknown: never = fake.task.phase;
      return unknown;
    }
  }
}

/** The lines of a session's log, as an agent's stream-json would read. */
export function logOf(fake: FakeTask, name: string): string[] {
  const session = fake.sessions.find((candidate) => candidate.log === name);
  if (!session) {
    throw new Refusal(`log '${name}' not found for task '${fake.task.slug}'`);
  }
  const tasks = `openspec/changes/${fake.task.slug}/tasks.md`;
  const lines: unknown[] = [
    { type: "system", subtype: "init", session_id: "fake" },
    assistantSays({ type: "text", text: `${capitalised(session.phase)}: reading the plan.` }, { type: "tool_use", id: "t1", name: "Read", input: { file_path: tasks } }),
    toolAnswers("t1", "## 1. Tasks"),
    assistantSays({ type: "tool_use", id: "t2", name: "Bash", input: { command: "cargo test" } }),
    session.ended === undefined || session.outcome !== undefined ? toolAnswers("t2", "test result: ok. 12 passed") : toolAnswers("t2", "exit code 101", true),
    assistantSays({ type: "text", text: "The tests pass." }),
  ];
  const ending =
    session.ended === undefined
      ? []
      : [{ type: "result", duration_ms: (session.seconds ?? 0) * 1000, num_turns: 3, total_cost_usd: 0.42, is_error: false }];
  return [...lines, ...ending].map((line) => JSON.stringify(line));
}

/** Whether `name` is the log of the session at work on the task. */
export function atWork(fake: FakeTask, name: string): boolean {
  const newest = fake.sessions[fake.sessions.length - 1];
  return fake.task.agent_running && newest?.log === name && newest.ended === undefined;
}

/** What happened to the task, oldest first, as the factory's timeline
 * says it. */
export function timelineOf(fake: FakeTask): TimelineEntry[] {
  const failures: TimelineEntry[] = fake.run_failures.map((failure) => ({ kind: "run-failed", ...failure }));
  const gates: TimelineEntry[] = fake.history.filter((entry) => entry.event === "gate failed").map(failedGate);
  const sessions: TimelineEntry[] = fake.sessions.map((session) => ({ kind: "session", ...session }));
  // As the factory does, `agent started` is left out: its session says it.
  const history: TimelineEntry[] = fake.history.filter((entry) => entry.event !== "agent started").map((entry) => ({ kind: "history", phase: entry.from, ...entry }));
  return [...sessions, ...failures, ...gates, ...history].sort((a, b) => Date.parse(a.at) - Date.parse(b.at));
}

/** Why the factory starts no agent for the task, if it waits on one: what
 * its last run failed on. */
export function problemOf(fake: FakeTask): string | undefined {
  return fake.run_failures[fake.run_failures.length - 1]?.message;
}

/** The task's activity entries, newest first, as the factory's activity
 * says them. */
export function activityOf(fake: FakeTask): ActivityEntry[] {
  return timelineOf(fake)
    .map((entry) => ({ task: fake.task.slug, number: fake.task.number, title: fake.task.title, entry }))
    .reverse();
}

/** The log of the session at work on the task; undefined when none is. */
export function currentLogOf(fake: FakeTask): string | undefined {
  const newest = fake.sessions[fake.sessions.length - 1];
  return fake.task.agent_running && newest !== undefined && newest.ended === undefined ? newest.log : undefined;
}

/** Fills in what the factory derives from the rest of the task: a closed or cancelled task waits on nobody,
 * a blocked one, the backlog, a plan to approve or a review waiting for approval on the human, a review or
 * merging on its pull request, the agents' phases on an agent. */
export function settle(fake: FakeTask): FakeTask {
  const { phase, blocked, waiting_for } = fake.task;
  const waitsOnHuman = blocked !== undefined || phase === "backlog" || phase === "ready-to-build" || (phase === "review" && waiting_for === "approval");
  const waits_on = waitsOnHuman ? "human" : AGENT_PHASES.includes(phase) ? "agent" : phase === "review" || phase === "merging" ? "pull-request" : "nobody";
  return {
    ...fake,
    task: {
      ...fake.task,
      waits_on,
      open_questions: fake.questions.filter((question) => question.status === "open").length,
      findings_awaiting_decision: fake.findings.filter((finding) => finding.status === "needs-decision").length,
      plan_gap: planGapOf(fake),
      current_log: currentLogOf(fake),
    },
  };
}

/** Closed or cancelled before the board's days began. */
export function isArchived(fake: FakeTask, now: Date): boolean {
  const ended = endedEntry(fake);
  return ended !== undefined && Date.parse(ended.at) < boardStart(now).getTime();
}

/** Cost and agent seconds by bucket, summed from the fake's sessions; revise counts as review. */
export function usageOf(fake: FakeTask): { costUsd: number; agentSeconds: number; byPhase: CostByPhase } {
  return {
    costUsd: dollarSum(fake.sessions.map((session) => session.usage?.cost_usd ?? 0)),
    agentSeconds: fake.sessions.reduce((sum, session) => sum + (session.seconds ?? 0), 0),
    byPhase: byPhase((bucket) => dollarSum(fake.sessions.filter((session) => bucketOf(session.phase) === bucket).map((session) => session.usage?.cost_usd ?? 0))),
  };
}

/** The stats of the tasks ended in the 30 local days up to `now`. */
export function archiveStatsOf(tasks: readonly FakeTask[], now: Date): ArchiveStats {
  const since = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 29).getTime();
  const ended = tasks.filter((fake) => {
    const entry = endedEntry(fake);
    return entry !== undefined && Date.parse(entry.at) >= since;
  });
  const usages = ended.map((fake) => usageOf(fake));
  return {
    tasks_merged: ended.filter((fake) => archived(fake).outcome === "merged").length,
    spent_usd: dollarSum(usages.map((usage) => usage.costUsd)),
    median_agent_seconds: floored(median(usages.map((usage) => usage.agentSeconds))),
    median_cost_usd: median(usages.map((usage) => usage.costUsd)),
    cost_by_phase: byPhase((bucket) => dollarSum(usages.map((usage) => usage.byPhase[bucket]))),
  };
}

/** The archived list of `tasks` as the factory answers it, sorted by `query.sort`. */
export function archiveOf(tasks: readonly FakeTask[], query: ArchiveQuery, now: Date): Archive {
  const search = query.search?.trim().toLowerCase() ?? "";
  const matching = tasks
    .filter((fake) => isArchived(fake, now))
    .filter(({ task }) => search === "" || task.description.toLowerCase().includes(search) || (task.title ?? "").toLowerCase().includes(search))
    .map((fake) => archived(fake))
    .sort((a, b) => rank(b, query.sort) - rank(a, query.sort) || Date.parse(b.closed_at) - Date.parse(a.closed_at) || a.slug.localeCompare(b.slug));
  const counting = (outcome: ArchiveOutcome) => matching.filter((task) => task.outcome === outcome).length;
  const wanted = matching.filter((task) => query.outcome === undefined || task.outcome === query.outcome);
  const offset = query.offset ?? 0;
  const limit = query.limit ?? 50;
  return {
    tasks: wanted.slice(offset, offset + limit),
    counts: { all: matching.length, merged: counting("merged"), closed: counting("closed"), cancelled: counting("cancelled") },
    more: wanted.length > offset + limit,
  };
}

/** The gate round a `gate failed` entry records: the checks its note
 * names failed, the others passed. */
function failedGate(entry: HistoryEntry): TimelineEntry {
  const failed = entry.note?.split(", ") ?? [];
  const checks = GATE_CHECKS.map((name) =>
    failed.includes(name) ? { name, passed: false, detail: LINT_OUTPUT } : { name, passed: true, detail: `cargo ${name}` },
  );
  return { kind: "gate", at: entry.at, phase: entry.from, passed: false, checks };
}

function requirePhase(fake: FakeTask, action: string, phases: Phase[]): void {
  if (!phases.includes(fake.task.phase)) {
    throw new Refusal(`cannot ${action} a task in ${fake.task.phase}`);
  }
}

/** A history entry, and the task in its phase: a new phase has its round
 * cap and its clock starts, as the factory's does. */
function record(fake: FakeTask, event: string, to: Phase, note: string | undefined, now: Date): FakeTask {
  const entry: HistoryEntry = { at: now.toISOString(), event, from: fake.task.phase, to, note };
  const history = [...fake.history, entry];
  const entered = to === fake.task.phase ? {} : { round_cap: ROUND_CAPS[to] };
  const phase_clock = CLOCKED_PHASES.includes(to) ? phaseClockOf(to, history) : undefined;
  return settle({
    ...fake,
    history,
    task: { ...fake.task, ...entered, phase_clock, phase: to, updated_at: now.toISOString() },
  });
}

/** The clock of `phase`, replayed from `history` as the factory does: from the
 * latest move into it (the first entry when there is none), it starts on
 * entering unless the move is a plan gap; it stops on needs-human, worktree
 * missing, and a gate failed or agent stalled past the phase's round cap
 * (counted since the entry or the last answer); it starts again on answered. */
function phaseClockOf(phase: Phase, history: readonly HistoryEntry[]): PhaseClock {
  const found = history.findLastIndex((entry) => entry.to === phase && entry.from !== entry.to);
  const [entered, ...after] = history.slice(Math.max(found, 0));
  const start: PhaseClock = entered !== undefined && entered.event !== "plan-gap" ? { seconds: 0, since: entered.at } : { seconds: 0 };
  const cap = ROUND_CAPS[phase];
  return after.reduce(
    ({ clock, rounds }, entry) => {
      switch (entry.event) {
        case "gate failed":
        case "agent stalled": {
          const failed = rounds + 1;
          return { clock: cap !== undefined && failed > cap ? stoppedAt(clock, entry.at) : clock, rounds: failed };
        }
        case "answered":
          return { clock: clock.since === undefined ? { seconds: clock.seconds, since: entry.at } : clock, rounds: 0 };
        case "worktree missing":
        case "needs-human":
          return { clock: stoppedAt(clock, entry.at), rounds };
        default:
          return { clock, rounds };
      }
    },
    { clock: start, rounds: 0 },
  ).clock;
}

/** The clock stopped at `at`, with the whole seconds it ran counted; a stopped clock stays as it is. */
function stoppedAt(clock: PhaseClock, at: string): PhaseClock {
  return clock.since === undefined ? clock : { seconds: clock.seconds + Math.max(0, Math.trunc((Date.parse(at) - Date.parse(clock.since)) / 1000)) };
}

/** The session of the phase's agent, ended: the one at work if the task
 * has one, or else a new one. */
function session(fake: FakeTask, phase: Phase, outcome: Outcome, now: Date): FakeTask {
  const ending = { ended: "the agent ended", seconds: AGENT_SECONDS, outcome, usage: undefined };
  const open = fake.sessions[fake.sessions.length - 1];
  if (open && open.ended === undefined && open.phase === phase) {
    return { ...fake, sessions: [...fake.sessions.slice(0, -1), { ...open, ...ending }] };
  }
  const entry: AgentSession = { at: now.toISOString(), phase, log: logName(now, phase), ...ending };
  return { ...fake, sessions: [...fake.sessions, entry] };
}

/** The name of the log of a session started at `now`, as the factory names it. */
function logName(now: Date, phase: Phase): string {
  const stamp = now.toISOString().replace(/[-:]/g, "").slice(0, 15);
  return `logs/${stamp}-${phase}.jsonl`;
}

/** What the agent of the phase does with a finding decided as "change the
 * plan": it starts, reports a plan gap, and the factory sends the task back
 * to planning, blocked by it. */
function sentBackForPlanGap(fake: FakeTask, planGaps: Finding[], now: Date): FakeTask {
  const reason = `the plan must answer: ${planGaps.map((finding) => finding.summary).join("; ")}`;
  const started = record(fake, "agent started", fake.task.phase, undefined, now);
  const reported = record(session(started, fake.task.phase, "plan-gap", now), "reported plan-gap", fake.task.phase, reason, now);
  const blocked = { ...reported, task: { ...reported.task, blocked: planGapReason(reason) } };
  return record(blocked, "plan-gap", "planning", reason, now);
}

/** What `blocked` says while a plan gap with this reason blocks a task. */
function planGapReason(reason: string | undefined): string {
  return reason === undefined ? "plan gap" : `plan gap: ${reason}`;
}

/** The plan gap blocking the task, as the factory derives it: the latest
 * phase move is a plan gap, and `blocked` is still what it set. */
function planGapOf(fake: FakeTask): PlanGap | undefined {
  const move = [...fake.history].reverse().find((entry) => entry.from !== entry.to);
  return move?.event === "plan-gap" && fake.task.blocked === planGapReason(move.note) ? { from: move.from, reason: move.note } : undefined;
}

function block(fake: FakeTask, reason: string, now: Date): FakeTask {
  const blocked = { ...fake, task: { ...fake.task, blocked: reason } };
  return record(blocked, "needs-human", fake.task.phase, reason, now);
}

function questionsAsked(fake: FakeTask, now: Date): FakeTask {
  const first = fake.questions.length + 1;
  const questions: Question[] = [
    {
      id: `Q${first}`,
      phase: "planning",
      question: "Should this change the default behaviour, or sit behind a flag?",
      context: "It decides whether existing users notice the change.",
      options: [
        { key: "a", text: "Behind a flag. Nothing changes unless asked." },
        { key: "b", text: "Change the default." },
      ],
      recommendation: "a",
      status: "open",
      answer: undefined,
    },
    {
      id: `Q${first + 1}`,
      phase: "planning",
      question: "What is out of scope for the first version?",
      context: "Open question. It sets the size of the plan.",
      options: [],
      recommendation: "Anything that needs a new dependency.",
      status: "open",
      answer: undefined,
    },
  ];
  const asked = { ...fake, asked: true, questions: [...fake.questions, ...questions] };
  return session(block(asked, "the planner has questions", now), "planning", "needs-human", now);
}

function planReady(fake: FakeTask, now: Date): FakeTask {
  const slug = fake.task.slug;
  const folder = `openspec/changes/${slug}`;
  const plan_files: PlanFile[] = fake.plan_files.length > 0 ? fake.plan_files : samplePlan(fake.task.description, folder);
  const planned = { ...fake, plan_files, task: { ...fake.task, plan: folder } };
  const moved = fake.task.auto_build ? record(planned, "auto build", "building", undefined, now) : record(planned, "done", "ready-to-build", "checks passed", now);
  return session(moved, "planning", "done", now);
}

function findingsRaised(fake: FakeTask, now: Date): FakeTask {
  const findings: Finding[] = [
    {
      id: "F1",
      severity: "medium",
      category: "tests",
      location: "tests/main.rs:8",
      summary: "No test for an empty input",
      status: "fixed",
      risk: undefined,
      recommendation: undefined,
    },
    {
      id: "F2",
      severity: "high",
      category: "correctness",
      location: "src/main.rs:42",
      summary: "The output order changes between runs",
      status: "needs-decision",
      risk: "Left as it is, results look shuffled. Fixing it adds a sort the plan does not mention.",
      recommendation: "fix",
    },
  ];
  const audited = { ...fake, audited: true, findings };
  return session(block(audited, "1 finding needs a decision", now), "verification", "needs-human", now);
}

function verified(fake: FakeTask, now: Date): FakeTask {
  const findings = fake.findings.map((finding) =>
    finding.status === "to-fix" || finding.status === "to-amend" ? { ...finding, status: "fixed" as const } : finding,
  );
  const fixed = { ...fake, findings };
  return session(record(fixed, "done", "publishing", "checks passed", now), "verification", "done", now);
}

function published(fake: FakeTask, now: Date): FakeTask {
  const number = 10 + fake.task.slug.length;
  const url = `https://github.com/sample/repo/pull/${number}`;
  const open = { ...fake, task: { ...fake.task, pull_request_url: url } };
  return session(record(open, "done", "review", "pull request open", now), "publishing", "done", now);
}

function answered(question: Question, given: Answer): Question {
  if (question.status !== "open") {
    return question;
  }
  return { ...question, status: "answered", answer: given.questions[question.id]?.trim() || question.recommendation };
}

function decided(finding: Finding, given: Answer): Finding {
  const decision = given.findings[finding.id];
  if (finding.status !== "needs-decision" || decision === undefined) {
    return finding;
  }
  return { ...finding, status: DECIDED_STATUS[decision] };
}

function answerNote(fake: FakeTask, given: Answer): string | undefined {
  const questions = fake.questions.filter((question) => question.status === "open").map((question) => question.id);
  const findings = Object.entries(given.findings).map(([id, decision]) => `${id}=${decision}`);
  const parts = [
    questions.join(", "),
    findings.join(", "),
    given.comment.trim(),
  ].filter((part) => part !== "");
  return parts.length > 0 ? parts.join("; ") : undefined;
}

/** The name given without folders and extension, as the factory keeps it:
 * lowercased, other than `a-z0-9` as one `-`, at most 40 characters. */
function attachmentStem(given: string): string {
  const file = given.split(/[/\\]/).pop() ?? "";
  const dot = file.lastIndexOf(".");
  const bare = dot > 0 ? file.slice(0, dot) : dot === 0 ? "" : file;
  const stem = bare
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "")
    .slice(0, 40)
    .replace(/-+$/, "");
  return stem || "image";
}

function deriveSlug(description: string): string {
  const words = description
    .toLowerCase()
    .replace(/[^a-z0-9\s-]/g, "")
    .split(/[\s-]+/)
    .filter((word) => word !== "" && !FILLER_WORDS.includes(word));
  return words.slice(0, 6).reduce((slug, word) => (`${slug}-${word}`.length > 50 ? slug : slug ? `${slug}-${word}` : word), "");
}

function samplePlan(description: string, folder: string): PlanFile[] {
  return [
    {
      path: `${folder}/proposal.md`,
      markdown: `## Why\n\n${description}\n\n## What changes\n\n- The smallest change that does it, behind the existing commands.\n- Tests for the new behaviour and for the cases that must not change.\n\n## Out of scope\n\nAnything that needs a new dependency.\n`,
    },
    {
      path: `${folder}/design.md`,
      markdown: "## Approach\n\nExtend the existing entity and its repository; no new module.\n\n## Types & Signatures\n\n```rust\npub fn apply(input: &Input) -> Result<Output, Error>\n```\n\n## Test plan\n\n- The happy path.\n- An empty input.\n- A file written by an older version.\n",
    },
    {
      path: `${folder}/tasks.md`,
      markdown: "## Tasks\n\n- [ ] Add the failing test for the happy path\n- [ ] Implement it\n- [ ] Cover the empty input\n- [ ] Update the help text\n",
    },
  ];
}

function assistantSays(...content: unknown[]) {
  return { type: "assistant", message: { role: "assistant", content } };
}

function toolAnswers(id: string, text: string, failed = false) {
  return { type: "user", message: { role: "user", content: [{ type: "tool_result", tool_use_id: id, content: text, is_error: failed }] } };
}

function capitalised(word: string): string {
  return word.charAt(0).toUpperCase() + word.slice(1);
}

/** When the task was closed or cancelled: its latest move into either; undefined while it is in neither. */
function endedEntry(fake: FakeTask): HistoryEntry | undefined {
  if (fake.task.phase !== "closed" && fake.task.phase !== "cancelled") {
    return undefined;
  }
  return fake.history
    .filter((entry) => entry.to === "closed" || entry.to === "cancelled")
    .sort((a, b) => Date.parse(b.at) - Date.parse(a.at))[0];
}

/** Dollars summed in micro-dollars, as the factory keeps them. */
function dollarSum(amounts: number[]): number {
  return amounts.reduce((sum, usd) => sum + Math.round(usd * 1_000_000), 0) / 1_000_000;
}

function bucketOf(phase: Phase): Phase {
  return phase === "revise" ? "review" : phase;
}

function byPhase(of: (bucket: keyof CostByPhase) => number): CostByPhase {
  return { planning: of("planning"), building: of("building"), verification: of("verification"), publishing: of("publishing"), review: of("review") };
}

/** The middle value, or the mean of the two middle ones; undefined of none. */
function median(values: number[]): number | undefined {
  const sorted = [...values].sort((a, b) => a - b);
  const upper = sorted[Math.floor(sorted.length / 2)];
  const lower = sorted[Math.floor((sorted.length - 1) / 2)];
  return upper === undefined || lower === undefined ? undefined : (lower + upper) / 2;
}

function floored(value: number | undefined): number | undefined {
  return value === undefined ? undefined : Math.floor(value);
}

function archived(fake: FakeTask): ArchivedTask {
  const ended = endedEntry(fake);
  const outcome: ArchiveOutcome = fake.task.phase === "cancelled" ? "cancelled" : ended?.event === "pull request closed" ? "closed" : "merged";
  const { slug, number, title, description, pull_request_url } = fake.task;
  const usage = usageOf(fake);
  return { slug, number, title, description, outcome, pull_request_url, closed_at: ended?.at ?? fake.task.updated_at, cost_usd: usage.costUsd, agent_seconds: usage.agentSeconds };
}

/** What the sort orders by before the day closed: nothing for newest. */
function rank(task: ArchivedTask, sort: ArchiveQuery["sort"]): number {
  return sort === "cost" ? task.cost_usd : sort === "longest" ? task.agent_seconds : 0;
}
