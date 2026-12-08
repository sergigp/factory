import { z } from "zod";
import { absentWhenNull } from "./absent-when-null";
import { knownOr } from "./known-or";

const UsageWindow = z.object({
  percent: z.number(),
  resets_at: z.string(),
  status: knownOr(["allowed", "allowed_warning", "rejected"], "unknown"),
});

const ClaudeUsage = z.object({
  as_of: absentWhenNull(z.string()),
  five_hour: absentWhenNull(UsageWindow),
  seven_day: absentWhenNull(UsageWindow),
});

/** The server's JSON for what its scheduler is doing, read as a `SchedulerStatus`. */
export const WireSchedulerStatus = z.object({
  max_agents: z.number(),
  running: z.array(z.object({ project: z.string(), task: z.string(), log: absentWhenNull(z.string()) })),
  queue: z.array(
    z.object({
      project: z.string(),
      task: z.string(),
      waiting_since: z.string(),
      paused: z.boolean(),
      problem: absentWhenNull(z.string()),
    }),
  ),
  usage_limit_resets_at: absentWhenNull(z.string()),
  claude_usage: absentWhenNull(ClaudeUsage),
});
export type WireSchedulerStatus = z.output<typeof WireSchedulerStatus>;
