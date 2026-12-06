import type { CostShare } from "../archive/cost-shares";

/** A stacked bar and its legend, each part in `--phase-<id>-text`. */
export function CostBar({ shares, label }: { shares: readonly CostShare[]; label: string }) {
  return (
    <ul aria-label={label}>
      {shares.map((share) => (
        <li key={share.phase}>{share.label}</li>
      ))}
    </ul>
  );
}
