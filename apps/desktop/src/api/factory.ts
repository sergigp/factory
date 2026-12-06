/** What the app asks the factory for. The factory server answers, over
 * HTTP, or a fake in memory. The shapes are the server's JSON. */

export const PHASES = [
  "backlog",
  "planning",
  "ready-to-build",
  "building",
  "verification",
  "publishing",
  "review",
  "revise",
  "merging",
  "closed",
] as const;

export type Phase = (typeof PHASES)[number] | "cancelled";

/** Who makes a task's next move. Decided by the factory. */
export type WaitsOn = "human" | "agent" | "pull-request" | "nobody";

/** The time a task has spent in its phase while not blocked. */
export interface PhaseClock {
  /** Whole seconds counted before `since`. */
  seconds: number;
  /** When the clock last started; null while the task is blocked. */
  since: string | null;
}

/** How many checklist tasks of a building task's plan are done. */
export interface PlanProgress {
  done: number;
  total: number;
}

/** Where a plan gap sent a task back from, and the agent's reason. */
export interface PlanGap {
  from: Phase;
  reason: string | null;
}

/** A task as `factory list` shows it. */
export interface Task {
  slug: string;
  /** A short name made by the factory's title agent; null until made. */
  title: string | null;
  /** Whether the title agent is making the title now; absent from older servers. */
  title_pending?: boolean;
  description: string;
  phase: Phase;
  blocked: string | null;
  failed_gates: number;
  failed_checks: string | null;
  pull_request_url: string | null;
  worktree: string | null;
  branch: string | null;
  /** Where the plan is, inside the worktree. */
  plan: string | null;
  waits_on: WaitsOn;
  agent_running: boolean;
  /** When the agent at work started its session; null while none runs.
   * Absent from a factory server older than the field. */
  agent_started_at?: string | null;
  /** The time in the phase while not blocked. Null where no agent works;
   * absent from a server older than the field. */
  phase_clock?: PhaseClock | null;
  /** The plan gap blocking the task; null otherwise, absent from a server older than the field. */
  plan_gap?: PlanGap | null;
  /** How many gate rounds the phase allows, if it caps them. */
  round_cap: number | null;
  open_questions: number;
  findings_awaiting_decision: number;
  /** Null unless building; absent from a server older than the field. */
  plan_progress?: PlanProgress | null;
  /** Why the task's last run from the queue did not start or failed. */
  problem: string | null;
  updated_at: string;
  /** The images a human attached, in the order attached. Only the task's
   * status carries them. */
  attachments?: Attachment[];
  /** Whether the task's pull request merges alone or needs a person; absent until decided. */
  readonly route?: Route;
  /** How complex the agent declared the work. */
  readonly complexity?: string;
  /** What a task in review waits for. */
  readonly waiting_for?: ReviewWait;
  /** How many review comments wait for an answer. */
  readonly comments_waiting?: number;
  /** The task this one follows up, by slug. */
  readonly follow_up_of?: string;
}

/** Whether a task's pull request merges alone or needs a person, and why. */
export type Route = { readonly kind: "auto" | "human"; readonly reasons: readonly string[]; readonly set_by_person: boolean };

/** What a task in review waits for. */
export type ReviewWait = "checks" | "mergeability" | "approval";

/** What the revise agent did with a review comment. */
export type CommentOutcome = {
  readonly kind: "done" | "question" | "follow-up" | "finding";
  readonly note: string;
  readonly finding?: string;
  readonly question?: string;
  readonly follow_up?: string;
};

/** A review comment on a task's pull request. */
export type Comment = {
  readonly id: string;
  readonly kind: "inline" | "conversation" | "review";
  readonly author: string;
  readonly bot: boolean;
  readonly path?: string;
  readonly line?: number;
  readonly body: string;
  readonly created_at: string;
  readonly outcome?: CommentOutcome;
};

/** An image a human attached to a task. */
export interface Attachment {
  name: string;
  media_type: string;
  bytes: number;
  /** Where it is, on the factory's machine. */
  path: string;
}

/** Whether a project can run tasks, and what it misses, each item a
 * sentence that says how to fix it. */
export interface Readiness {
  ready: boolean;
  missing: string[];
}

export interface ProjectBoard {
  name: string;
  repository: string;
  readiness: Readiness;
  tasks: Task[];
  error: string | null;
}

export interface QuestionOption {
  key: string;
  text: string;
}

export interface Question {
  id: string;
  phase: Phase;
  question: string;
  context: string | null;
  /** Empty for an open-ended question. */
  options: QuestionOption[];
  /** An option's key, or words for an open-ended question. */
  recommendation: string;
  status: "open" | "answered";
  answer: string | null;
}

export type Decision = "fix" | "leave" | "plan";

export type FindingStatus = "fixed" | "needs-decision" | "to-fix" | "plan-gap" | "left";

export interface Finding {
  id: string;
  severity: "critical" | "high" | "medium" | "low";
  category: "plan" | "conventions" | "correctness" | "tests";
  location: string;
  summary: string;
  status: FindingStatus;
  risk: string | null;
  recommendation: Decision | null;
}

export interface HistoryEntry {
  at: string;
  event: string;
  from: Phase;
  to: Phase;
  note: string | null;
}

/** One file of a task's plan, shown as markdown. */
export interface PlanFile {
  path: string;
  markdown: string;
}

/** What an agent reported at the end of its phase. */
export type Outcome = "done" | "plan-gap" | "needs-human";

