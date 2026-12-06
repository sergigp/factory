import type { ProjectBoard, Readiness, SchedulerStatus, Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { factory } from "../api/current-factory";
import { openInEditor } from "../app/open-outside";
import { messageOf } from "../app/useBoard";
import { count, isWaitingOnYou, needOf, taskHeading, waitingSentence } from "./task-text";

interface Props {
  tasks: Task[];
  /** The project the tasks are in. */
  project: string;
  /** The readiness of the project the tasks are in. */
  readiness: Readiness;
  /** What the scheduler does, or null when it is not known. */
  scheduler: SchedulerStatus | null;
  /** Other projects with something waiting, so nothing is missed from here. */
  elsewhere: ProjectBoard[];
  onProject(name: string): void;
}

/** What stopped for the human in this project, each with its next move. */
export function WaitingStrip({ tasks, project, readiness, scheduler, elsewhere, onProject }: Props) {
  const waiting = tasks.filter((task) => isWaitingOnYou(task, scheduler, project));
  const others = elsewhere
    .map((other) => ({ name: other.name, waiting: other.tasks.filter((task) => isWaitingOnYou(task, scheduler, other.name)).length }))
    .filter((project) => project.waiting > 0);

  if (waiting.length === 0 && others.length === 0) return null;

  return (
    <section className={`strip${waiting.length === 0 ? " strip-empty" : ""}`} aria-label="Waiting on you">
      <div className="strip-head">
        {waiting.length > 0 && <h2>Waiting on you · {waiting.length}</h2>}
        <span className="grow" />
        {others.map((project) => (
          <button key={project.name} type="button" className="pill" onClick={() => onProject(project.name)}>
            {project.waiting} waiting in {project.name}
          </button>
        ))}
      </div>
      {waiting.length > 0 && (
        <div className="strip-cards">
          {waiting.map((task) => (
            <WaitingCard key={task.slug} task={task} readiness={readiness} />
          ))}
        </div>
      )}
    </section>
  );
}

function WaitingCard({ task, readiness }: { task: Task; readiness: Readiness }) {
  const app = useApp();
  const need = needOf(task, readiness);
  const open = () => app.go({ name: "task", slug: task.slug });
  const openWorktree = (worktree: string) => openInEditor(worktree).catch((error) => app.notify(messageOf(error)));

  return (
    <article className="strip-card">
      <button type="button" className="card-title" title={task.description} onClick={open}>
        {taskHeading(task)}
      </button>
      <p>{waitingSentence(task, readiness)}</p>
      {need === "blocked" && task.failed_checks && <p className="muted">Failed check: {task.failed_checks}.</p>}
      <div className="actions">
        {need === "plan" && (
          <button type="button" className="button primary" onClick={open}>
            Review plan
          </button>
        )}
        {need === "approve" && (
          <button type="button" className="button primary" onClick={open}>
            Review pull request
          </button>
        )}
        {need === "questions" && (
          <button type="button" className="button primary" onClick={open}>
            Answer {count(task.open_questions, "question")}
          </button>
        )}
        {need === "agent-idle" && (
          <button type="button" className="button primary" onClick={() => app.act(() => factory.run(app.project, task.slug))}>
            Start agent
          </button>
        )}
        {(need === "findings" || need === "plan-gap") && (
          <button type="button" className="button primary" onClick={open}>
            Decide
          </button>
        )}
        {need === "blocked" && (
          <>
            <button type="button" className="button primary" onClick={open}>
              See what failed
            </button>
            {task.worktree && (
              <button type="button" className="button" onClick={() => openWorktree(task.worktree ?? "")}>
                Open worktree
              </button>
            )}
          </>
        )}
      </div>
    </article>
  );
}
