import type { ProjectBoard, SchedulerStatus } from "../api/factory";
import { countsText, type BoardCounts } from "./board-sections";
import { TopBarLinks } from "./TopBarLinks";

interface Props {
  projects: ProjectBoard[];
  project: ProjectBoard;
  counts: BoardCounts;
  scheduler: SchedulerStatus | null;
  onProject(name: string): void;
}

/** The counts on the left; the project menu, Archive, Settings and New task on the right. */
export function TopBar({ projects, project, counts, scheduler, onProject }: Props) {
  const [lead, rest] = countsText(counts);
  return (
    <header className="topbar">
      <p className="counts">
        <strong>{lead}</strong>
        <span className="muted">· {rest}</span>
      </p>
      <span className="grow" />
      <TopBarLinks projects={projects} current={project.name} scheduler={scheduler} onProject={onProject} />
    </header>
  );
}
