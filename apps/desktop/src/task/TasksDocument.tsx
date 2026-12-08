import type { PlanFile, Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { openInEditor, planFilePath } from "../app/open-outside";
import { messageOf } from "../shared/error-message";
import { taskChecklist } from "./task-checklist";

/** The plan's task list: how far it is, and its checklist by section. */
export function TasksDocument({ task, file }: { task: Task; file: PlanFile | undefined }) {
  const app = useApp();
  if (!file) {
    return null;
  }
  const groups = taskChecklist(file.markdown);
  const items = groups.flatMap((group) => group.items);
  return (
    <>
      <div className="document-head">
        <h2>Tasks</h2>
        <span className="small muted mono">tasks.md</span>
        <span className="grow" />
        <button
          type="button"
          className="button compact"
          onClick={() => void openInEditor(planFilePath(task.worktree, task.plan, file.path)).catch((error) => app.notify(messageOf(error)))}
        >
          Open in VS Code
        </button>
      </div>
      <progress className="task-progress" aria-label="Tasks done" max={items.length} value={items.filter((item) => item.done).length} />
      {groups.map((group, index) => (
        <section key={index} className="field" aria-label={group.heading ?? "Tasks"}>
          {group.heading !== undefined && <h3 className="label">{group.heading}</h3>}
          <ul className="checklist">
            {group.items.map((item, position) => (
              <li key={position} className={item.done ? "done" : undefined}>
                <label>
                  <input type="checkbox" checked={item.done} disabled readOnly /> {item.text}
                </label>
              </li>
            ))}
          </ul>
        </section>
      ))}
    </>
  );
}