/** One agent session: what was started for a phase. */
export interface AgentSession {
  at: string;
  phase: Phase;
  /** The name of the session's log, to ask the factory for it. */
  log: string;
  /** How the session ended, or null while none is recorded. */
  ended: string | null;
  /** How long it ran, when its end is recorded. */
  seconds: number | null;
  /** What its agent reported, or null when it reported nothing. */
  outcome: Outcome | null;
  /** What it used, from its log's final result line; null until there is one. */
  usage: SessionUsage | null;
}

/** What one agent session used: its cost in dollars and its tokens. */
export interface SessionUsage {
  cost_usd: number;
  output_tokens: number;
  cache_write_tokens: number;
}

/** One thing that happened to a task, or that the factory did with it. */
export type TimelineEntry =
  | { kind: "history"; at: string; phase: Phase; event: string; from: Phase; to: Phase; note: string | null }
  | { kind: "session"; at: string; phase: Phase; log: string; ended: string | null; seconds: number | null; outcome: Outcome | null; usage: SessionUsage | null }
  | { kind: "gate"; at: string; phase: Phase; passed: boolean; checks: GateCheck[] }
  | { kind: "run-failed"; at: string; phase: Phase; message: string };

/** What the server's scheduler is doing: the tasks at work and the ones
 * that wait for an agent, in the order they will be started. */
export interface SchedulerStatus {
  running: { project: string; task: string }[];
  queue: { project: string; task: string; paused: boolean; problem: string | null }[];
  /** Until when no agent starts: Claude's usage limit was reached. Null when it was not. */
  usage_limit_resets_at: string | null;
  /** Claude's five-hour usage as the agents' logs last said it. Absent from older servers. */
  claude_usage?: ClaudeUsage | null;
}

/** Claude's five-hour usage: how much of it is used, and when it resets. */
export interface ClaudeUsage {
  percent: number;
  resets_at: string;
}

export interface GateCheck {
  name: string;
  passed: boolean;
  detail: string;
}

/** Everything the task screen shows beyond the card. */
export interface TaskDetail {
  task: Task;
  questions: Question[];
  findings: Finding[];
  history: HistoryEntry[];
  plan_files: PlanFile[];
  sessions: AgentSession[];
  /** The images a human attached, in the order attached. */
  attachments: Attachment[];
}

/** What a human sends to a blocked task. A question left out goes with the
 * agent's recommendation. */
export interface Answer {
  questions: Record<string, string>;
  findings: Record<string, Decision>;
  comment: string;
}

/** The refusals the app says in its own words, or reacts to. */
export const REFUSAL_CODES = ["work-would-be-lost", "pull-request-not-merged", "already-exists", "human-route-required"] as const;

export type RefusalCode = (typeof REFUSAL_CODES)[number];

/** The factory refused a move. `message` is the factory's, word for word. */
export class Refusal extends Error {
  /** What kind of refusal. Without one, the app can only show the message. */
  readonly code: RefusalCode | null;

  constructor(message: string, code: RefusalCode | null = null) {
    super(message);
    this.name = "Refusal";
    this.code = code;
  }
}

/** Hears a log as it is followed: each line, then its end, or why it
 * could not be followed further. */
export interface LogListener {
  line(text: string): void;
  end(): void;
  fail(message: string): void;
}

export interface Factory {
  board(): Promise<ProjectBoard[]>;
  task(project: string, slug: string): Promise<TaskDetail>;
  add(project: string, description: string, slug: string | null): Promise<Task>;
  /** Rewrites the description of a backlog task; the factory makes its title again. */
  edit(project: string, slug: string, description: string): Promise<void>;
  plan(project: string, slug: string): Promise<void>;
  build(project: string, slug: string): Promise<void>;
  feedback(project: string, slug: string, text: string): Promise<void>;
  answer(project: string, slug: string, answer: Answer): Promise<void>;
  close(project: string, slug: string): Promise<void>;
  cancel(project: string, slug: string, discardWork: boolean): Promise<void>;
  remove(project: string, slug: string): Promise<void>;
  /** Attaches an image to a task that waits on a human. */
  attach(project: string, slug: string, image: File): Promise<void>;
  /** The bytes of one of the task's images. */
  attachment(project: string, slug: string, name: string): Promise<Blob>;
  /** Starts the agent of a task now, as `factory run <task>` does, without
   * waiting for the factory to start it by itself. Returns at once: the
   * board changes as the agents work. */
  run(project: string, slug: string): Promise<void>;
  /** Runs the checks of the task's phase without moving it. */
  gate(project: string, slug: string): Promise<GateCheck[]>;
  /** What an agent session wrote, by the name of its log. */
  log(project: string, slug: string, name: string): Promise<string>;
  /** Follows an agent session's log by the name of its log: every line
   * written so far, then each new one, until the session ends. Returns how
   * to stop. */
  followLog(project: string, slug: string, name: string, listener: LogListener): () => void;
  /** What happened to a task and what the factory did with it, oldest
   * first. */
  timeline(project: string, slug: string): Promise<TimelineEntry[]>;
  /** What the server's scheduler is doing now. */
  scheduler(): Promise<SchedulerStatus>;
  /** Puts a queued task at `position` (0-based) of the scheduler's whole queue, or last. */
  moveInQueue(project: string, task: string, position: number): Promise<void>;
  /** The review comments of the task's pull request. */
  comments(project: string, slug: string): Promise<readonly Comment[]>;
  /** Sets whether the task's pull request merges alone or needs a person. */
  setRoute(project: string, slug: string, route: Route["kind"]): Promise<Task>;
  /** Approves the task's pull request for merging. */
  approve(project: string, slug: string): Promise<Task>;
  /** Calls `onChange` whenever something changed. Returns how to stop. */
  onChange(onChange: () => void): () => void;
}
