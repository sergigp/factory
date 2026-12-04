import { factory } from "../api/current-factory";
import type { Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { shortDate } from "../app/time";
import { taskHeading } from "../board/task-text";
import { Dialog } from "./Dialog";

/** The cancelled tasks, which are kept off the board. */
export function CancelledDialog({ tasks, onClose }: { tasks: Task[]; onClose(): void }) {
  const app = useApp();
  return (
    <Dialog title="Cancelled tasks" subtitle={`In ${app.project}`} onClose={onClose} footer={<span className="muted">Removing a record deletes the task's history. The branch is not touched.</span>}>
      {tasks.length === 0 ? (
        <p className="muted">No cancelled tasks.</p>
      ) : (
        <ul className="rows">
          {tasks.map((task) => (
            <li key={task.slug}>
              <span className="grow">
                <span className="strong">{taskHeading(task)}</span>
                <br />
                <span className="mono small muted">
                  {task.slug} · cancelled {shortDate(task.updated_at)}
                </span>
              </span>
              <button
                type="button"
                className="button compact"
                onClick={() => {
                  onClose();
                  app.go({ name: "task", slug: task.slug });
                }}
              >
                History
              </button>
              <button type="button" className="button compact" onClick={() => app.act(() => factory.remove(app.project, task.slug))}>
                Remove record
              </button>
            </li>
          ))}
        </ul>
      )}
    </Dialog>
  );
}
