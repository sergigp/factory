import type { Task, TimelineEntry } from "../api/factory";
import { useNow } from "../app/time";
import type { Loaded } from "../app/loaded";
import { PhaseBadge } from "../ui/PhaseBadge";
import { CheckList, RunChecks } from "./ChecksPanel";
import type { GateRound } from "./task-documents";
import { When } from "./When";

/** The task's gate rounds, latest first, each with its phase and its checks, and the checks run on demand. */
export function ChecksDocument({ task, timeline }: { task: Task; timeline: Loaded<TimelineEntry[]> }) {
  const now = useNow();
  const rounds = timeline.status === "loaded" ? timeline.value.filter((entry): entry is GateRound => entry.kind === "gate").reverse() : [];
  return (
    <>
      <h2>Checks</h2>
      {timeline.status === "failed" && <p className="notice danger">{timeline.message}</p>}
      {timeline.status === "loaded" && rounds.length === 0 && <p className="muted">The checks have not run yet.</p>}
      {rounds.length > 0 && (
        <ol className="gate-rounds" aria-label="Gate rounds">
          {rounds.map((round) => (
            <li key={round.at} className="gate-round">
              <p className="gate-head">
                <PhaseBadge phase={round.phase} />
                <span className={round.passed ? "strong tone-done" : "strong tone-failure"}>{round.passed ? "Checks passed" : "Checks failed"}</span>
                <span className="grow" />
                <When at={round.at} now={now} />
              </p>
              <CheckList checks={round.checks} />
            </li>
          ))}
        </ol>
      )}
      <RunChecks task={task} title="Run them now" />
    </>
  );
}
