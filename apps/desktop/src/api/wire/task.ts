import { z } from "zod";
import { absentWhenNull } from "./absent-when-null";
import { WireAttachment } from "./attachment";
import { WirePhase } from "./phase";

const PhaseClock = z.object({
  seconds: z.number(),
  since: absentWhenNull(z.string()),
});

const PlanGap = z.object({
  from: WirePhase,
  reason: absentWhenNull(z.string()),
});

const PlanProgress = z.object({
  done: z.number(),
  total: z.number(),
});

const Route = z.object({
  kind: z.enum(["auto", "human"]),
  reasons: z.array(z.string()),
  set_by_person: z.boolean(),
});

const PullRequestStatus = z.object({
  state: z.enum(["open", "merged", "closed"]),
  review: z.enum(["none", "approved", "changes-requested"]),
  up_to_date: z.boolean(),
  checks: z.array(z.object({ name: z.string(), result: z.enum(["passed", "failed", "pending", "skipped"]) })),
});

const BranchChanges = z.object({
  files: z.number(),
  insertions: z.number(),
  deletions: z.number(),
});

/** The server's JSON for a task (its `TaskView`), read as the app's
 * `Task`: what it says is absent with `null` is `undefined`, and the
 * fields it adds that the app does not read are dropped. A field older
 * servers leave out is optional. */
export const WireTask = z.object({
  slug: z.string(),
  number: absentWhenNull(z.number()),
  title: absentWhenNull(z.string()),
  title_pending: z.boolean().optional(),
  description: z.string(),
  phase: WirePhase,
  blocked: absentWhenNull(z.string()),
  failed_gates: z.number(),
  failed_checks: absentWhenNull(z.string()),
  pull_request_url: absentWhenNull(z.string()),
  worktree: absentWhenNull(z.string()),
  branch: absentWhenNull(z.string()),
  plan: absentWhenNull(z.string()),
  waits_on: z.enum(["human", "agent", "pull-request", "nobody"]),
  agent_running: z.boolean(),
  agent_started_at: absentWhenNull(z.string()),
  phase_clock: absentWhenNull(PhaseClock),
  plan_gap: absentWhenNull(PlanGap),
  round_cap: absentWhenNull(z.number()),
  open_questions: z.number(),
  findings_awaiting_decision: z.number(),
  plan_progress: absentWhenNull(PlanProgress),
  problem: absentWhenNull(z.string()),
  updated_at: z.string(),
  attachments: z.array(WireAttachment).optional(),
  attachment_names: z.array(z.string()).optional(),
  route: absentWhenNull(Route),
  complexity: absentWhenNull(z.string()),
  waiting_for: absentWhenNull(z.enum(["checks", "mergeability", "approval"])),
  comments_waiting: z.number().optional(),
  follow_up_of: absentWhenNull(z.string()),
  pull_request_status: absentWhenNull(PullRequestStatus),
  changes: absentWhenNull(BranchChanges),
  current_log: absentWhenNull(z.string()),
  cost_usd: absentWhenNull(z.number()),
  archived: z.boolean().optional(),
});
export type WireTask = z.output<typeof WireTask>;
