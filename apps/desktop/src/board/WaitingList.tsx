import type { ProjectBoard, Task } from "../api/board";
import { phaseLabel, waitingReason } from "./text";

export interface WaitingTask {
  project: string;
  task: Task;
}

export function waitingTasks(projects: ProjectBoard[]): WaitingTask[] {
  return projects.flatMap((project) =>
    project.tasks
      .filter((task) => task.waits_on === "human")
      .map((task) => ({ project: project.name, task })),
  );
}

export function WaitingList({ waiting }: { waiting: WaitingTask[] }) {
  return (
    <section className="view">
      <header className="view-header">
        <h1>Waiting on you</h1>
        <p className="path">Tasks whose next move is yours, in every project.</p>
      </header>
      {waiting.length === 0 ? (
        <p className="empty">Nothing is waiting on you.</p>
      ) : (
        <ul className="waiting">
          {waiting.map(({ project, task }) => (
            <li key={`${project}/${task.slug}`} className="waiting-item">
              <div className="waiting-main">
                <p className="card-description">{task.description}</p>
                <p className="waiting-reason">{waitingReason(task)}</p>
                {task.next_steps.map((step) => (
                  <code key={step} className="step">
                    {step}
                  </code>
                ))}
              </div>
              <div className="waiting-side">
                <span className="project-tag">{project}</span>
                <span className="phase-tag">{phaseLabel(task.phase)}</span>
              </div>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
