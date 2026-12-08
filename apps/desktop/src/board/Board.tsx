import type { ProjectBoard } from "../api/factory";
import { useNow } from "../app/time";
import { useScheduler } from "../app/use-scheduler";
import { ActivityColumn } from "./ActivityColumn";
import { ClaudeUsageWidget } from "./ClaudeUsageWidget";
import { boardSections, waitingElsewhere } from "./board-sections";
import { DoneRecentlySection } from "./DoneRecentlySection";
import { EmptyProject } from "./EmptyProject";
import { NeedsYouSection } from "./NeedsYouSection";
import { NotStartedSection } from "./NotStartedSection";
import { OtherSection } from "./OtherSection";
import { ProjectNotReady } from "./ProjectNotReady";
import { PullRequestsSection } from "./PullRequestsSection";
import { QueueSection } from "./QueueSection";
import { RunningSection } from "./RunningSection";
import { TopBar } from "./TopBar";

interface Props {
  projects: ProjectBoard[];
  project: ProjectBoard;
  onProject: (name: string) => void;
}

/** A project's tasks in sections by what they need, and its activity beside them. */
export function Board({ projects, project, onProject }: Props) {
  const scheduler = useScheduler();
  const now = useNow();
  const status = scheduler.status === "loaded" ? scheduler.value : undefined;
  const { tasks } = project;
  const sections = boardSections(tasks, project.name, status, now);

  return (
    <div className="screen">
      <TopBar projects={projects} project={project} needYou={sections.needsYou.length} scheduler={status} screen="board" onProject={onProject} />
      {project.error && <p className="notice danger">Could not read this project: {project.error}</p>}
      <ProjectNotReady readiness={project.readiness} />
      {tasks.length === 0 ? (
        <EmptyProject project={project.name} />
      ) : (
        <div className="board">
          <main className="board-sections">
            <NeedsYouSection
              tasks={sections.needsYou}
              readiness={project.readiness}
              elsewhere={waitingElsewhere(projects, project.name, status, now)}
              onProject={onProject}
            />
            <RunningSection tasks={sections.running} scheduler={status} />
            <PullRequestsSection tasks={sections.pullRequests} />
            <QueueSection rows={sections.queue} />
            <NotStartedSection tasks={sections.notStarted} readiness={project.readiness} />
            <OtherSection tasks={sections.other} />
            <DoneRecentlySection tasks={sections.doneRecently} />
          </main>
          <aside className="board-sidebar">
            <ClaudeUsageWidget scheduler={status} />
            <ActivityColumn project={project.name} />
          </aside>
        </div>
      )}
    </div>
  );
}
