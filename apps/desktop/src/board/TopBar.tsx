import type { ClaudeUsage, ProjectBoard, SchedulerStatus } from "../api/factory";
import { useApp } from "../app/app-context";
import { useNow } from "../app/time";
import { countsText, type BoardCounts } from "./board-sections";
import { ProjectMenu } from "./ProjectMenu";
import { agentsAtWork, claudeUsageText } from "./task-text";

interface Props {
  projects: ProjectBoard[];
  project: ProjectBoard;
  counts: BoardCounts;
  scheduler: SchedulerStatus | null;
  onProject(name: string): void;
}

/** The counts and the agents at work on the left; the project menu, Settings and New task on the right. */
export function TopBar({ projects, project, counts, scheduler, onProject }: Props) {
  const app = useApp();
  const [lead, rest] = countsText(counts);
  return (
    <header className="topbar">
      <p className="counts">
        <strong>{lead}</strong>
        <span className="muted">· {rest}</span>
      </p>
      <AgentsAtWork projects={projects} current={project.name} />
      <ClaudeUsageLabel usage={scheduler?.claude_usage} />
      <span className="grow" />
      <ProjectMenu projects={projects} current={project.name} scheduler={scheduler} onSelect={onProject} />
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
