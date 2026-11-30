import { useEffect, useState } from "react";
import { listProjects, type Project } from "../api/projects";

type State =
  | { status: "loading" }
  | { status: "failed"; message: string }
  | { status: "loaded"; projects: Project[] };

export function ProjectList() {
  const [state, setState] = useState<State>({ status: "loading" });

  useEffect(() => {
    listProjects()
      .then((projects) => setState({ status: "loaded", projects }))
      .catch((error) => setState({ status: "failed", message: String(error) }));
  }, []);

  if (state.status === "loading") {
    return <p className="hint">Loading projects…</p>;
  }
  if (state.status === "failed") {
    return <p className="error">Could not list the projects: {state.message}</p>;
  }
  if (state.projects.length === 0) {
    return (
      <p className="hint">
        No projects yet. Run <code>factory init</code> in a repository to add
        one.
      </p>
    );
  }
  return (
    <ul className="projects">
      {state.projects.map((project) => (
        <li key={project.name} className="project">
          <span className="project-name">{project.name}</span>
          <span className="project-path">{project.repository}</span>
        </li>
      ))}
    </ul>
  );
}
