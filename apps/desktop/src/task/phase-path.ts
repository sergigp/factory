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
  return step.pass === 1 ? phaseLabel(step.phase) : `${phaseLabel(step.phase)} · ${ordinal(step.pass)} pass`;
}

/** "2nd", "3rd", "4th", "11th", "21st"… */
function ordinal(count: number): string {
  const teen = count % 100 >= 11 && count % 100 <= 13;
  const suffix = teen ? "th" : (["th", "st", "nd", "rd"][count % 10] ?? "th");
  return `${count}${suffix}`;
}
