import type { ArchiveOutcome } from "../api/factory";

/** "✓ Merged" in `--running`, "✕ Cancelled" / "✕ PR closed" muted. */
export function OutcomeBadge({ outcome }: { outcome: ArchiveOutcome }) {
  return <span>{outcome}</span>;
}
