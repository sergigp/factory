import { ProjectList } from "./projects/ProjectList";
import "./App.css";

function App() {
  return (
    <main className="app">
      <header className="app-header">
        <h1>Factory</h1>
        <p className="hint">Projects</p>
      </header>
      <ProjectList />
    </main>
  );
}

export default App;
