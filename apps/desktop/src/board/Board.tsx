import { PHASES, type Phase, type ProjectBoard, type Readiness, type SchedulerStatus, type Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { useScheduler } from "../app/useBoard";
import { EmptyProject } from "./EmptyProject";
import { ProjectMenu } from "./ProjectMenu";
import { ProjectNotReady } from "./ProjectNotReady";
import { TaskCard } from "./TaskCard";
import { inProgressSummary, phaseLabel, queueEntry } from "./task-text";
import { WaitingStrip } from "./WaitingStrip";

interface Props {
  projects: ProjectBoard[];
  project: ProjectBoard;
  onProject(name: string): void;
}

/** A project's tasks: what waits on the human on top, every phase below. */
export function Board({ projects, project, onProject }: Props) {
  const app = useApp();
  const scheduler = useScheduler();
  const status = scheduler.status === "loaded" ? scheduler.value : null;
  const tasks = project.tasks.filter((task) => task.phase !== "cancelled");
  const cancelled = project.tasks.length - tasks.length;

  return (
    <div className="screen">
      <header className="topbar">
        {tasks.length > 0 && <span className="muted">{inProgressSummary(tasks)}</span>}
        {cancelled > 0 && (
          <button type="button" className="link muted" onClick={() => app.show({ name: "cancelled" })}>
            {cancelled} cancelled
          </button>
        )}
        <span className="grow" />
        <ProjectMenu projects={projects} current={project.name} scheduler={status} onSelect={onProject} />
        <button type="button" className="link muted" onClick={() => app.show({ name: "settings" })}>
          Settings
        </button>
        <button type="button" className="button primary" onClick={() => app.show({ name: "new-task" })}>
          <svg aria-hidden="true" width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" strokeWidth="1.8">
            <path d="M5 1v8M1 5h8" />
          </svg>
          New task
        </button>
      </header>
      {project.error && <p className="notice danger">Could not read this project: {project.error}</p>}
      <ProjectNotReady readiness={project.readiness} />
      {tasks.length === 0 ? (
        <EmptyProject project={project.name} />
      ) : (
        <>
          <WaitingStrip
            tasks={tasks}
            project={project.name}
            readiness={project.readiness}
            scheduler={status}
            elsewhere={projects.filter((other) => other.name !== project.name)}
            onProject={onProject}
          />
          <main className="columns">
            {PHASES.map((phase) => (
              <PhaseColumn
                key={phase}
                label={phaseLabel(phase)}
                tasks={project.tasks.filter((task) => inColumn(task, phase))}
                readiness={project.readiness}
                project={project.name}
                scheduler={status}
              />
            ))}
          </main>
        </>
      )}
    </div>
  );
}

/** Whether the task's card goes in the column of `phase`: a cancelled task
 * is with the closed ones, the factory being done with both. */
function inColumn(task: Task, phase: Phase): boolean {
  return task.phase === phase || (phase === "closed" && task.phase === "cancelled");
}

/** A phase with tasks is a column; an empty one folds into a rail, so the
 * few tasks in flight get the width. */
function PhaseColumn({
  label,
  tasks,
  readiness,
  project,
  scheduler,
}: {
  label: string;
  tasks: Task[];
  readiness: Readiness;
  project: string;
  scheduler: SchedulerStatus | null;
}) {
  return (
    <section className={`column${tasks.length === 0 ? " folded" : ""}`} aria-label={tasks.length === 0 ? `${label}, no tasks` : label}>
      <h2>
        {label} · {tasks.length}
      </h2>
      {[...tasks]
        .sort((a, b) => b.updated_at.localeCompare(a.updated_at))
        .map((task) => (
          <TaskCard key={task.slug} task={task} readiness={readiness} queued={queueEntry(scheduler, project, task.slug)} />
        ))}
    </section>
  );
}
