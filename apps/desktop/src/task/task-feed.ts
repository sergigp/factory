import type { ActivityEntry, Task, TimelineEntry } from "../api/factory";

/** A task's timeline as rows of the activity feed, newest first. */
export function taskFeed(task: Task, timeline: readonly TimelineEntry[]): ActivityEntry[] {
  return timeline.toReversed().map((entry) => ({ task: task.slug, number: task.number, title: task.title, entry }));
}

/** What a row of a task's feed leaves out, for its tooltip: a move's note, how a session ended, why a run failed, the checks that failed. */
export function feedTitle({ entry }: ActivityEntry): string | undefined {
  switch (entry.kind) {
    case "history":
      return entry.note;
    case "session":
      return entry.ended;
    case "run-failed":
      return entry.message;
    case "gate":
      return entry.passed
        ? undefined
        : `Failed: ${entry.checks
            .filter((check) => !check.passed)
            .map((check) => check.name)
            .join(", ")}`;
  }
}
