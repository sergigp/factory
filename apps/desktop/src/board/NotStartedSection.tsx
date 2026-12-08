import type { Readiness, Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { useFactory } from "../app/factory-context";
import { startPlanning } from "../app/moves";
import { addedAgo, useNow } from "../app/time";
import { PhaseBadge } from "../ui/PhaseBadge";
import { SectionHeader } from "../ui/SectionHeader";
import { TaskTitle } from "./TaskTitle";
import { isTitlePending } from "./task-heading";

/** The backlog: each task with when it was added and a "Plan" button. */
export function NotStartedSection({ tasks, readiness }: { tasks: readonly Task[]; readiness: Readiness }) {
  const app = useApp();
  const factory = useFactory();
  const now = useNow();
  if (tasks.length === 0) {
    return null;
  }
  return (
    <section aria-label="Not started">
      <SectionHeader title="Not started" hint="backlog" />
      <ul className="card rows">
        {tasks.map((task) => (
          <li key={task.slug} className="row">
            <span className="phase-column">
              <PhaseBadge phase={task.phase} />
            </span>
            <div className="row-main">
              <TaskTitle task={task} />
            </div>
            <span className="row-aside">added {addedAgo(task.updated_at, now)}</span>
            {!isTitlePending(task) && (
              <button
                type="button"
                className="button compact"
                disabled={!readiness.ready}
                title={readiness.ready ? undefined : "The project is not ready"}
                onClick={() => void app.act(() => startPlanning(factory, app.project, task.slug))}
              >
                Plan
              </button>
            )}
          </li>
        ))}
      </ul>
    </section>
  );
}
