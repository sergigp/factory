import { PHASES, type Phase } from "../api/factory";
import { useApp } from "../app/app-context";
import { phaseLabel, type Tone } from "./task-text";

const WHO: Record<(typeof PHASES)[number], { text: string; tone: Tone }> = {
  backlog: { text: "You", tone: "human" },
  planning: { text: "Agent, asks you", tone: "agent" },
  "ready-to-build": { text: "You approve", tone: "human" },
  building: { text: "Agent", tone: "agent" },
  verification: { text: "Agent", tone: "agent" },
  publishing: { text: "Agent", tone: "agent" },
  review: { text: "The factory watches; you approve when it needs a person", tone: "neutral" },
  revise: { text: "Agent", tone: "agent" },
  merging: { text: "The factory", tone: "neutral" },
  closed: { text: "Done", tone: "neutral" },
};

/** A project with no tasks: how to start, and what happens next. */
export function EmptyProject({ project }: { project: string }) {
  const app = useApp();
  return (
    <div className="empty">
      <h1>No tasks in {project} yet</h1>
      <p className="muted">
        Describe what you want. An agent plans it, you approve the plan, and the factory takes it to an open pull request.
      </p>
      <button type="button" className="button primary large" onClick={() => app.show({ name: "new-task" })}>
        Add the first task
      </button>
      <ol className="who">
        {PHASES.map((phase: Phase) => (
          <li key={phase} className={`who-step soft-${WHO[phase as (typeof PHASES)[number]].tone}`}>
            <span className="strong">{phaseLabel(phase)}</span>
            <span className={`tone-${WHO[phase as (typeof PHASES)[number]].tone}`}>{WHO[phase as (typeof PHASES)[number]].text}</span>
          </li>
        ))}
      </ol>
    </div>
  );
}
