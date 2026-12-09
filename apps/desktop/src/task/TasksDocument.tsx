import type { PlanFile, PlanSource, Task } from "../api/factory";
import { InlineCode } from "../ui/InlineCode";
import { PlanFileOpener } from "./PlanDocument";
import { planSourceLine } from "./plan-source";
import { taskChecklist } from "./task-checklist";

/** The plan's task list: how far it is, and its checklist by section. */
export function TasksDocument({ task, file, source }: { task: Task; file: PlanFile | undefined; source?: PlanSource }) {
  if (!file) {
    return null;
  }
  const groups = taskChecklist(file.markdown);
  const items = groups.flatMap((group) => group.items);
  const done = items.filter((item) => item.done).length;
  return (
    <>
      <div className="document-head">
        <h2>Tasks</h2>
        <span className="small muted">{`tasks.md · ${done} of ${items.length} done`}</span>
        <span className="grow" />
        <PlanFileOpener task={task} source={source} path={file.path} />
      </div>
      {source && <p className="small muted">{planSourceLine(source)}</p>}
      <progress className="task-progress" aria-label="Tasks done" max={items.length} value={done} />
      {groups.map((group, index) => (
        <section key={index} className="checklist-group" aria-label={group.heading ?? "Tasks"}>
          {group.heading !== undefined && <h3>{group.heading}</h3>}
          <ul className="checklist">
            {group.items.map((item, position) => (
              <li key={position} className={item.done ? "done" : undefined}>
                <span className="task-mark" role="img" aria-label={item.done ? "Done" : "Not done"}>
                  {item.done ? "✓" : ""}
                </span>
                <span>
                  <InlineCode text={item.text} />
                </span>
              </li>
            ))}
          </ul>
        </section>
      ))}
    </>
  );
}
