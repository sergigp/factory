import type { ProjectBoard, SchedulerStatus } from "../api/factory";
import { useApp } from "../app/app-context";
import { BoardTabs } from "./BoardTabs";
import { NewTaskButton } from "./NewTaskButton";
import { ProjectMenu } from "./ProjectMenu";

interface Props {
  projects: ProjectBoard[];
  project: ProjectBoard;
  needYou: number;
  scheduler: SchedulerStatus | undefined;
  /** The screen on show: its tab is the current one. */
  screen: "board" | "archive";
  onProject: (name: string) => void;
}

/** The project menu and the screen tabs on the left; Settings and New task on the right. */
export function TopBar({ projects, project, needYou, scheduler, screen, onProject }: Props) {
  const app = useApp();
  return (
    <header className="topbar board-topbar">
      <ProjectMenu projects={projects} current={project.name} scheduler={scheduler} onSelect={onProject} />
      <span className="topbar-divider" aria-hidden="true" />
      <BoardTabs needYou={needYou} current={screen} />
      <span className="grow" />
      <button type="button" className="button icon" aria-label="Settings" onClick={() => app.show({ name: "settings" })}>
        ⚙
      </button>
      <NewTaskButton />
    </header>
  );
}
