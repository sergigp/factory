import type { HistoryEntry } from "../api/factory";
import { phasePath, stepLabel } from "./phase-path";

/** The list "Phase path", or nothing while the task never left the backlog. */
export function PhasePath({ history }: { history: HistoryEntry[] }) {
  const steps = phasePath(history);
  if (steps.length <= 1) {
    return null;
  }
  return (
    <ol aria-label="Phase path">
      {steps.map((step) => (
        <li key={`${step.phase}-${step.pass}`}>{stepLabel(step)}</li>
      ))}
    </ol>
  );
}
