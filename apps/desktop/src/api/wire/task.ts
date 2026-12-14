import { z } from "zod";
import { absentWhenNull } from "./absent-when-null";
import { WireAttachment } from "./attachment";
import { knownOr } from "./known-or";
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
  kind: knownOr(["auto", "human"], "unknown"),
  reasons: z.array(z.string()),
  set_by_person: z.boolean(),
});

const PullRequestStatus = z.object({
  state: knownOr(["open", "merged", "closed"], "unknown"),
  review: knownOr(["none", "approved", "changes-requested"], "unknown"),
  up_to_date: z.boolean(),
  checks: z.array(z.object({ name: z.string(), result: knownOr(["passed", "failed", "pending", "skipped"], "unknown") })),
});

const BranchChanges = z.object({
  files: z.number(),
  insertions: z.number(),
  deletions: z.number(),
});

/** The server's JSON for a task (its `TaskView`), read as the app's
 * `Task`: what it says is absent with `null` is `undefined`, and the
 * fields it adds that the app does not read are dropped. A field older
 * servers leave out is optional. A value of an enum the app does not know
 * (a newer server's) reads as `unknown`, but for `waiting_for`: one it does
 * not know is left out, and the task in review waits for nothing named. */
export const WireTask = z.object({
  slug: z.string(),
  number: absentWhenNull(z.number()),
  title: absentWhenNull(z.string()),
  title_pending: z.boolean().optional(),
  description: z.string(),
  auto_build: z.boolean().default(false),
  phase: WirePhase,
  blocked: absentWhenNull(z.string()),
  failed_gates: z.number(),
  failed_checks: absentWhenNull(z.string()),
  pull_request_url: absentWhenNull(z.string()),
  worktree: absentWhenNull(z.string()),
  branch: absentWhenNull(z.string()),
  plan: absentWhenNull(z.string()),
  waits_on: knownOr(["human", "agent", "pull-request", "nobody"], "unknown"),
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
  waiting_for: absentWhenNull(knownOr(["checks", "mergeability", "approval"], undefined)),
  comments_waiting: z.number().optional(),
  follow_up_of: absentWhenNull(z.string()),
  pull_request_status: absentWhenNull(PullRequestStatus),
  changes: absentWhenNull(BranchChanges),
  current_log: absentWhenNull(z.string()),
  cost_usd: absentWhenNull(z.number()),
  archived: z.boolean().optional(),
  kept_branch: absentWhenNull(z.string()),
});
export type WireTask = z.output<typeof WireTask>;
