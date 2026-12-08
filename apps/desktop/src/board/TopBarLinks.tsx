import type { ProjectBoard, SchedulerStatus } from "../api/factory";
import { useApp } from "../app/app-context";
import { NewTaskButton } from "./NewTaskButton";
import { ProjectMenu } from "./ProjectMenu";
import { TextLink } from "../ui/TextLink";

/** The project menu, Archive, Settings and New task: the right of the Archive's top bar. */
export function TopBarLinks({ projects, current, scheduler, onProject }: { projects: ProjectBoard[]; current: string; scheduler: SchedulerStatus | undefined; onProject: (name: string) => void }) {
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
      <NewTaskButton />
    </>
  );
}
