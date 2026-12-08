import { useState } from "react";
import type { ProjectBoard, SchedulerStatus } from "../api/factory";
import { useApp } from "../app/app-context";
import { useFactory } from "../app/factory-context";
import { useScheduler } from "../app/use-scheduler";
import { queuedTaskHeading } from "../board/task-heading";
import { Dialog } from "./Dialog";

type Queued = SchedulerStatus["queue"][number];

/** The scheduler's runs and queue, across every project; queued rows reorder by drag and drop or buttons. */
export function QueueDialog({ projects, onClose }: { projects: ProjectBoard[]; onClose: () => void }) {
  const scheduler = useScheduler();

  return (
    <Dialog title="Queue" subtitle="Agents take these tasks in this order, across every project" onClose={onClose} focusSelf>
      {scheduler.status === "loading" && <p className="muted">Loading…</p>}
      {scheduler.status === "failed" && <p className="notice danger">Could not read the queue: {scheduler.message}</p>}
      {scheduler.status === "loaded" && <Queue status={scheduler.value} projects={projects} />}
    </Dialog>
  );
}

function Queue({ status, projects }: { status: SchedulerStatus; projects: ProjectBoard[] }) {
  const heading = (entry: { project: string; task: string }) =>
    `${entry.project} · ${queuedTaskHeading(projects, entry.project, entry.task)}`;
  return (
    <>
      {status.running.length > 0 && (
        <section className="stack">
          <h2>At work</h2>
          <ul className="queue" aria-label="At work">
            {status.running.map((entry) => (
              <li key={`${entry.project}/${entry.task}`}>{heading(entry)}</li>
            ))}
          </ul>
        </section>
      )}
      <section className="stack">
        <h2>Waiting</h2>
        {status.queue.length === 0 ? (
          <p className="muted">No task waits for an agent.</p>
        ) : (
          <Waiting queue={status.queue} heading={heading} />
        )}
      </section>
    </>
  );
}

/** The queued rows, each draggable onto another to take its place. */
function Waiting({ queue, heading }: { queue: Queued[]; heading: (entry: Queued) => string }) {
  const app = useApp();
  const factory = useFactory();
  const [dragged, setDragged] = useState<Queued>();
  const move = (entry: Queued, position: number) => app.act(() => factory.moveInQueue(entry.project, entry.task, position));

  return (
    <ol className="queue" aria-label="Waiting">
      {queue.map((entry, place) => (
        <li
          key={`${entry.project}/${entry.task}`}
          className="queue-row"
          draggable
          onDragStart={(event) => {
            event.dataTransfer?.setData("text/plain", entry.task);
            setDragged(entry);
          }}
          onDragEnd={() => setDragged(undefined)}
          onDragOver={(event) => event.preventDefault()}
          onDrop={(event) => {
            event.preventDefault();
            if (dragged !== undefined && (dragged.project !== entry.project || dragged.task !== entry.task)) {
              void move(dragged, place);
            }
            setDragged(undefined);
          }}
        >
          <span className="queue-place">{place + 1}</span>
          <span className="queue-task">{[heading(entry), ...notes(entry)].join(" · ")}</span>
          <button type="button" className="button compact" aria-label={`Move ${entry.task} up`} disabled={place === 0} onClick={() => void move(entry, place - 1)}>
            ↑
          </button>
          <button type="button" className="button compact" aria-label={`Move ${entry.task} down`} disabled={place === queue.length - 1} onClick={() => void move(entry, place + 1)}>
            ↓
          </button>
        </li>
      ))}
    </ol>
  );
}

/** What holds a queued task back: the pause, and the problem of its last run. */
function notes(entry: Queued): string[] {
  return [entry.paused ? ["Paused"] : [], entry.problem === undefined ? [] : [`Not started: ${entry.problem}`]].flat();
}
