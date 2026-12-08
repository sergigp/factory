import type { Phase } from "../api/factory";

const PHASE_LABELS: Record<Phase, string> = {
  backlog: "Backlog",
  planning: "Planning",
  "ready-to-build": "Ready to build",
  building: "Building",
  verification: "Verification",
  publishing: "Publishing",
  review: "Review",
  revise: "Revise",
  merging: "Merging",
  closed: "Closed",
  cancelled: "Cancelled",
  unknown: "Unknown",
};

export function phaseLabel(phase: Phase): string {
  return PHASE_LABELS[phase];
}
