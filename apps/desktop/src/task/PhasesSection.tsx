import type { HistoryEntry, Phase } from "../api/factory";
import { shortDate, timeOfDay, useNow } from "../app/time";
import { phaseLabel } from "../board/phase-label";
import { phaseDuration, phaseTimes } from "./phase-times";

/** Where the task has been and for how long, and where it is. */
export function PhasesSection({ history, current }: { history: readonly HistoryEntry[]; current: Phase }) {
  const now = useNow();
  return (
    <section className="field">
      <h2 className="label">Phases</h2>
      <ol className="phases" aria-label="Phases">
        {phaseTimes(history, current, now).map((time) => (
          <li key={time.phase} className={`phase-${time.state}`} aria-current={time.state === "current" ? "step" : undefined}>
            <span className={`phase-dot phase-text-${time.phase}`} aria-hidden="true" />
            <span className="grow">{phaseLabel(time.phase)}</span>
            {time.reachedAt !== undefined && <span className="small muted">{`${shortDate(time.reachedAt)} ${timeOfDay(time.reachedAt)}`}</span>}
            {time.seconds !== undefined && <span className="small muted">{phaseDuration(time.seconds)}</span>}
          </li>
        ))}
      </ol>
    </section>
  );
}
