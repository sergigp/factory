import type { Task, TimelineEntry } from "../api/factory";
import { useNow } from "../app/time";
import type { Loaded } from "../app/useBoard";
import { RunChecks } from "./ChecksPanel";
import { GateRound } from "./SessionsDocument";

/** The task's gate rounds, latest first, and the checks run on demand. */
export function ChecksDocument({ task, timeline }: { task: Task; timeline: Loaded<TimelineEntry[]> }) {
  const now = useNow();
  const rounds = timeline.status === "loaded" ? timeline.value.filter((entry) => entry.kind === "gate").reverse() : [];
  return (
    <>
      {timeline.status === "failed" && <p className="notice danger">{timeline.message}</p>}
      {timeline.status === "loaded" && rounds.length === 0 && <p className="muted">The checks have not run yet.</p>}
      {rounds.length > 0 && (
        <ul className="rows" aria-label="Gate rounds">
          {rounds.map((round) => (
            <GateRound key={round.at} round={round} now={now} />
          ))}
        </ul>
      )}
      <RunChecks task={task} />
    </>
  );
}
