import type { Task } from "../api/factory";
import { useNow } from "../app/time";
import { SectionHeader } from "../ui/SectionHeader";
import { DoneRow } from "./DoneRow";
import { doneOutcome } from "./ended-text";
import { TaskTitle } from "./TaskTitle";

/** The tasks closed or cancelled in the board's last days, and how and when each ended. */
export function DoneRecentlySection({ tasks }: { tasks: readonly Task[] }) {
  const now = useNow();
  if (tasks.length === 0) {
    return null;
  }
  return (
    <section aria-label="Done recently">
      <SectionHeader title="Done recently" />
      <ul className="card rows done-rows">
        {tasks.map((task) => (
          <DoneRow
            key={task.slug}
            phase={task.phase}
            title={<TaskTitle task={task} />}
            agentSeconds={task.agent_seconds}
            costUsd={task.cost_usd}
            outcome={doneOutcome(task)}
            endedAt={task.updated_at}
            pullRequestUrl={task.pull_request_url}
            now={now}
          />
        ))}
      </ul>
    </section>
  );
}
