import type { AgentSession, Task } from "../api/factory";
import { phaseLabel } from "../board/task-text";
import { Sessions } from "./ChecksPanel";

/** Where a plan gap sent the task back from, what to decide, and that the code stays. */
export function PlanGapPanel({ task, sessions }: { task: Task; sessions: AgentSession[] }) {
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
      <Sessions slug={task.slug} sessions={sessions} running={task.agent_running} />
    </div>
  );
}
