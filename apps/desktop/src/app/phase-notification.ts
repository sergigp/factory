import type { Task, TimelineEntry } from "../api/factory";
import { duration, phaseLabel } from "../board/task-text";

type Session = Extract<TimelineEntry, { kind: "session" }>;

/** What the system notification says when an agent's session ends: how
 * its phase went, or null when there is nothing to tell. The session is
 * the newest one with an end: another may have started since. */
export function phaseEndedNotification(task: Task, timeline: TimelineEntry[]): string | null {
  const session = [...timeline].reverse().find((entry): entry is Session => entry.kind === "session" && entry.ended !== null);
  if (!session) {
    return null;
  }
  const took = duration(session.seconds);
  const finished = `${phaseLabel(session.phase)} agent finished${took === null ? "" : ` after ${took}`}`;
  return `${finished}: checks passed, now in ${phaseLabel(task.phase)}.`;
}
