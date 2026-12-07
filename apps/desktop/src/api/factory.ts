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

/** How an archived task ended: merged, its pull request closed without a merge, or cancelled. */
export type ArchiveOutcome = "merged" | "closed" | "cancelled";

/** How the archived list is ordered: newest closed, most expensive or most agent time first. */
export type ArchiveSort = "newest" | "cost" | "longest";

/** A task closed or cancelled before today, as the Archive lists it. */
export interface ArchivedTask {
  slug: string;
  number: number | null;
  title: string | null;
  description: string;
  outcome: ArchiveOutcome;
  pull_request_url: string | null;
  /** When it was closed or cancelled, as RFC 3339. */
  closed_at: string;
  /** What its agents cost, in dollars. */
  cost_usd: number;
  /** How long its agents ran. */
  agent_seconds: number;
}

/** A page of the archive, in the order asked for. `counts` cover every task matching the search. */
export interface Archive {
  tasks: ArchivedTask[];
  counts: { all: number; merged: number; closed: number; cancelled: number };
  /** Whether older tasks are left after this page. */
  more: boolean;
}

/** What to read of the archive: tasks matching `search`, of one outcome, from `offset`, `limit` at most. */
export interface ArchiveQuery {
  search?: string;
  outcome?: ArchiveOutcome;
  sort?: ArchiveSort;
  offset?: number;
  limit?: number;
}

/** Dollars spent by the phase the agents worked in; revise counts as review. */
export interface CostByPhase {
  planning: number;
  building: number;
  verification: number;
  publishing: number;
  review: number;
}

/** What the tasks closed or cancelled in the last 30 days spent. */
export interface ArchiveStats {
  tasks_merged: number;
  spent_usd: number;
  median_agent_seconds: number | null;
  median_cost_usd: number | null;
  cost_by_phase: CostByPhase;
}

/** A task as `factory list` shows it. */
export interface Task {
  slug: string;
  /** The task's number in its project; null until the server numbers it. */
  number: number | null;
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
  /** The names of the images a human attached, in the order attached. Absent
   * when there are none, and from a server older than the field. */
  attachment_names?: string[];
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
  /** The pull request as the factory last read it. Null until it did; absent from older servers. */
  pull_request_status?: PullRequestStatus | null;
  /** What the branch changes against its base. Only a task's detail has it; null without a worktree. */
  changes?: BranchChanges | null;
  /** The name of the log of the session at work on the task; null when none. */
  current_log?: string | null;
  /** What its agents cost, in dollars; null without recorded usage, absent from older servers. */
  readonly cost_usd?: number | null;
  /** Closed or cancelled before today; absent from older servers. */
  archived?: boolean;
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

/** What a history entry means beyond its event: how a stalled agent ended, or what a task stopped for you waits on. */
export type HistoryDetails =
  | { kind: "agent-stalled"; exit: "ended" | "failed" | "killed" | "timed-out" }
  | { kind: "waiting"; on: "questions" | "findings" | "other" };

/** One thing that happened to a task, or that the factory did with it. */
export type TimelineEntry =
  | { kind: "history"; at: string; phase: Phase; event: string; from: Phase; to: Phase; note: string | null; details?: HistoryDetails | null }
  | { kind: "session"; at: string; phase: Phase; log: string; ended: string | null; seconds: number | null; outcome: Outcome | null; usage: SessionUsage | null }
  | { kind: "gate"; at: string; phase: Phase; passed: boolean; checks: GateCheck[] }
  | { kind: "run-failed"; at: string; phase: Phase; message: string };

/** What a task's pull request checks say: one CI check and its result. */
export type CheckResult = "passed" | "failed" | "pending" | "skipped";

/** A task's pull request as the factory last read it. */
export interface PullRequestStatus {
  state: "open" | "merged" | "closed";
  review: "none" | "approved" | "changes-requested";
  /** The branch has every commit of its base. */
  up_to_date: boolean;
  checks: { name: string; result: CheckResult }[];
}

/** What a task's branch changes against its base. */
export interface BranchChanges {
  files: number;
  insertions: number;
  deletions: number;
}

/** One entry of a project's activity: a timeline entry and its task. */
export interface ActivityEntry {
  task: string;
  number: number | null;
  title: string | null;
  entry: TimelineEntry;
}

/** What the server's scheduler is doing: the tasks at work and the ones
 * that wait for an agent, in the order they will be started. */
export interface SchedulerStatus {
  /** How many agents the scheduler starts at once. */
  max_agents: number;
  /** The tasks at work, each with the name of the log its session writes; null between two sessions. */
  running: { project: string; task: string; log: string | null }[];
  /** `waiting_since` is the last time the task changed, as RFC 3339. */
  queue: { project: string; task: string; waiting_since: string; paused: boolean; problem: string | null }[];
  /** Until when no agent starts: Claude's usage limit was reached. Null when it was not. */
  usage_limit_resets_at: string | null;
  /** Claude's usage windows as the agents' logs last said them. Absent from older servers. */
  claude_usage?: ClaudeUsage | null;
}

export type WindowStatus = "allowed" | "allowed_warning" | "rejected";

/** One of Claude's usage windows: how much of it is used, when it resets and whether it allows more. */
export interface UsageWindow {
  percent: number;
  resets_at: string;
  status: WindowStatus;
}

/** Claude's usage as the last reading said it: `as_of` is when it was written. */
export interface ClaudeUsage {
  as_of: string | null;
  five_hour: UsageWindow | null;
  seven_day: UsageWindow | null;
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
  /** Attaches an image to a task that waits on a human; answers what the factory stored. */
  attach(project: string, slug: string, image: File): Promise<Attachment>;
  /** Removes an image of a backlog task. */
  detach(project: string, slug: string, name: string): Promise<void>;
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
   * written so far, then each new one, until the session ends. With `tail`,
   * only the last `tail` lines written so far come first. Returns how to
   * stop. */
  followLog(project: string, slug: string, name: string, listener: LogListener, tail?: number): () => void;
  /** The project's activity, newest first: only entries before a time,
   * at most `limit` of them. */
  activity(project: string, page?: { before?: string; limit?: number }): Promise<ActivityEntry[]>;
  /** The project's archived tasks, newest closed first, a page at a time. */
  archive(project: string, query?: ArchiveQuery): Promise<Archive>;
  /** The project's archive stats over the last 30 days. */
  archiveStats(project: string): Promise<ArchiveStats>;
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
