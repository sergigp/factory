import type { ArchiveStats } from "../api/factory";
import { useArchiveStats } from "../app/use-archive-stats";
import { CostBar } from "../ui/CostBar";
import { StatTile } from "../ui/StatTile";
import { tookText, wholeDollars } from "./archive-text";
import { costShares } from "./cost-shares";

/** "Last 30 days" tiles, "Where the money went" and "How it works". */
export function ArchiveAside({ project }: { project: string }) {
  const stats = useArchiveStats(project);
  return (
    <aside className="archive-aside" aria-label="Archive summary">
      {stats.status === "loading" && <p className="muted">Loading…</p>}
      {stats.status === "failed" && <p className="notice danger">Could not read the last 30 days: {stats.message}</p>}
      {stats.status === "loaded" && <Spending stats={stats.value} />}
      <section aria-label="How it works">
        <h2 className="aside-heading">How it works</h2>
        <p className="small muted">
          Tasks move here the day after they&apos;re closed or cancelled. Open one to read its request, plan, decisions and cost. A cancelled task can be copied into a new one.
        </p>
      </section>
    </aside>
  );
}

function Spending({ stats }: { stats: ArchiveStats }) {
  const shares = costShares(stats.cost_by_phase);
  const tiles = [
    { value: String(stats.tasks_merged), label: "tasks merged" },
    { value: wholeDollars(stats.spent_usd), label: "spent" },
    { value: tookText(stats.median_agent_seconds), label: "median agent time" },
    { value: stats.median_cost_usd === undefined ? "—" : wholeDollars(stats.median_cost_usd), label: "median per task" },
  ];
  return (
    <>
      <section aria-label="Last 30 days">
        <h2 className="aside-heading">Last 30 days</h2>
        <ul className="stat-tiles" aria-label="Last 30 days">
          {tiles.map((tile) => (
            <li key={tile.label}>
              <StatTile value={tile.value} label={tile.label} />
            </li>
          ))}
        </ul>
      </section>
      <section aria-label="Where the money went">
        <h2 className="aside-heading">Where the money went</h2>
        {shares.length === 0 ? <p className="small muted">Nothing spent in the last 30 days.</p> : <CostBar shares={shares} label="Cost by phase" />}
      </section>
    </>
  );
}
