import type { Task, TimelineEntry } from "../api/factory";
import { duration, phaseLabel } from "../board/task-text";

type Session = Extract<TimelineEntry, { kind: "session" }>;
type Gate = Extract<TimelineEntry, { kind: "gate" }>;

/** What the system notification says when an agent's session ends: how
 * its phase went, or null when there is nothing to tell, as when its run
 * failed since (that has its own notification). The session is the newest
 * one with an end: another may have started since. */
export function phaseEndedNotification(task: Task, timeline: TimelineEntry[]): string | null {
  const at = newestEnded(timeline);
  if (at < 0 || timeline[timeline.length - 1].kind === "run-failed") {
    return null;
  }
  const session = timeline[at] as Session;
  const gate = timeline.slice(at + 1).find((entry): entry is Gate => entry.kind === "gate");
  const took = duration(session.seconds);
  const finished = `${phaseLabel(session.phase)} agent finished${took === null ? "" : ` after ${took}`}`;
  const round = `round ${task.failed_gates} of ${task.round_cap}. An agent tries again.`;
  if (task.phase !== session.phase) {
    return `${finished}: checks passed, now in ${phaseLabel(task.phase)}.`;
  }
  if (gate && !gate.passed) {
    const failed = gate.checks.filter((check) => !check.passed).map((check) => check.name);
    return `${finished}: checks failed (${failed.join(", ")}), ${round}`;
  }
  if (session.outcome === null) {
    return `${finished}: it reported nothing, ${round}`;
  }
  return `${finished}.`;
}

/** Where the newest session with an end is, or -1. */
function newestEnded(timeline: TimelineEntry[]): number {
  for (let at = timeline.length - 1; at >= 0; at -= 1) {
    const entry = timeline[at];
    if (entry.kind === "session" && entry.ended !== null) {
      return at;
    }
  }
  return -1;
}
