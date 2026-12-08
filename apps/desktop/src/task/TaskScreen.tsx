import { useState } from "react";
import type { ProjectBoard, SchedulerStatus, TimelineEntry } from "../api/factory";
import { useApp } from "../app/app-context";
import { useFactory } from "../app/factory-context";
import { useAutosave } from "../app/use-autosave";
import { useScheduler } from "../app/use-scheduler";
import { useTaskDetail } from "../app/use-task-detail";
import { useTimeline } from "../app/use-timeline";
import { needOf, type Need } from "../board/need";
import { queueEntry } from "../board/queue-entry";
import { isWaitingOnYou, nextWaiting } from "../board/waiting-on-you";
import { TextLink } from "../ui/TextLink";
import { activityItems } from "./activity";
import { DocumentList } from "./DocumentList";
import { StateCard } from "./StateCard";
import { TaskAside } from "./TaskAside";
import { documentAfterUpdate, documentsOf, openingDocument, type DocumentRow, type GateRound, type TaskDocument } from "./task-documents";
import { TaskDocumentView } from "./TaskDocumentView";

interface Props {
  slug: string;
  /** Every project, for the top bar's menu. */
  projects: ProjectBoard[];
  /** The task's project: its tasks and its readiness. */
  project: ProjectBoard;
  /** Where the back button goes: the board, or the Archive. */
  from?: "archive";
  onProject: (name: string) => void;
}

/** The document selected, and the need and documents it was chosen for. */
interface Shown {
  readonly document: TaskDocument;
  readonly need: Need;
  readonly ids: string;
}

/** One task: the card of what it needs, its documents, and its facts on the side. */
export function TaskScreen({ slug, project, from }: Props) {
  const app = useApp();
  const factory = useFactory();
  const detail = useTaskDetail(app.project, slug);
  const timeline = useTimeline(app.project, slug);
  const scheduler = useScheduler();
  const status: SchedulerStatus | undefined = scheduler.status === "loaded" ? scheduler.value : undefined;
  const queued = queueEntry(status, app.project, slug);
  const waiting = project.tasks.filter((task) => isWaitingOnYou(task, status, app.project));
  const position = waiting.findIndex((task) => task.slug === slug);
  const next = nextWaiting(waiting, slug);
  const loaded = detail.status === "loaded" ? detail.value : undefined;
  /** Held here, so the request is saved however the screen is left. */
  const request = useAutosave(loaded?.task.description ?? "", (text) => app.act(() => factory.edit(app.project, slug, text)));
  /** The document and the spec file chosen live here, so a failed read of the task does not reset them. */
  const [shown, setShown] = useState<Shown>();
  const [specFile, setSpecFile] = useState<string | undefined>(undefined);

  const need = loaded && needOf(loaded.task, project.readiness, queued);
  const activity = loaded ? activityItems(loaded) : [];
  const rows = loaded ? documentsOf(loaded, activity, gateRounds(timeline.status === "loaded" ? timeline.value : undefined)) : [];
  const current = need === undefined ? shown : shownAfterRead(shown, need, rows);
  if (current !== shown) {
    setShown(current);
  }
  const show = (document: TaskDocument) => {
    if (need !== undefined) {
      setShown({ document, need, ids: idsOf(rows) });
    }
  };
  const backlog = loaded?.task.phase === "backlog";
  const editable = backlog && loaded?.task.archived !== true ? request : undefined;

  return (
    <div className="screen">
      <header className="topbar">
        <button type="button" className="button" onClick={() => app.go(from === "archive" ? { name: "archive" } : { name: "board" })}>
          <span aria-hidden="true">‹</span>
          {from === "archive" ? "Archive" : "Board"}
        </button>
        <span className="muted">{app.project}</span>
        <span className="grow" />
        {position >= 0 && (
          <span className="muted">
            {position + 1} of {waiting.length} waiting on you
          </span>
        )}
        {next && <TextLink onClick={() => app.go({ name: "task", slug: next.slug })}>{position >= 0 ? "Next ›" : "Next task ›"}</TextLink>}
      </header>
      {detail.status === "loading" && <p className="pad muted">Loading…</p>}
      {detail.status === "failed" && (
        <div className="pad">
          <p className="notice danger">{detail.message}</p>
        </div>
      )}
      {loaded && need !== undefined && current !== undefined && (
        <div className="split">
          <main className="split-main">
            {/* Keyed by need, so a form starts fresh when the need changes. After a move here
                the human is back on the board, where they see it land. */}
            <StateCard
              key={need}
              detail={loaded}
              readiness={project.readiness}
              queued={queued}
              need={need}
              request={editable}
              onShowDocument={show}
              onDone={() => app.go({ name: "board" })}
            />
            <div className={backlog ? "task-documents alone" : "task-documents"}>
              {!backlog && <DocumentList rows={rows} selected={current.document} onSelect={show} />}
              {/* The backlog has no list: a document opened from the side replaces the request, so this brings it back. */}
              {backlog && current.document !== "request" && (
                <div>
                  <TextLink onClick={() => show("request")}>‹ Your request</TextLink>
                </div>
              )}
              <TaskDocumentView
                document={current.document}
                detail={loaded}
                activity={activity}
                timeline={timeline}
                request={editable}
                specFile={specFile}
                onChooseSpecFile={setSpecFile}
              />
            </div>
          </main>
          <TaskAside detail={loaded} readiness={project.readiness} queued={queued} activity={activity} onShowDocument={show} />
        </div>
      )}
    </div>
  );
}

function gateRounds(timeline: readonly TimelineEntry[] | undefined): GateRound[] | undefined {
  return timeline?.filter((entry): entry is GateRound => entry.kind === "gate");
}

function idsOf(rows: readonly DocumentRow[]): string {
  return rows.map((row) => row.id).join();
}

/** `shown` after a read: the opening document on the first read, `documentAfterUpdate` when the need or the documents changed, `shown` itself otherwise. */
function shownAfterRead(shown: Shown | undefined, need: Need, rows: readonly DocumentRow[]): Shown {
  const ids = idsOf(rows);
  if (shown === undefined) {
    return { document: openingDocument(need, rows), need, ids };
  }
  if (shown.need !== need || shown.ids !== ids) {
    return { document: documentAfterUpdate(shown.document, shown.need, need, rows), need, ids };
  }
  return shown;
}
