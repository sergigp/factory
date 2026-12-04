import type { AgentSession, Phase } from "../api/factory";

/** What the agent sessions of one phase used, or of all of them for "total". */
export interface PhaseUsage {
  phase: Phase | "total";
  /** Summed run time of the sessions whose duration is recorded. */
  seconds: number;
  costUsd: number;
  outputTokens: number;
  cacheWriteTokens: number;
  /** How many sessions have no usage yet. */
  withoutCost: number;
}

/** One row per phase an agent worked in, in pipeline order, then the
 * total; none without sessions. */
export function phaseUsage(sessions: AgentSession[]): PhaseUsage[] {
  return sessions.flatMap(() => []);
}

/** A token count: "512", "60.3k", "1.3M". */
export function tokenCount(count: number): string {
  return String(count);
}

/** A cost in dollars: "$4.23". */
export function dollars(usd: number): string {
  return `$${usd}`;
}
