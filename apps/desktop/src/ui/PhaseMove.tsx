import type { Phase } from "../api/factory";
import { PhaseBadge } from "./PhaseBadge";

/** [From] → [To] as two phase badges. */
export function PhaseMove({ from, to }: { from: Phase; to: Phase }) {
  return (
    <span className="phase-move">
      <PhaseBadge phase={from} /> <span className="muted">→</span> <PhaseBadge phase={to} />
    </span>
  );
}
