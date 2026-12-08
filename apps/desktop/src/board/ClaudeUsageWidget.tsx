import type { SchedulerStatus } from "../api/factory";
import { useNow } from "../app/time";
import { claudeUsageWidget } from "./claude-usage-widget";

/** Claude's two usage windows with their reset times, above the activity; the last known values while no agent runs. */
export function ClaudeUsageWidget({ scheduler }: { scheduler: SchedulerStatus | undefined }) {
  const now = useNow();
  const widget = claudeUsageWidget(scheduler?.claude_usage, scheduler?.queue.length ?? 0, now);
  return (
    <section className="usage-widget" aria-label="Claude usage">
      <div className="usage-head">
        <h2>Claude usage</h2>
        {widget.asOf !== undefined && <span className="hint">as of {widget.asOf}</span>}
      </div>
      {scheduler !== undefined && (
        <>
          {widget.rows.map((row) => (
            <div key={row.label} className={`usage-row usage-${row.state}`}>
              <div className="usage-line">
                <span className="usage-label">{row.label}</span>
                <span className="usage-percent">{row.percent}</span>
              </div>
              <meter className="usage-bar" min={0} max={100} value={row.fill} aria-label={`${row.label} used`} />
              <span className="usage-reset-line">{row.line}</span>
            </div>
          ))}
          {widget.paused !== undefined && <p className="usage-paused">{widget.paused}</p>}
        </>
      )}
    </section>
  );
}
