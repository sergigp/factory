import type { Task } from "../api/factory";
import { PhaseBadge } from "../ui/PhaseBadge";
import { SectionHeader } from "../ui/SectionHeader";
import { TaskTitle } from "./TaskTitle";

/** The tasks in a phase, or waiting on someone, the app does not know: each shown neutrally, to open, with no move offered. */
export function OtherSection({ tasks }: { tasks: readonly Task[] }) {
  if (tasks.length === 0) {
    return null;
  }
  return (
    <section aria-label="Other">
      <SectionHeader title="Other" hint="in a state this app does not know" />
      <ul className="card rows">
        {tasks.map((task) => (
          <li key={task.slug} className="row">
            <span className="phase-column">
              <PhaseBadge phase={task.phase} />
            </span>
            <div className="row-main">
              <TaskTitle task={task} />
            </div>
          </li>
        ))}
      </ul>
    </section>
  );
}
