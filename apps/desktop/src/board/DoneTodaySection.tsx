import type { Task } from "../api/factory";
import { timeOfDay } from "../app/time";
import { PhaseBadge } from "../ui/PhaseBadge";
import { SectionHeader } from "../ui/SectionHeader";
import { endedText } from "./ended-text";
import { PullRequestLink } from "./PullRequestLink";
import { TaskTitle } from "./TaskTitle";

/** The tasks closed or cancelled today, and how each ended. */
export function DoneTodaySection({ tasks }: { tasks: readonly Task[] }) {
  if (tasks.length === 0) {
    return null;
  }
  return (
    <section aria-label="Done today">
      <SectionHeader title="Done today" hint="older tasks are in the archive" />
      <ul className="card rows">
        {tasks.map((task) => (
          <li key={task.slug} className="row">
            <PhaseBadge phase={task.phase} />
            <div className="row-main">
              <TaskTitle task={task} />
            </div>
            {endedText(task) !== undefined && <span className="ended merged">{endedText(task)} ·</span>}{" "}
            <PullRequestLink url={task.pull_request_url} />
            <span className="row-time">{timeOfDay(task.updated_at)}</span>
          </li>
        ))}
      </ul>
    </section>
  );
}
