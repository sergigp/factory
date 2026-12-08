import { useState } from "react";
import { useApp } from "../app/app-context";
import { useFactory } from "../app/factory-context";
import { useNow } from "../app/time";
import { PhaseBadge } from "../ui/PhaseBadge";
import { SectionHeader } from "../ui/SectionHeader";
import type { QueueRow } from "./board-sections";
import { costText } from "./cost-text";
import { waited } from "./needs-you";
import { dropLineSide, moveDownPosition, moveUpPosition } from "./queue-moves";
import { taskHeading } from "./task-heading";
import { TaskTitle } from "./TaskTitle";
import { TextLink } from "../ui/TextLink";

/** This project's queued tasks in the scheduler's order, numbered by their place in the whole queue and reordered by drag and drop or buttons. */
export function QueueSection({ rows }: { rows: readonly QueueRow[] }) {
  const app = useApp();
  const factory = useFactory();
  const now = useNow();
  const [drag, setDrag] = useState<{ dragged: number; over: number | undefined }>();
  if (rows.length === 0) {
    return null;
  }
  const move = (row: QueueRow, position: number | undefined) => {
    if (position !== undefined) {
      void app.act(() => factory.moveInQueue(row.entry.project, row.entry.task, position));
    }
  };

  return (
    <section aria-label="Queue">
      <SectionHeader title="Queue" hint="waiting for a free agent slot · drag to change the order">
        <TextLink onClick={() => app.show({ name: "queue" })}>
          Whole queue
        </TextLink>
      </SectionHeader>
      <ol className="card rows queue-rows" aria-label="Queued tasks">
        {rows.map((row, index) => {
          const over = drag !== undefined && drag.over === index && drag.dragged !== index;
          const note = [row.entry.paused ? "paused" : undefined, row.entry.problem === undefined ? undefined : `not started: ${row.entry.problem}`].filter((part) => part !== undefined).join(" · ");
          return (
            <li
              key={row.task.slug}
              className={`row${drag?.dragged === index ? " dragging" : ""}${over && drag ? ` drop-${dropLineSide(drag.dragged, index)}` : ""}`}
              draggable
              onDragStart={(event) => {
                event.dataTransfer?.setData("text/plain", row.task.slug);
                setDrag({ dragged: index, over: undefined });
              }}
              onDragEnd={() => setDrag(undefined)}
              onDragOver={(event) => {
                event.preventDefault();
                setDrag((current) => (current === undefined || current.over === index ? current : { ...current, over: index }));
              }}
              onDrop={(event) => {
                event.preventDefault();
                if (drag !== undefined && drag.dragged !== index) {
                  const dragged = rows[drag.dragged];
                  if (dragged !== undefined) {
                    move(dragged, row.position);
                  }
                }
                setDrag(undefined);
              }}
            >
              <span aria-hidden="true" className="queue-place">
                ⋮⋮
              </span>
              <span className="queue-place">{row.position + 1}</span>
              <span className="phase-column">
                <PhaseBadge phase={row.task.phase} />
              </span>
              <div className="row-main">
                <TaskTitle task={row.task} />
                {note !== "" && <span className={`queue-note${row.entry.problem === undefined ? "" : " problem"}`}>{note}</span>}
              </div>
              <span className="row-cost">{costText(row.task.cost_usd)}</span>
              <span className="row-time">{waited(row.entry.waiting_since, now)}</span>
              <span className="move-buttons">
                <button
                  type="button"
                  className="button compact"
                  aria-label={`Move ${taskHeading(row.task)} up`}
                  disabled={moveUpPosition(rows, index) === undefined}
                  onClick={() => move(row, moveUpPosition(rows, index))}
                >
                  ↑
                </button>
                <button
                  type="button"
                  className="button compact"
                  aria-label={`Move ${taskHeading(row.task)} down`}
                  disabled={moveDownPosition(rows, index) === undefined}
                  onClick={() => move(row, moveDownPosition(rows, index))}
                >
                  ↓
                </button>
              </span>
            </li>
          );
        })}
      </ol>
    </section>
  );
}
