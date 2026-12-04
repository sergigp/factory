import { useState } from "react";
import { PHASES, type ProjectBoard, type Readiness, type SchedulerStatus, type Task, type TaskDetail } from "../api/factory";
import { useApp } from "../app/app-context";
import { useNow } from "../app/time";
import { useScheduler, useTaskDetail } from "../app/useBoard";
import { isWaitingOnYou, needOf, needWaitsOnYou, phaseLabel, queueEntry, statusOf, type QueueEntry } from "../board/task-text";
import { ChecksPanel, Sessions } from "./ChecksPanel";
import { FindingsPanel, FindingsTable } from "./FindingsPanel";
import { LogsTab } from "./LogsTab";
import { PlanViewer } from "./PlanViewer";
import { QuestionsPanel } from "./QuestionsPanel";
import { TaskAside } from "./TaskAside";

/** The middle of the screen: what the task needs, or what happened to it. */
const VIEWS = ["Task", "Logs"] as const;

type View = (typeof VIEWS)[number];

interface Props {
  slug: string;
  /** The task's project: its tasks, to walk through the ones that wait on
   * the human, and its readiness. */
  project: ProjectBoard;
}

/** One task: what it needs from the human in the middle, the task itself
 * and its history on the side. */
export function TaskScreen({ slug, project }: Props) {
  const app = useApp();
  const detail = useTaskDetail(app.project, slug);
  const [view, setView] = useState<View>("Task");
  const { readiness } = project;
  const scheduler = useScheduler();
  const status: SchedulerStatus | null = scheduler.status === "loaded" ? scheduler.value : null;
  const queued = queueEntry(status, app.project, slug);
  const waiting = project.tasks.filter((task) => isWaitingOnYou(task, status, app.project));
  const position = waiting.findIndex((task) => task.slug === slug);
  const next = waiting.find((task) => task.slug !== slug && waiting.indexOf(task) > position) ?? waiting.find((task) => task.slug !== slug);
  const toBoard = () => app.go({ name: "board" });
  /** After a move here the human is back on the board, where they see it
   * land. "Next" is the way to go through what waits without the board. */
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
        {detail.status === "loaded" && <TaskTitle task={detail.value.task} readiness={readiness} queued={queued} />}
        <span className="grow" />
        {position >= 0 && (
          <span className="muted">
            {position + 1} of {waiting.length} waiting on you
          </span>
        )}
        {next && (
          <button type="button" className="button" onClick={() => app.go({ name: "task", slug: next.slug })}>
            Next
          </button>
        )}
      </header>
      {detail.status === "loading" && <p className="pad muted">Loading…</p>}
      {detail.status === "failed" && (
        <div className="pad">
          <p className="notice danger">{detail.message}</p>
        </div>
      )}
      {detail.status === "loaded" && (
        <>
          <PhaseBar task={detail.value.task} readiness={readiness} queued={queued} />
          <div className="split">
            <main className="split-main">
              <div className="tabs" role="tablist" aria-label="Views">
                {VIEWS.map((candidate) => (
                  <button key={candidate} type="button" role="tab" aria-selected={candidate === view} className="tab" onClick={() => setView(candidate)}>
                    {candidate}
                  </button>
                ))}
              </div>
              {view === "Task" ? (
                <TaskMain
                  key={`${slug}-${needOf(detail.value.task, readiness, queued)}`}
                  detail={detail.value}
                  readiness={readiness}
                  queued={queued}
                  onDone={onDone}
                />
              ) : (
                <div role="tabpanel" aria-label="Logs">
                  <LogsTab task={detail.value.task} />
                </div>
              )}
            </main>
            <TaskAside detail={detail.value} readiness={readiness} queued={queued} onDone={onDone} />
          </div>
        </>
      )}
    </div>
  );
}

function TaskTitle({ task, readiness, queued }: { task: Task; readiness: Readiness; queued: QueueEntry | null }) {
  const now = useNow();
  const status = statusOf(task, readiness, now, queued);
  return (
    <>
      <span className="title" title={task.description}>
        {task.description}
      </span>
      {needWaitsOnYou(needOf(task, readiness, queued)) ? (
        <span className="strong tone-human">Waiting on you</span>
      ) : (
        status.tone === "agent" && <span className="strong tone-agent">{status.text}</span>
      )}
    </>
  );
}

function PhaseBar({ task, readiness, queued }: { task: Task; readiness: Readiness; queued: QueueEntry | null }) {
  const now = useNow();
  if (task.phase === "cancelled") {
    return <p className="phasebar-note">Cancelled</p>;
  }
  const current = PHASES.indexOf(task.phase);
  return (
    <ol className="phasebar" aria-label="Phases">
      {PHASES.map((phase, index) => (
        <li
          key={phase}
          className={index < current ? "past" : index === current ? `current tone-${statusOf(task, readiness, now, queued).tone}` : ""}
          aria-current={index === current ? "step" : undefined}
        >
          {phaseLabel(phase)}
        </li>
      ))}
    </ol>
  );
}

function TaskMain({ detail, readiness, queued, onDone }: { detail: TaskDetail; readiness: Readiness; queued: QueueEntry | null; onDone(): void }) {
  const { task } = detail;
  switch (needOf(task, readiness, queued)) {
    case "questions":
      return <QuestionsPanel task={task} questions={detail.questions} onDone={onDone} />;
    case "findings":
      return <FindingsPanel task={task} findings={detail.findings} onDone={onDone} />;
    case "blocked":
      return <ChecksPanel task={task} sessions={detail.sessions} />;
    case "plan":
      return <PlanViewer task={task} files={detail.plan_files} />;
    default:
      return <Overview detail={detail} readiness={readiness} queued={queued} />;
  }
}

/** A task that needs nothing right now: where it stands and what it has. */
function Overview({ detail, readiness, queued }: { detail: TaskDetail; readiness: Readiness; queued: QueueEntry | null }) {
  const { task } = detail;
  const now = useNow();
  const answered = detail.questions.filter((question) => question.status === "answered");
  return (
    <>
      <div className="form">
        <div>
          <h1>{statusOf(task, readiness, now, queued).text}</h1>
          {task.agent_running && <p className="muted">This page updates when the agent is done.</p>}
        </div>
        <Sessions slug={task.slug} sessions={detail.sessions} running={task.agent_running} />
        {answered.length > 0 && (
          <section className="field">
            <h2>Questions · {answered.length}</h2>
            <ul className="rows">
              {answered.map((question) => (
                <li key={question.id}>
                  <span className="when muted">{question.id}</span>
                  <span className="grow">
                    {question.question}
                    <br />
                    <span className="strong">{question.options.find((option) => option.key === question.answer)?.text ?? question.answer}</span>
                  </span>
                </li>
              ))}
            </ul>
          </section>
        )}
        <FindingsTable findings={detail.findings} title="Findings of verification" />
      </div>
      {detail.plan_files.length > 0 && <PlanViewer task={task} files={detail.plan_files} />}
    </>
  );
}
