import type { UsageWindow } from "../factory";

/** The server's JSON for what its scheduler is doing. */
export interface WireSchedulerStatus {
  max_agents: number;
  running: { project: string; task: string; log: string | null }[];
  queue: { project: string; task: string; waiting_since: string; paused: boolean; problem: string | null }[];
  usage_limit_resets_at: string | null;
  claude_usage?: WireClaudeUsage | null;
}

/** The server's JSON for Claude's usage. */
export interface WireClaudeUsage {
  as_of: string | null;
  five_hour: UsageWindow | null;
  seven_day: UsageWindow | null;
}
