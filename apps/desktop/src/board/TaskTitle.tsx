import type { Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { TaskImage } from "../task/TaskImages";
import { isTitlePending, taskHeading } from "./task-heading";

/** The title button opening the task, then a thumbnail of each of its images; or the "Naming the task…" skeleton. */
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
  const title = (
    <button type="button" className="card-title" title={task.description} onClick={() => app.go({ name: "task", slug: task.slug })}>
      {task.number !== undefined && (
        <>
          <span className="muted">#{task.number}</span>{" "}
        </>
      )}
      {taskHeading(task)}
    </button>
  );
  const images = task.attachment_names ?? [];
  if (images.length === 0) {
    return title;
  }
  return (
    <span className="title-line">
      {title}
      <span className="title-images" role="group" aria-label="Images">
        {images.map((name) => (
          <TaskImage key={name} slug={task.slug} name={name} />
        ))}
      </span>
    </span>
  );
}
