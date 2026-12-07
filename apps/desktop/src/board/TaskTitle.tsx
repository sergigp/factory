import type { Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { isTitlePending, taskHeading } from "./task-text";

/** The title button opening the task, or the "Naming the task…" skeleton. */
export function TaskTitle({ task }: { task: Task }) {
  const app = useApp();
  if (isTitlePending(task)) {
    return (
      <span className="skeleton" aria-busy="true">
        <span className="spinner" aria-hidden="true" />
        Naming the task…
      </span>
    );
  }
  return (
    <button type="button" className="card-title" title={task.description} onClick={() => app.go({ name: "task", slug: task.slug })}>
      {task.number !== null && (
        <>
          <span className="muted">#{task.number}</span>{" "}
        </>
      )}
      {taskHeading(task)}
    </button>
  );
}
