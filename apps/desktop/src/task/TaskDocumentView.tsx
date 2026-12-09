import type { ActivityEntry, TaskDetail, TimelineEntry } from "../api/factory";
import { useApp } from "../app/app-context";
import type { Loaded } from "../app/loaded";
import type { Autosave } from "../app/use-autosave";
import { ActivityFeed } from "../board/ActivityFeed";
import { ChangesDocument } from "./ChangesDocument";
import { ChecksDocument } from "./ChecksDocument";
import { FindingsList } from "./FindingsPanel";
import { PlanDocument } from "./PlanDocument";
import { planFileName } from "../api/plan-files";
import { QuestionsDocument } from "./QuestionsDocument";
import { RouteDocument } from "./RouteDocument";
import { RequestDocument } from "./RequestDocument";
import { SessionsDocument } from "./SessionsDocument";
import { specFiles, type TaskDocument } from "./task-documents";
import { feedTitle } from "./task-feed";
import { TasksDocument } from "./TasksDocument";
import { UsageSection } from "./UsageSection";

const LABELS: Record<TaskDocument, string> = {
  request: "Your request",
  proposal: "Proposal",
  design: "Design",
  specs: "Specs",
  tasks: "Tasks",
  questions: "Questions",
  findings: "Findings",
  route: "Route",
  checks: "Checks",
  changes: "Changes",
  usage: "Cost and tokens",
  sessions: "Sessions and logs",
  activity: "Activity",
};

/** The selected document's card. */
export function TaskDocumentView({
  document,
  detail,
  feed,
  timeline,
  request,
  specFile,
  onChooseSpecFile,
}: {
  document: TaskDocument;
  detail: TaskDetail;
  /** The task's activity, newest first. */
  feed: readonly ActivityEntry[];
  timeline: Loaded<TimelineEntry[]>;
  request: Autosave | undefined;
  specFile: string | undefined;
  onChooseSpecFile: (path: string) => void;
}) {
  const app = useApp();
  const { task, plan_files: files, plan_source: source } = detail;
  const named = (name: string) => files.filter((file) => planFileName(file.path, task.plan) === name);
  const body = () => {
    switch (document) {
      case "request":
        return <RequestDocument detail={detail} request={request} />;
      case "proposal":
        return <PlanDocument task={task} source={source} files={named("proposal.md")} />;
      case "design":
        return <PlanDocument task={task} source={source} files={named("design.md")} />;
      case "specs":
        return <PlanDocument task={task} source={source} files={specFiles(files, task.plan)} chosen={specFile} onChoose={onChooseSpecFile} />;
      case "tasks":
        return <TasksDocument task={task} source={source} file={named("tasks.md")[0]} />;
      case "questions":
        return <QuestionsDocument questions={detail.questions} />;
      case "findings":
        return <FindingsList findings={detail.findings} title="Findings of verification" />;
      case "route":
        return <RouteDocument task={task} />;
      case "checks":
        return <ChecksDocument task={task} timeline={timeline} />;
      case "changes":
        return <ChangesDocument task={task} />;
      case "usage":
        return <UsageSection sessions={detail.sessions} />;
      case "sessions":
        return <SessionsDocument task={task} timeline={timeline} />;
      case "activity":
        return (
          <>
            <h2>Activity</h2>
            <ActivityFeed
              entries={feed}
              titleOf={feedTitle}
              onOpen={({ entry }) => (entry.kind === "session" ? () => app.show({ name: "log", slug: task.slug, log: entry.log }) : undefined)}
            />
          </>
        );
    }
  };
  return (
    <article className="card task-document" aria-label={LABELS[document]}>
      {body()}
    </article>
  );
}
