import type { AgentSession } from "../api/factory";
import { lasted } from "../app/time";
import { PhaseBadge } from "../ui/PhaseBadge";
import { dollars, phaseUsage, tokenCount, type PhaseUsage } from "./usage";

/** The document "Cost and tokens": what the task's agents used, a row per phase and the total; nothing without sessions. */
export function UsageSection({ sessions }: { sessions: AgentSession[] }) {
  const rows = phaseUsage(sessions);
  if (rows.length === 0) {
    return null;
  }
  return (
    <>
      <h2>Cost and tokens</h2>
      <div className="scroll-x">
        <table className="table usage-table">
          <thead>
            <tr>
              <th scope="col">Phase</th>
              <th scope="col" className="number">Agent time</th>
              <th scope="col" className="number">Cost</th>
              <th scope="col" className="number">Output tokens</th>
              <th scope="col" className="number">Cache write</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((row) => (
              <tr key={row.phase} className={row.phase === "total" ? "total" : undefined}>
                <th scope="row">{row.phase === "total" ? "Total" : <PhaseBadge phase={row.phase} />}</th>
                <td className="number">{lasted(row.seconds)}</td>
                <td className="number">
                  <Cost row={row} />
                </td>
                <td className="number">{tokenCount(row.outputTokens)}</td>
                <td className="number">{tokenCount(row.cacheWriteTokens)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </>
  );
}

/** The row's cost, marked "+" when some of its runs have no cost yet. */
function Cost({ row }: { row: PhaseUsage }) {
  if (row.withoutCost === 0) {
    return <span className="usage-cost">{dollars(row.costUsd)}</span>;
  }
  const runs = row.withoutCost === 1 ? "1 run" : `${row.withoutCost} runs`;
  return (
    <span className="usage-cost" title={`${runs} without a cost yet`}>
      {`${dollars(row.costUsd)}+`}
    </span>
  );
}
