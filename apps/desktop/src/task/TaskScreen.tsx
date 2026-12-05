import { useState } from "react";
import { type ProjectBoard, type Readiness, type SchedulerStatus, type Task, type TaskDetail } from "../api/factory";
import { useApp } from "../app/app-context";
import { useNow } from "../app/time";
import { useScheduler, useTaskDetail } from "../app/useBoard";
import { isWaitingOnYou, needOf, nextWaiting, queueEntry, statusOf, taskHeading, type Need, type QueueEntry } from "../board/task-text";
import { activityItems, type ActivityItem } from "./activity";
import { ActivityList } from "./ActivityList";
import { ChecksPanel } from "./ChecksPanel";
import { FindingsPanel, FindingsTable } from "./FindingsPanel";
import { LogsTab } from "./LogsTab";
import { PlanGapPanel } from "./PlanGapPanel";
import { PlanViewer } from "./PlanViewer";
import { QuestionsPanel } from "./QuestionsPanel";
import { QuestionsTab } from "./QuestionsTab";
import { TaskAside } from "./TaskAside";
import { openingTab, tabAfterUpdate, tabLabel, tabName, tabsOf, type TaskTab } from "./task-tabs";
import { TaskTabs, tabIds } from "./TaskTabs";

/** How many of the latest activity items the Overview lists. */
const OVERVIEW_ACTIVITY = 5;

interface Props {
  slug: string;
  /** The task's project: its tasks, to walk through the ones that wait on
   * the human, and its readiness. */
  project: ProjectBoard;
}

/** One task: its views in the middle (what it needs, its plan, its
 * questions, its activity, its logs), the task itself on the side. */
export function TaskScreen({ slug, project }: Props) {
  const app = useApp();
  const detail = useTaskDetail(app.project, slug);
  const { readiness } = project;
  const scheduler = useScheduler();
  const status: SchedulerStatus | null = scheduler.status === "loaded" ? scheduler.value : null;
  const queued = queueEntry(status, app.project, slug);
  const waiting = project.tasks.filter((task) => isWaitingOnYou(task, status, app.project));
  const position = waiting.findIndex((task) => task.slug === slug);
  const next = nextWaiting(waiting, slug);
  const toBoard = () => app.go({ name: "board" });
  /** After a move here the human is back on the board, where they see it
   * land. "Next waiting" is the way to go through what waits without the board. */
  const onDone = toBoard;

  return (
    <div className="screen">
      <header className="topbar">
        <button type="button" className="button" onClick={toBoard}>
          <svg aria-hidden="true" width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" strokeWidth="1.6">
            <path d="M6.5 2l-3 3 3 3" />
          </svg>
          Board
        </button>
        <span className="muted">{app.project}</span>
        {detail.status === "loaded" && <TaskTitle task={detail.value.task} />}
        <span className="grow" />
        {position >= 0 && (
          <span className="muted">
            {position + 1} of {waiting.length} waiting on you
          </span>
        )}
        {next && (
          <button type="button" className="button" onClick={() => app.go({ name: "task", slug: next.slug })}>
            Next waiting
          </button>
        )}
      </header>
      {detail.status === "loading" && <p className="pad muted">Loading…</p>}
      {detail.status === "failed" && (
        <div className="pad">
          <p className="notice danger">{detail.message}</p>
        </div>
      )}
      {detail.status === "loaded" && <TaskViews key={slug} slug={slug} detail={detail.value} readiness={readiness} queued={queued} onDone={onDone} />}
    </div>
  );
}

function TaskTitle({ task }: { task: Task }) {
  return (
    <span className="title" title={task.description}>
      {taskHeading(task)}
    </span>
  );
}

/** What the tabs show: the tab selected, and the need and tabs it was chosen for. */
interface Shown {
  readonly tab: TaskTab;
  readonly need: Need;
  readonly tabs: readonly TaskTab[];
}

/** The tabs of a task and the side. The tab selected is kept while the task
 * is read again, and the plan file chosen while the tabs and the need change. */
function TaskViews({
  slug,
  detail,
  readiness,
  queued,
  onDone,
}: {
  slug: string;
  detail: TaskDetail;
  readiness: Readiness;
  queued: QueueEntry | null;
  onDone(): void;
}) {
  const app = useApp();
  const need = needOf(detail.task, readiness, queued);
  const activity = activityItems(detail);
  const tabs = tabsOf(detail, activity);
  const [shown, setShown] = useState<Shown>(() => ({ tab: openingTab(need, tabs), need, tabs }));
  const [planFile, setPlanFile] = useState<string | undefined>(undefined);
  if (shown.need !== need || shown.tabs.join() !== tabs.join()) {
    setShown({ tab: tabAfterUpdate(shown.tab, shown.need, need, tabs), need, tabs });
  }
  const selected = shown.tab;
  const select = (tab: TaskTab) => setShown({ tab, need, tabs });
  const openLog = (log: string) => {
    select("logs");
    app.show({ name: "log", slug, log });
  };

  return (
    <div className="split">
      <main className="split-main">
        <TaskTabs tabs={tabs} selected={selected} label={(tab) => tabLabel(tab, detail.questions)} onSelect={select} />
        <div role="tabpanel" id={tabIds(selected).panel} aria-label={tabName(selected)}>
          {selected === "overview" && (
            <Overview key={`${slug}-${need}`} detail={detail} readiness={readiness} queued={queued} need={need} activity={activity} onOpenLog={openLog} onDone={onDone} />
          )}
          {selected === "plan" && <PlanViewer task={detail.task} files={detail.plan_files} chosen={planFile} onChoose={setPlanFile} />}
          {selected === "questions" && <QuestionsTab questions={detail.questions} />}
          {selected === "activity" && (
            <div className="form">
              <ActivityList items={activity} onOpenLog={openLog} />
            </div>
          )}
          {selected === "logs" && <LogsTab task={detail.task} />}
        </div>
      </main>
      <TaskAside detail={detail} readiness={readiness} queued={queued} activity={activity} onSeeActivity={() => select("activity")} onDone={onDone} />
    </div>
  );
}

/** What the task needs from the human now; for a task that needs no form, where it stands. */
function Overview({
  detail,
  readiness,
  queued,
  need,
  activity,
  onOpenLog,
  onDone,
}: {
  detail: TaskDetail;
  readiness: Readiness;
  queued: QueueEntry | null;
  need: Need;
  activity: readonly ActivityItem[];
  onOpenLog(log: string): void;
  onDone(): void;
}) {
  const now = useNow();
  const { task } = detail;
  switch (need) {
    case "questions":
      return <QuestionsPanel task={task} questions={detail.questions} onDone={onDone} />;
    case "findings":
      return <FindingsPanel task={task} findings={detail.findings} onDone={onDone} />;
    case "plan-gap":
      return <PlanGapPanel task={task} onDone={onDone} />;
    case "blocked":
      return <ChecksPanel task={task} onDone={onDone} />;
    default:
      return (
        <div className="form">
          <p className="standing">{statusOf(task, readiness, now, queued).text}</p>
          {activity.length > 0 && (
            <section className="field" aria-label="Latest activity">
              <ActivityList items={activity} limit={OVERVIEW_ACTIVITY} onOpenLog={onOpenLog} />
            </section>
          )}
          <FindingsTable findings={detail.findings} title="Findings of verification" />
        </div>
      );
  }
}
