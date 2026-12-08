import type {
  Attachment,
  BranchChanges,
  Phase,
  PlanProgress,
  PullRequestStatus,
  Readiness,
  ReviewWait,
  Route,
  WaitsOn,
} from "../factory";

/** The server's JSON for a task, where `null` says a field is absent. The
 * app reads it as a `Task`. */
export interface WireTask {
  slug: string;
  number: number | null;
  title: string | null;
  title_pending?: boolean;
  description: string;
  phase: Phase;
  blocked: string | null;
  failed_gates: number;
  failed_checks: string | null;
  pull_request_url: string | null;
  worktree: string | null;
  branch: string | null;
  plan: string | null;
  waits_on: WaitsOn;
  agent_running: boolean;
  agent_started_at?: string | null;
  phase_clock?: WirePhaseClock | null;
  plan_gap?: WirePlanGap | null;
  round_cap: number | null;
  open_questions: number;
  findings_awaiting_decision: number;
  plan_progress?: PlanProgress | null;
  problem: string | null;
  updated_at: string;
  attachments?: Attachment[];
  attachment_names?: string[];
  readonly route?: Route;
  readonly complexity?: string;
  readonly waiting_for?: ReviewWait;
  readonly comments_waiting?: number;
  readonly follow_up_of?: string;
  pull_request_status?: PullRequestStatus | null;
  changes?: BranchChanges | null;
  current_log?: string | null;
  readonly cost_usd?: number | null;
  archived?: boolean;
}

export interface WirePhaseClock {
  seconds: number;
  since: string | null;
}

export interface WirePlanGap {
  from: Phase;
  reason: string | null;
}

/** The server's JSON for a project on the board. */
export interface WireProjectBoard {
  name: string;
  repository: string;
  readiness: Readiness;
  tasks: WireTask[];
  error: string | null;
}
