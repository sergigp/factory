import { useState } from "react";
import { type ProjectBoard, type Readiness, type SchedulerStatus, type Task, type TaskDetail } from "../api/factory";
import { useApp } from "../app/app-context";
import { useNow } from "../app/time";
import { useComments, useScheduler, useTaskDetail } from "../app/useBoard";
import { isWaitingOnYou, needOf, nextWaiting, numberedHeading, queueEntry, statusOf, type Need, type QueueEntry } from "../board/task-text";
import { activityItems, type ActivityItem } from "./activity";
import { ActivityList } from "./ActivityList";
import { ChecksPanel } from "./ChecksPanel";
import { CommentsPanel } from "./CommentsPanel";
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
  /** Where the back button goes: the board, or the Archive. */
  from?: "archive";
}

/** One task: its views in the middle (what it needs, its plan, its
 * questions, its activity, its logs), the task itself on the side. */
export function TaskScreen({ slug, project, from }: Props) {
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
  const back = () => app.go(from === "archive" ? { name: "archive" } : { name: "board" });
  /** After a move here the human is back on the board, where they see it
   * land. "Next waiting" is the way to go through what waits without the board. */
  const onDone = toBoard;
  /** The tab and the plan file chosen live here, not in TaskViews, so a failed read of the task does not reset them. */
  const [shown, setShown] = useState<Shown | null>(null);
  const [planFile, setPlanFile] = useState<string | undefined>(undefined);
  const views = detail.status === "loaded" ? viewsOf(detail.value, readiness, queued) : null;
  const current = views === null ? shown : shownAfterRead(shown, views);
  if (current !== shown) {
    setShown(current);
  }

  return (
    <div className="screen">
      <header className="topbar">
        <button type="button" className="button" onClick={back}>
          <svg aria-hidden="true" width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" strokeWidth="1.6">
            <path d="M6.5 2l-3 3 3 3" />
          </svg>
          {from === "archive" ? "Archive" : "Board"}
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
      {detail.status === "loaded" && views !== null && current !== null && (
        <TaskViews
          slug={slug}
          detail={detail.value}
          readiness={readiness}
          queued={queued}
          views={views}
          selected={current.tab}
          onSelect={(tab) => setShown({ tab, need: views.need, tabs: views.tabs })}
          planFile={planFile}
          onChoosePlanFile={setPlanFile}
          onDone={onDone}
        />
      )}
    </div>
  );
}

function TaskTitle({ task }: { task: Task }) {
  return (
    <span className="title" title={task.description}>
      {numberedHeading(task)}
    </span>
  );
}

/** What the tabs show: the tab selected, and the need and tabs it was chosen for. */
interface Shown {
  readonly tab: TaskTab;
  readonly need: Need;
  readonly tabs: readonly TaskTab[];
}

/** What a read of the task gives the tabs: its need, its activity and the tabs it has. */
interface Views {
  readonly need: Need;
  readonly activity: readonly ActivityItem[];
  readonly tabs: readonly TaskTab[];
}

function viewsOf(detail: TaskDetail, readiness: Readiness, queued: QueueEntry | null): Views {
  const activity = activityItems(detail);
  return { need: needOf(detail.task, readiness, queued), activity, tabs: tabsOf(detail, activity) };
}

/** `shown` after a read: the opening tab on the first read, `tabAfterUpdate` when the need or the tabs changed, `shown` itself otherwise. */
function shownAfterRead(shown: Shown | null, { need, tabs }: Views): Shown {
  if (shown === null) {
    return { tab: openingTab(need, tabs), need, tabs };
  }
  if (shown.need !== need || shown.tabs.join() !== tabs.join()) {
    return { tab: tabAfterUpdate(shown.tab, shown.need, need, tabs), need, tabs };
  }
  return shown;
}

/** The tabs of a task and the side. The Overview stays mounted while another
 * tab is selected, so a form being filled there keeps what was typed. */
function TaskViews({
  slug,
  detail,
  readiness,
  queued,
  views: { need, activity, tabs },
  selected,
  onSelect,
  planFile,
  onChoosePlanFile,
  onDone,
}: {
  slug: string;
  detail: TaskDetail;
  readiness: Readiness;
  queued: QueueEntry | null;
  views: Views;
  selected: TaskTab;
  onSelect(tab: TaskTab): void;
  planFile: string | undefined;
  onChoosePlanFile(file: string): void;
  onDone(): void;
}) {
  const app = useApp();
  const openLog = (log: string) => {
    onSelect("logs");
    app.show({ name: "log", slug, log });
  };

  return (
    <div className="split">
      <main className="split-main">
        <TaskTabs tabs={tabs} selected={selected} label={(tab) => tabLabel(tab, detail.questions)} onSelect={onSelect} />
        <div role="tabpanel" id={tabIds("overview").panel} aria-label={tabName("overview")} hidden={selected !== "overview"}>
          <Overview key={`${slug}-${need}`} detail={detail} readiness={readiness} queued={queued} need={need} activity={activity} onOpenLog={openLog} onDone={onDone} />
        </div>
        {selected !== "overview" && (
          <div role="tabpanel" id={tabIds(selected).panel} aria-label={tabName(selected)}>
            {selected === "plan" && <PlanViewer task={detail.task} files={detail.plan_files} chosen={planFile} onChoose={onChoosePlanFile} />}
            {selected === "questions" && <QuestionsTab questions={detail.questions} />}
            {selected === "activity" && (
              <div className="form">
                <ActivityList items={activity} onOpenLog={openLog} />
              </div>
            )}
            {selected === "logs" && <LogsTab task={detail.task} />}
          </div>
        )}
      </main>
      <TaskAside detail={detail} readiness={readiness} queued={queued} activity={activity} onSeeActivity={() => onSelect("activity")} onDone={onDone} />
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
            <section className="field">
              <ActivityList items={activity} limit={OVERVIEW_ACTIVITY} onOpenLog={onOpenLog} />
            </section>
          )}
          <FindingsTable findings={detail.findings} title="Findings of verification" />
          {task.pull_request_url !== null && <Comments slug={task.slug} />}
        </div>
      );
  }
}

/** The comments of the task's pull request, once read; nothing while they are not. */
function Comments({ slug }: { slug: string }) {
  const app = useApp();
  const comments = useComments(app.project, slug);
  return comments.status === "loaded" ? <CommentsPanel comments={comments.value} onOpenTask={(task) => app.go({ name: "task", slug: task })} /> : null;
}
