import type { AgentSession, Task } from "../api/factory";
import { Sessions } from "./ChecksPanel";

/** Where a plan gap sent the task back from, what to decide, and that the code stays. */
export function PlanGapPanel({ task, sessions }: { task: Task; sessions: AgentSession[] }) {
  return (
    <div className="form">
      <Sessions slug={task.slug} sessions={sessions} running={task.agent_running} />
    </div>
  );
}
