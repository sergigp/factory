import type { AgentSession } from "../api/factory";
import { lasted } from "../app/time";
import { phaseLabel } from "../board/task-text";
import { dollars, phaseUsage, tokenCount } from "./usage";

/** What the task's agents used, per phase and in total; nothing without sessions. */
export function UsageSection({ sessions }: { sessions: AgentSession[] }) {
  const rows = phaseUsage(sessions);
  if (rows.length === 0) {
    return null;
  }
  return (
    <section className="field">
      <h2 className="label">Usage</h2>
      <ol className="usage">
        {rows.map((row) => (
          <li key={row.phase}>
            <span className="usage-head">
              <span className="strong">{row.phase === "total" ? "Total" : phaseLabel(row.phase)}</span>
              {` · ${lasted(row.seconds)} · ${dollars(row.costUsd)}`}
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
