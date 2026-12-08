import type { HistoryEntry, Phase } from "../api/factory";

export interface PhaseTime {
  readonly phase: Phase;
  /** Summed over each stay; undefined for a phase not reached. */
  readonly seconds: number | undefined;
  readonly state: "done" | "current" | "upcoming";
  /** When a closed or cancelled task reached its end phase; shown in place of a duration. */
  readonly reachedAt?: string;
}

const ALWAYS: readonly Phase[] = ["backlog", "planning", "ready-to-build", "building", "verification", "publishing"];
const ONCE_ENTERED: readonly Phase[] = ["review", "revise", "merging"];
const ENDS: readonly Phase[] = ["closed", "cancelled"];

/** The list "Phases": the six pipeline phases, review/revise/merging once entered, closed or cancelled when current. */
export function phaseTimes(history: readonly HistoryEntry[], current: Phase, now: Date): PhaseTime[] {
  const stays = staysOf(history, now);
  const secondsIn = (phase: Phase) => {
    const there = stays.filter((stay) => stay.phase === phase);
    return there.length === 0 ? undefined : there.reduce((sum, stay) => sum + stay.seconds, 0);
  };
  if (ENDS.includes(current)) {
    const reached = [...ALWAYS, ...ONCE_ENTERED]
      .filter((phase) => secondsIn(phase) !== undefined)
      .map((phase): PhaseTime => ({ phase, seconds: secondsIn(phase), state: "done" }));
    const reachedAt = history.findLast((entry) => entry.to === current && entry.from !== current)?.at;
    return [...reached, { phase: current, seconds: undefined, state: "done", ...(reachedAt !== undefined && { reachedAt }) }];
  }
  const entered = (phase: Phase) => phase === current || stays.some((stay) => stay.phase === phase);
  const listed = [...ALWAYS, ...ONCE_ENTERED.filter(entered)];
  return listed.map((phase) => {
    const seconds = secondsIn(phase);
    return { phase, seconds, state: phase === current ? "current" : seconds === undefined ? "upcoming" : "done" };
  });
}

/** "1 d", "26 m", "1 h 12 m", "2 d 3 h", "<1 m". */
export function phaseDuration(seconds: number): string {
  const minutes = Math.floor(seconds / 60);
  if (minutes < 1) {
    return "<1 m";
  }
  const parts: [number, string][] = [
    [Math.floor(minutes / (24 * 60)), "d"],
    [Math.floor(minutes / 60) % 24, "h"],
    [minutes % 60, "m"],
  ];
  return parts
    .filter(([amount]) => amount > 0)
    .map(([amount, unit]) => `${amount} ${unit}`)
    .join(" ");
}

/** Each stay in a phase, from the move into it to the next one, or to `now`. */
function staysOf(history: readonly HistoryEntry[], now: Date): { phase: Phase; seconds: number }[] {
  const first = history[0];
  if (first === undefined) {
    return [];
  }
  const starts = [{ phase: first.from, at: first.at }, ...history.filter((entry) => entry.from !== entry.to).map((entry) => ({ phase: entry.to, at: entry.at }))];
  return starts.map((start, index) => ({
    phase: start.phase,
    seconds: Math.max(0, ((index + 1 < starts.length ? Date.parse(starts[index + 1]!.at) : now.getTime()) - Date.parse(start.at)) / 1000),
  }));
}
