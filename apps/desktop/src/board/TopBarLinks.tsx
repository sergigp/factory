import type { ProjectBoard, SchedulerStatus } from "../api/factory";
import { useApp } from "../app/app-context";
import { ProjectMenu } from "./ProjectMenu";
import { TextLink } from "../ui/TextLink";

/** The project menu, Archive, Settings and New task: the right of every top bar. */
export function TopBarLinks({ projects, current, scheduler, onProject }: { projects: ProjectBoard[]; current: string; scheduler: SchedulerStatus | null; onProject(name: string): void }) {
  const app = useApp();
  return (
    <>
      <ProjectMenu projects={projects} current={current} scheduler={scheduler} onSelect={onProject} />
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
    </>
  );
}
