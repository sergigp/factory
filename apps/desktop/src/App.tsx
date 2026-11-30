import { useState } from "react";
import { ProjectBoard } from "./board/ProjectBoard";
import { Sidebar, type Selection } from "./board/Sidebar";
import { useBoard } from "./board/useBoard";
import { WaitingList, waitingTasks } from "./board/WaitingList";
import "./App.css";

function App() {
  const state = useBoard();
  const [selection, setSelection] = useState<Selection>({ kind: "waiting" });

  if (state.status === "loading") {
    return <p className="status">Loading…</p>;
  }
  if (state.status === "failed") {
    return <p className="status error">Could not load the board: {state.message}</p>;
  }

  const { phases, projects } = state.board;
  const waiting = waitingTasks(projects);
  const project =
    selection.kind === "project"
      ? projects.find((candidate) => candidate.name === selection.name)
      : undefined;

  return (
    <div className="app">
      <Sidebar
        projects={projects}
        waitingCount={waiting.length}
        selection={selection}
        onSelect={setSelection}
      />
      <main className="main">
        {project ? (
          <ProjectBoard project={project} phases={phases} />
        ) : (
          <WaitingList waiting={waiting} />
        )}
      </main>
    </div>
  );
}

export default App;
