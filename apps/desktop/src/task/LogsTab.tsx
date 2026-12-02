import type { Task, TimelineEntry } from "../api/factory";
import { useApp } from "../app/app-context";
import { clock, useNow } from "../app/time";
import { useScheduler, useTimeline } from "../app/useBoard";
import { historySentence, schedulerLine } from "../board/task-text";

/** What happened to the task and what the factory did with it, latest
 * first, under a line on where it stands with the scheduler. A scheduler
 * that cannot be read leaves no line: the timeline is shown all the same. */
export function LogsTab({ task }: { task: Task }) {
  const app = useApp();
  const now = useNow();
  const timeline = useTimeline(app.project, task.slug);
  const scheduler = useScheduler();
  const line = scheduler.status === "loaded" ? schedulerLine(scheduler.value, app.project, task.slug) : null;
  if (timeline.status !== "loaded") {
    return null;
  }
  return (
    <div className="form">
      {line && <p className={line.danger ? "notice danger" : "muted"}>{line.text}</p>}
      <ul className="rows" aria-label="Timeline">
        {[...timeline.value].reverse().map((entry, index) => (
          <li key={index}>
            <span className="when muted">{clock(entry.at, now)}</span>
            <span className={entry.kind === "run-failed" ? "grow tone-danger" : "grow"}>{sentence(entry)}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}

function sentence(entry: TimelineEntry): string {
  switch (entry.kind) {
    case "history":
      return historySentence(entry);
    case "run-failed":
      return `Could not run: ${entry.message}`;
    default:
      return "";
  }
}
