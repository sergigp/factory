import type { HistoryEntry } from "../api/factory";
import { phasePath, stepLabel } from "./phase-path";

/** The list "Phase path", or nothing while the task never left the backlog. */
export function PhasePath({ history }: { history: HistoryEntry[] }) {
  const steps = phasePath(history);
  if (steps.length <= 1) {
    return null;
  }
  return (
    <ol className="phase-path small muted" aria-label="Phase path">
      {steps.map((step, index) => (
        <li key={`${step.phase}-${step.pass}`} aria-current={index === steps.length - 1 ? "step" : undefined}>
          {stepLabel(step)}
        </li>
      ))}
    </ol>
  );
}
