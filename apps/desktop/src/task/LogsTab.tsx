import type { Task, TimelineEntry } from "../api/factory";
import { useApp } from "../app/app-context";
import { clock, useNow } from "../app/time";
import { useTimeline } from "../app/useBoard";
import { historySentence } from "../board/task-text";

/** What happened to the task and what the factory did with it, latest
 * first. */
export function LogsTab({ task }: { task: Task }) {
  const app = useApp();
  const now = useNow();
  const timeline = useTimeline(app.project, task.slug);
  if (timeline.status !== "loaded") {
    return null;
  }
  return (
    <div className="form">
      <ul className="rows" aria-label="Timeline">
        {[...timeline.value].reverse().map((entry, index) => (
          <li key={index}>
            <span className="when muted">{clock(entry.at, now)}</span>
            <span className="grow">{sentence(entry)}</span>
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
    default:
      return "";
  }
}
