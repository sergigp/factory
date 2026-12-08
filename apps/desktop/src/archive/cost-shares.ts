import type { CostByPhase } from "../api/factory";

export interface CostShare {
  readonly phase: "planning" | "building" | "verification" | "publishing" | "review";
  readonly label: string;
  /** Of the total, 0–1, for the bar. */
  readonly fraction: number;
  /** Rounded whole percent, for the legend. */
  readonly percent: number;
}

const PHASES: readonly Pick<CostShare, "phase" | "label">[] = [
  { phase: "planning", label: "Planning" },
  { phase: "building", label: "Building" },
  { phase: "verification", label: "Verification" },
  { phase: "publishing", label: "Publishing" },
  { phase: "review", label: "Review" },
];

/** Pipeline order, phases whose share rounds to 0% left out; [] when nothing was spent. */
export function costShares(byPhase: CostByPhase): readonly CostShare[] {
  const total = PHASES.reduce((sum, { phase }) => sum + byPhase[phase], 0);
  return PHASES.map(({ phase, label }) => {
    const fraction = total === 0 ? 0 : byPhase[phase] / total;
    return { phase, label, fraction, percent: Math.round(fraction * 100) };
  }).filter(({ percent }) => percent > 0);
}
