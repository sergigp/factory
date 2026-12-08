import type { Phase } from "../api/factory";
import { phaseLabel } from "../board/phase-label";

/** A task's phase as a badge in the phase's colour. */
export function PhaseBadge({ phase }: { phase: Phase }) {
  return <span className={`badge badge-phase badge-${phase}`}>{phaseLabel(phase)}</span>;
}
