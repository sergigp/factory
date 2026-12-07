import type { Task } from "../api/factory";
import { timeOfDay } from "../app/time";
import { OutcomeBadge } from "../ui/OutcomeBadge";
import { PhaseBadge } from "../ui/PhaseBadge";
import { SectionHeader } from "../ui/SectionHeader";
import { costText } from "./cost-text";
import { doneOutcome } from "./ended-text";
import { PullRequestButton } from "./PullRequestButton";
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
        {tasks.map((task) => {
          const outcome = doneOutcome(task);
          return (
            <li key={task.slug} className="row">
              <span className="phase-column">
                <PhaseBadge phase={task.phase} />
              </span>
              <div className="row-main">
                <TaskTitle task={task} />
              </div>
              <span className="row-outcome">{outcome && <OutcomeBadge outcome={outcome} />}</span>
              <span className="row-cost">{costText(task.cost_usd)}</span>
              <span className="row-pr">
                <PullRequestButton url={task.pull_request_url} size="row" />
              </span>
              <span className="row-time">{timeOfDay(task.updated_at)}</span>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
