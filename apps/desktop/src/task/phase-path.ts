import type { HistoryEntry, Phase } from "../api/factory";
import { phaseLabel } from "../board/task-text";

export interface PhaseStep {
  readonly phase: Phase;
  /** 1 the first time the task entered the phase, 2 the second… */
  readonly pass: number;
}

/** The phases the task went through, oldest first: the first entry's `from`, then each move's `to`. */
export function phasePath(history: readonly HistoryEntry[]): PhaseStep[] {
  const first = history[0];
  if (first === undefined) {
    return [];
  }
  const phases = [first.from, ...history.filter((entry) => entry.from !== entry.to).map((entry) => entry.to)];
  return phases.map((phase, index) => ({ phase, pass: phases.slice(0, index + 1).filter((entered) => entered === phase).length }));
}

/** "Planning", or "Planning · 2nd pass". */
export function stepLabel(step: PhaseStep): string {
  return step.pass === 1 ? phaseLabel(step.phase) : `${phaseLabel(step.phase)} · ${step.pass}nd pass`;
}
