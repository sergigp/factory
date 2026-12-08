import type { Task, TimelineEntry } from "../api/factory";
import { phaseLabel } from "../board/phase-label";
import { duration } from "./time";

type Session = Extract<TimelineEntry, { kind: "session" }>;
type Gate = Extract<TimelineEntry, { kind: "gate" }>;

/** What the system notification says when an agent's session ends: how
 * its phase went, or undefined when there is nothing to tell, as when its run
 * failed since (that has its own notification). The session is the newest
 * one with an end: another may have started since. */
export function phaseEndedNotification(task: Task, timeline: TimelineEntry[]): string | undefined {
  const newest = newestEnded(timeline);
  if (newest === undefined || timeline.at(-1)?.kind === "run-failed") {
    return undefined;
  }
  const { at, session } = newest;
  const gate = timeline.slice(at + 1).find((entry): entry is Gate => entry.kind === "gate");
  const took = duration(session.seconds);
  const finished = `${phaseLabel(session.phase)} agent finished${took === undefined ? "" : ` after ${took}`}`;
  const round = `round ${task.failed_gates} of ${task.round_cap}. An agent tries again.`;
  if (task.phase !== session.phase) {
    return `${finished}: checks passed, now in ${phaseLabel(task.phase)}.`;
  }
  if (gate && !gate.passed) {
    const failed = gate.checks.filter((check) => !check.passed).map((check) => check.name);
    return `${finished}: checks failed (${failed.join(", ")}), ${round}`;
  }
  if (session.outcome === undefined) {
    return `${finished}: it reported nothing, ${round}`;
  }
  return `${finished}.`;
}

/** The newest session with an end and where it is, or undefined. */
function newestEnded(timeline: TimelineEntry[]): { at: number; session: Session } | undefined {
  return timeline.reduce<{ at: number; session: Session } | undefined>(
    (newest, entry, at) => (entry.kind === "session" && entry.ended !== undefined ? { at, session: entry } : newest),
    undefined,
  );
}
