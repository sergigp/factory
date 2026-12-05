import { PHASES, type ClaudeUsage, type Phase, type ProjectBoard, type Readiness, type SchedulerStatus, type Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { useNow } from "../app/time";
import { useScheduler } from "../app/useBoard";
import { EmptyProject } from "./EmptyProject";
import { ProjectMenu } from "./ProjectMenu";
import { ProjectNotReady } from "./ProjectNotReady";
import { TaskCard } from "./TaskCard";
import { agentsAtWork, claudeUsageText, inProgressSummary, phaseLabel, queueEntry, queueLabel } from "./task-text";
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
  const { tasks } = project;

  return (
    <div className="screen">
      <header className="topbar">
        {tasks.length > 0 && <span className="muted">{inProgressSummary(tasks)}</span>}
        <AgentsAtWork projects={projects} current={project.name} />
        <span className="grow" />
        <ClaudeUsageLabel usage={status?.claude_usage} />
        <button type="button" className="button" onClick={() => app.show({ name: "queue" })}>
          {queueLabel(status)}
        </button>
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
                tasks={tasks.filter((task) => inColumn(task, phase))}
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

/** Each agent at work now, across every project, or "No agent at work". */
function AgentsAtWork({ projects, current }: { projects: ProjectBoard[]; current: string }) {
  const now = useNow();
  const agents = agentsAtWork(projects, current, now);
  return (
    <ul className="agents-at-work muted" aria-label="Agents at work">
      {agents.length === 0 ? <li>No agent at work</li> : agents.map((agent) => <li key={agent}>{agent}</li>)}
    </ul>
  );
}

/** "Claude usage: <n>% · resets <time>" while known and not reset; nothing otherwise. */
function ClaudeUsageLabel({ usage }: { usage: ClaudeUsage | null | undefined }) {
  const text = claudeUsageText(usage, useNow());
  return text === undefined ? null : <span className="muted">{text}</span>;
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
