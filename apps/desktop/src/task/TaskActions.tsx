import type { ReactNode } from "react";
import type { Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { useFactory } from "../app/factory-context";
import { OpenWorktree } from "./OpenWorktree";
import { taskActions, type TaskAction } from "./task-actions";

/** The Actions block at the bottom of the side; nothing when `taskActions` is empty. */
export function TaskActions({ task }: { task: Task }) {
  const app = useApp();
  const factory = useFactory();
  const offered = taskActions(task);
  if (offered.length === 0) {
    return null;
  }
  const remove = async () => {
    if (await app.act(() => factory.remove(app.project, task.slug))) {
      app.go({ name: "board" });
    }
  };
  const buttons: Record<TaskAction, ReactNode> = {
    "open-in-vs-code": <OpenWorktree key="open" task={task} label="Open in VS Code" className="button action" />,
    cancel: (
      <button key="cancel" type="button" className="button action destructive" onClick={() => app.show({ name: "cancel", slug: task.slug })}>
        Cancel task
      </button>
    ),
    delete: (
      <button key="delete" type="button" className="button action destructive" onClick={() => void remove()}>
        Delete task
      </button>
    ),
  };
  return (
    <section className="field aside-actions" aria-label="Actions">
      <h2 className="label">Actions</h2>
      <div className="action-grid">{offered.map((action) => buttons[action])}</div>
    </section>
  );
}
