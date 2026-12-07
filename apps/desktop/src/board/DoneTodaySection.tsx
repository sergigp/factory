import type { Task } from "../api/factory";
import { SectionHeader } from "../ui/SectionHeader";
import { PhaseBadge } from "../ui/PhaseBadge";
import { costText } from "./cost-text";
import { doneText } from "./ended-text";
import { PullRequestButton } from "./PullRequestButton";
import { TaskTitle } from "./TaskTitle";

/** The tasks closed or cancelled today, and how and when each ended. */
export function DoneTodaySection({ tasks }: { tasks: readonly Task[] }) {
  if (tasks.length === 0) {
    return null;
  }
  return (
    <section aria-label="Done today">
      <SectionHeader title="Done today" />
      <ul className="card rows done-rows">
        {tasks.map((task) => {
          const done = doneText(task);
          return (
            <li key={task.slug} className="row">
              <span className="phase-column">
                <PhaseBadge phase={task.phase} />
              </span>
              <div className="row-main">
                <TaskTitle task={task} />
              </div>
              <span className="row-cost">{costText(task.cost_usd)}</span>
              <span className={`row-outcome outcome${done.outcome === undefined ? "" : ` outcome-${done.outcome}`}`}>{done.text}</span>
              <span className="row-pr">
                <PullRequestButton url={task.pull_request_url} size="row" />
              </span>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
