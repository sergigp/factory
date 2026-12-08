import type { CSSProperties } from "react";
import type { PlanSource, TaskDetail } from "../api/factory";
import { PullRequestButton } from "../board/PullRequestButton";
import { closedFigures, closedOutcome } from "./closed-card-text";

/** The state card of a closed or cancelled task: its outcome line, Open PR, and its figures. */
export function ClosedCard({ detail, source }: { detail: TaskDetail; source: PlanSource | undefined }) {
  const { task } = detail;
  const outcome = closedOutcome(detail, source);
  return (
    <section className="card state-card closed-state" aria-label="Outcome" style={{ "--phase-edge": `var(--phase-${task.phase}-text)` } as CSSProperties}>
      <div className="outcome-head">
        <h2 className={`outcome-title ${outcome.kind === "merged" ? "tone-done" : "tone-muted"}`}>{outcome.title}</h2>
        <span className="muted">{outcome.line}</span>
        <span className="grow" />
        <PullRequestButton url={task.pull_request_url} size="card" />
      </div>
      <dl className="outcome-figures">
        {closedFigures(detail).map((figure) => (
          <div key={figure.label}>
            <dt className="outcome-value">{figure.value}</dt>
            <dd className="muted">{figure.label}</dd>
          </div>
        ))}
      </dl>
    </section>
  );
}
