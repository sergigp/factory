import type { CostByPhase } from "../api/factory";

export interface CostShare {
  readonly phase: "planning" | "building" | "verification" | "publishing" | "review";
  readonly label: string;
  /** Of the total, 0–1, for the bar. */
  readonly fraction: number;
  /** Rounded whole percent, for the legend. */
  readonly percent: number;
}

/** Pipeline order, phases with no cost left out; [] when nothing was spent. */
export function costShares(byPhase: CostByPhase): readonly CostShare[] {
  return [];
}
