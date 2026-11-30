import type { ProjectBoard } from "../api/board";

/** What the main area shows: the waiting list, or one project's board. */
export type Selection = { kind: "waiting" } | { kind: "project"; name: string };

function inFlight(project: ProjectBoard): number {
  return project.tasks.filter((task) => task.waits_on !== "nobody").length;
}

export function Sidebar({
  projects,
  waitingCount,
  selection,
  onSelect,
}: {
  projects: ProjectBoard[];
  waitingCount: number;
  selection: Selection;
  onSelect: (selection: Selection) => void;
}) {
  return (
    <nav className="sidebar">
      <p className="sidebar-title">Factory</p>
      <button
        className={`nav-item ${selection.kind === "waiting" ? "selected" : ""}`}
        onClick={() => onSelect({ kind: "waiting" })}
      >
        <span>Waiting on you</span>
        {waitingCount > 0 && <span className="count count-waiting">{waitingCount}</span>}
      </button>
      <p className="sidebar-section">Projects</p>
      {projects.length === 0 && (
        <p className="sidebar-hint">
          None yet. Run <code>factory init</code> in a repository.
        </p>
      )}
      {projects.map((project) => (
        <button
          key={project.name}
          className={`nav-item ${
            selection.kind === "project" && selection.name === project.name ? "selected" : ""
          }`}
          onClick={() => onSelect({ kind: "project", name: project.name })}
        >
          <span>{project.name}</span>
          <span className="count">{inFlight(project)}</span>
        </button>
      ))}
    </nav>
  );
}
