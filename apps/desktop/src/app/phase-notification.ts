import type { Task, TimelineEntry } from "../api/factory";

/** What the system notification says when an agent's session ends: how
 * its phase went, or null when there is nothing to tell. */
export function phaseEndedNotification(task: Task, timeline: TimelineEntry[]): string | null {
  void task;
  void timeline;
  return null;
}
