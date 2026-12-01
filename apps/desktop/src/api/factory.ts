/** What the app asks the factory for. The factory server answers, over
 * HTTP, or a fake in memory. The shapes are the server's JSON. */

export const PHASES = [
  "backlog",
  "planning",
  "ready-to-build",
  "building",
  "verification",
  "publishing",
  "published",
  "closed",
] as const;

export type Phase = (typeof PHASES)[number] | "cancelled";

/** Who makes a task's next move. Decided by the factory. */
export type WaitsOn = "human" | "agent" | "nobody";

/** A task as `factory list` shows it. */
export interface Task {
  slug: string;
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
  open_questions: number;
  findings_awaiting_decision: number;
  updated_at: string;
}

export interface ProjectBoard {
  name: string;
  repository: string;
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

/** One agent session: what was started for a phase. */
export interface AgentSession {
  at: string;
  phase: Phase;
  /** What the session ended with, when that is known. */
  outcome: string | null;
  /** The name of the session's log, to ask the factory for it. */
  log: string;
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
}

/** What a human sends to a blocked task. A question left out goes with the
 * agent's recommendation. */
export interface Answer {
  questions: Record<string, string>;
  findings: Record<string, Decision>;
  comment: string;
}

/** The refusals the app says in its own words, or reacts to. */
export const REFUSAL_CODES = ["work-would-be-lost", "pull-request-not-merged", "already-exists"] as const;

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

export interface Factory {
  board(): Promise<ProjectBoard[]>;
  task(project: string, slug: string): Promise<TaskDetail>;
  add(project: string, description: string, slug: string | null): Promise<Task>;
  plan(project: string, slug: string): Promise<void>;
  build(project: string, slug: string): Promise<void>;
  feedback(project: string, slug: string, text: string): Promise<void>;
  answer(project: string, slug: string, answer: Answer): Promise<void>;
  close(project: string, slug: string): Promise<void>;
  cancel(project: string, slug: string, discardWork: boolean): Promise<void>;
  remove(project: string, slug: string): Promise<void>;
  /** Starts the agent of a task now, as `factory run <task>` does, without
   * waiting for the factory to start it by itself. Returns at once: the
   * board changes as the agents work. */
  run(project: string, slug: string): Promise<void>;
  /** Runs the checks of the task's phase without moving it. */
  gate(project: string, slug: string): Promise<GateCheck[]>;
  /** What an agent session wrote, by the name of its log. */
  log(project: string, slug: string, name: string): Promise<string>;
  /** Calls `onChange` whenever something changed. Returns how to stop. */
  onChange(onChange: () => void): () => void;
}
