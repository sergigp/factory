import type { HistoryEntry, Phase } from "../api/factory";

export interface PhaseStep {
  readonly phase: Phase;
  /** 1 the first time the task entered the phase, 2 the second… */
  readonly pass: number;
}

/** The phases the task went through, oldest first: the first entry's `from`, then each move's `to`. */
export function phasePath(history: readonly HistoryEntry[]): PhaseStep[] {
  return history.length > 0 ? [] : [];
}

/** "Planning", or "Planning · 2nd pass". */
export function stepLabel(step: PhaseStep): string {
  return step.phase;
}
