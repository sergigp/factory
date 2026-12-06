import type { Task } from "../api/factory";
import { timeOfDay } from "../app/time";
import { PhaseBadge } from "../ui/PhaseBadge";
import { SectionHeader } from "../ui/SectionHeader";
import { endedText, wasMerged } from "./ended-text";
import { TaskTitle } from "./TaskTitle";

/** The tasks closed or cancelled today, and how each ended. */
export function DoneTodaySection({ tasks }: { tasks: readonly Task[] }) {
  if (tasks.length === 0) {
    return null;
  }
  return (
    <section aria-label="Done today">
      <SectionHeader title="Done today" hint="closed today" />
      <ul className="card rows">
        {tasks.map((task) => (
          <li key={task.slug} className="row">
            <PhaseBadge phase={task.phase} />
            <div className="row-main">
              <TaskTitle task={task} />
            </div>
            <span className={`ended${task.phase === "closed" && wasMerged(task) ? " merged" : ""}`}>{endedText(task)}</span>
            <span className="row-time">{timeOfDay(task.updated_at)}</span>
          </li>
        ))}
      </ul>
    </section>
  );
}
