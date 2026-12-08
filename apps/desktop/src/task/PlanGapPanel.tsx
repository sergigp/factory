import type { Task } from "../api/factory";
import { phaseLabel } from "../board/phase-label";
import { PlanGapDecision } from "./PlanGapDecision";

/** Where a plan gap sent the task back from, what to decide, that the code stays, and the human's decision. */
export function PlanGapPanel({ task, onDone }: { task: Task; onDone: () => void }) {
  return (
    <div className="form">
      <div>
        <h1>Sent back from {phaseLabel(task.plan_gap?.from ?? task.phase)}: the plan must change</h1>
      </div>
      <section className="field">
        <h2>To decide</h2>
        <p>{task.plan_gap?.reason ?? "The agent gave no reason."}</p>
      </section>
      <p className="muted">
        The code built so far stays in the worktree. The planner changes the plan from your decision, and the work goes on from that code.
      </p>
      <section className="move" aria-label="Your decision">
        <h2>Your decision</h2>
        <PlanGapDecision slug={task.slug} onDone={onDone} />
      </section>
    </div>
  );
}
