import type { Phase } from "../api/factory";
import { phaseLabel } from "../board/task-text";

/** "Verification → Publishing", each name in its phase's text colour. */
export function PhaseMove({ from, to }: { from: Phase; to: Phase }) {
  return (
    <span>
      <span className={`phase-text-${from}`}>{phaseLabel(from)}</span> → <span className={`phase-text-${to}`}>{phaseLabel(to)}</span>
    </span>
  );
}
