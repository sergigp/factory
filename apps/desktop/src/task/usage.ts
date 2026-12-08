import { PHASES, type AgentSession, type Phase } from "../api/factory";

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

/** One row per phase an agent worked in, in pipeline order, then those
 * outside the pipeline ("cancelled"), then the total; none without
 * sessions. The rows add up to the total. */
export function phaseUsage(sessions: AgentSession[]): PhaseUsage[] {
  if (sessions.length === 0) {
    return [];
  }
  const pipeline: readonly Phase[] = PHASES;
  const outside = [...new Set(sessions.map((session) => session.phase).filter((phase) => !pipeline.includes(phase)))];
  const phases = [...pipeline, ...outside].filter((phase) => sessions.some((session) => session.phase === phase));
  const rows = phases.map((phase) => summed(phase, sessions.filter((session) => session.phase === phase)));
  return [...rows, summed("total", sessions)];
}

/** A token count: "512", "60.3k", "1.3M". */
export function tokenCount(count: number): string {
  if (count < 1_000) {
    return String(count);
  }
  if (count < 1_000_000) {
    return `${(count / 1_000).toFixed(1)}k`;
  }
  return `${(count / 1_000_000).toFixed(1)}M`;
}

/** A cost in dollars: "$4.23". */
export function dollars(usd: number): string {
  return `$${usd.toFixed(2)}`;
}

function summed(phase: Phase | "total", sessions: AgentSession[]): PhaseUsage {
  return {
    phase,
    seconds: total(sessions, (session) => session.seconds ?? 0),
    costUsd: total(sessions, (session) => session.usage?.cost_usd ?? 0),
    outputTokens: total(sessions, (session) => session.usage?.output_tokens ?? 0),
    cacheWriteTokens: total(sessions, (session) => session.usage?.cache_write_tokens ?? 0),
    withoutCost: sessions.filter((session) => session.usage === undefined).length,
  };
}

function total(sessions: AgentSession[], amount: (session: AgentSession) => number): number {
  return sessions.reduce((sum, session) => sum + amount(session), 0);
}
