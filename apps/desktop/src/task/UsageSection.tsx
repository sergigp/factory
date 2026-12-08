import type { AgentSession } from "../api/factory";
import { lasted } from "../app/time";
import { phaseLabel } from "../board/phase-label";
import { dollars, phaseUsage, tokenCount, type PhaseUsage } from "./usage";

/** The document "Cost and tokens": what the task's agents used, per phase and in total; nothing without sessions. */
export function UsageSection({ sessions }: { sessions: AgentSession[] }) {
  const rows = phaseUsage(sessions);
  if (rows.length === 0) {
    return null;
  }
  return (
    <section className="field">
      <h2>Cost and tokens</h2>
      <ol className="usage">
        {rows.map((row) => (
          <li key={row.phase}>
            <span className="usage-head">
              <span className="strong">{row.phase === "total" ? "Total" : phaseLabel(row.phase)}</span>
              {` · ${lasted(row.seconds)} · `}
              <Cost row={row} />
            </span>
            <span className="usage-tokens small muted">
              {`${tokenCount(row.outputTokens)} output · ${tokenCount(row.cacheWriteTokens)} cache write`}
            </span>
          </li>
        ))}
      </ol>
    </section>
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
