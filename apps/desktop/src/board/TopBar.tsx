import type { ProjectBoard, SchedulerStatus } from "../api/factory";
import { TopBarLinks } from "./TopBarLinks";

interface Props {
  projects: ProjectBoard[];
  project: ProjectBoard;
  needYou: number;
  scheduler: SchedulerStatus | null;
  onProject(name: string): void;
}

/** The project menu, Archive, Settings and New task. */
export function TopBar({ projects, project, needYou, scheduler, onProject }: Props) {
  return (
    <header className="topbar">
      <span className="grow" />
      <TopBarLinks projects={projects} current={project.name} scheduler={scheduler} onProject={onProject} />
    </header>
  );
}
