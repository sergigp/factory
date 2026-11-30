import type { ProjectBoard as Project } from "../api/board";
import { TaskCard } from "./TaskCard";
import { phaseLabel } from "./text";

const CANCELLED = "cancelled";

export function ProjectBoard({
  project,
  phases,
}: {
  project: Project;
  phases: string[];
}) {
  const cancelled = project.tasks.filter((task) => task.phase === CANCELLED);

  return (
    <section className="view">
      <header className="view-header">
        <h1>{project.name}</h1>
        <p className="path">{project.repository}</p>
      </header>
      {project.error && (
        <p className="error">Could not read this project's tasks: {project.error}</p>
      )}
      <div className="columns">
        {phases
          .filter((phase) => phase !== CANCELLED)
          .map((phase) => {
            const tasks = project.tasks.filter((task) => task.phase === phase);
            return (
              <section key={phase} className="column">
                <header className="column-header">
                  <h2>{phaseLabel(phase)}</h2>
                  <span className="count">{tasks.length}</span>
                </header>
                <div className="column-cards">
                  {tasks.map((task) => (
                    <TaskCard key={task.slug} task={task} />
                  ))}
                </div>
              </section>
            );
          })}
      </div>
      {cancelled.length > 0 && (
        <section className="cancelled">
          <h2>Cancelled</h2>
          <ul>
            {cancelled.map((task) => (
              <li key={task.slug}>
                {task.description} <span className="card-slug">{task.slug}</span>
              </li>
            ))}
          </ul>
        </section>
      )}
    </section>
  );
}
