import type { ArchivedTask } from "../api/factory";
import { outcomeText } from "../archive/archive-groups";

/** "✓ Merged" in `--running`, "✕ Cancelled" / "✕ PR closed" muted. */
export function OutcomeBadge({ outcome }: { outcome: ArchivedTask["outcome"] }) {
  return <span className={`outcome outcome-${outcome}`}>{outcomeText(outcome)}</span>;
}
