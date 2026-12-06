import type { Phase } from "../api/factory";
import { phaseLabel } from "../board/task-text";

/** "Verification → Publishing". */
export function PhaseMove({ from, to }: { from: Phase; to: Phase }) {
  return (
    <span>
      <span>{phaseLabel(from)}</span> → <span>{phaseLabel(to)}</span>
    </span>
  );
}
