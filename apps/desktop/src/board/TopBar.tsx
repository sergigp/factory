import type { ProjectBoard, SchedulerStatus } from "../api/factory";
import { useApp } from "../app/app-context";
import { countsText, type BoardCounts } from "./board-sections";
import { ProjectMenu } from "./ProjectMenu";
import { TextLink } from "../ui/TextLink";

interface Props {
  projects: ProjectBoard[];
  project: ProjectBoard;
  counts: BoardCounts;
  scheduler: SchedulerStatus | null;
  onProject(name: string): void;
}

/** The counts on the left; the project menu, Archive, Settings and New task on the right. */
export function TopBar({ projects, project, counts, scheduler, onProject }: Props) {
  const app = useApp();
  const [lead, rest] = countsText(counts);
  return (
    <header className="topbar">
      <p className="counts">
        <strong>{lead}</strong>
        <span className="muted">· {rest}</span>
      </p>
      <span className="grow" />
      <ProjectMenu projects={projects} current={project.name} scheduler={scheduler} onSelect={onProject} />
      <TextLink onClick={() => app.go({ name: "archive" })}>
        Archive
      </TextLink>
      <TextLink onClick={() => app.show({ name: "settings" })}>
        Settings
      </TextLink>
      <button type="button" className="button primary" onClick={() => app.show({ name: "new-task" })}>
        <svg aria-hidden="true" width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" strokeWidth="1.8">
          <path d="M5 1v8M1 5h8" />
        </svg>
        New task
      </button>
    </header>
  );
}
