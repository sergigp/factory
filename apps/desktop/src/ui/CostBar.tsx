import type { CostShare } from "../archive/cost-shares";

/** A stacked bar and its legend, each part in `--phase-<id>-text`. */
export function CostBar({ shares, label }: { shares: readonly CostShare[]; label: string }) {
  const colour = (share: CostShare) => `var(--phase-${share.phase}-text)`;
  return (
    <div className="cost-bar">
      <div className="cost-bar-track" role="img" aria-label={label}>
        {shares.map((share) => (
          <span key={share.phase} style={{ flexGrow: share.fraction, background: colour(share) }} />
        ))}
      </div>
      <ul className="cost-bar-legend" aria-label={label}>
        {shares.map((share) => (
          <li key={share.phase}>
            <span className="cost-bar-swatch" aria-hidden="true" style={{ background: colour(share) }} />
            {share.label} <span className="muted">{share.percent}%</span>
          </li>
        ))}
      </ul>
    </div>
  );
}
