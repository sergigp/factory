import type { ActivityEntry } from "../api/factory";
import { clock, fullTime, useNow } from "../app/time";
import { PhaseBadge } from "../ui/PhaseBadge";
import { PhaseMove } from "../ui/PhaseMove";
import { activityRow } from "./activity-rows";

interface Props {
  entries: readonly ActivityEntry[];
  /** Whether each row shows its task's number: the board's feed spans tasks, a task's does not. */
  numbered?: boolean;
  /** What a click on the row does; a row without one is not a button. */
  onOpen?: (entry: ActivityEntry) => (() => void) | undefined;
  /** The row's tooltip; the task's title by default. */
  titleOf?: (entry: ActivityEntry) => string | undefined;
}

/** Activity rows, one line each: the time, with the day when not today, the task's number and what happened. The board's feed and a task's share it. */
export function ActivityFeed({ entries, numbered = false, onOpen, titleOf }: Props) {
  const now = useNow();
  return (
    <ol className="feed" aria-label="Activity feed">
      {entries.map((entry) => {
        const row = activityRow(entry);
        const title = titleOf ? titleOf(entry) : row.title;
        const open = onOpen?.(entry);
        const content = (
          <>
            <time className="feed-time" dateTime={row.at} title={fullTime(row.at)}>
              {clock(row.at, now)}
            </time>{" "}
            {numbered && (
              <>
                <span className="feed-number">{row.number !== undefined && `#${row.number}`}</span>{" "}
              </>
            )}
            <span className="feed-text">
              {row.what.kind === "move" ? (
                <>
                  <PhaseMove from={row.what.from} to={row.what.to} />
                  {row.what.note !== undefined && <span className={row.what.tone === "plain" ? "muted" : `feed-tone-${row.what.tone}`}> {row.what.note}</span>}
                </>
              ) : (
                <span className={`feed-tone-${row.what.tone}`}>
                  {row.what.parts.map((part, index) => (typeof part === "string" ? part : <PhaseBadge key={index} phase={part.phase} />))}
                </span>
              )}
            </span>
          </>
        );
        return (
          <li key={JSON.stringify(entry)}>
            {open ? (
              <button type="button" className="feed-row" title={title} onClick={open}>
                {content}
              </button>
            ) : (
              <div className="feed-row still" title={title}>
                {content}
              </div>
            )}
          </li>
        );
      })}
    </ol>
  );
}
