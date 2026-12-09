import type { Task, TimelineEntry } from "../api/factory";
import { useApp } from "../app/app-context";
import { useNow } from "../app/time";
import type { Loaded } from "../app/loaded";
import { useScheduler } from "../app/use-scheduler";
import { historySentence } from "../board/history-sentence";
import { sessionSentence } from "../board/session-sentence";
import { schedulerLine } from "../board/task-status";
import { When } from "./When";
import { PhaseBadge } from "../ui/PhaseBadge";

/** What happened to the task and what the factory did with it, latest
 * first, under a line on where it stands with the scheduler. A scheduler
 * that cannot be read leaves no line: the timeline is shown all the same. */
export function SessionsDocument({ task, timeline }: { task: Task; timeline: Loaded<TimelineEntry[]> }) {
  const app = useApp();
  const now = useNow();
  const scheduler = useScheduler();
  const line = scheduler.status === "loaded" ? schedulerLine(scheduler.value, app.project, task.slug, task, now) : undefined;
  if (timeline.status === "loading") {
    return null;
  }
  if (timeline.status === "failed") {
    return (
      <p className="notice danger">{timeline.message}</p>
    );
  }
  const sessions = timeline.value.filter((entry) => entry.kind === "session");
  const newest = sessions[sessions.length - 1];
  return (
    <>
      <h2>Sessions and logs</h2>
      {line && <p className={line.danger ? "notice danger" : "muted"}>{line.text}</p>}
      <ul className="rows timeline" aria-label="Timeline">
        {timeline.value.toReversed().map((entry, index) => (
          <li key={index}>
            <When at={entry.at} now={now} />
            <span className="timeline-phase">
              <PhaseBadge phase={entry.phase} />
            </span>
            <span className={entry.kind === "run-failed" || (entry.kind === "gate" && !entry.passed) ? "grow tone-failure" : "grow"}>
              {sentence(entry, task.agent_running && entry === newest, now)}
            </span>
            {entry.kind === "session" && (
              <button type="button" className="button tiny" onClick={() => app.show({ name: "log", slug: task.slug, log: entry.log })}>
                Open log
              </button>
            )}
          </li>
        ))}
      </ul>
    </>
  );
}

/** The entry in words; `running` says a session is the one at work. */
function sentence(entry: TimelineEntry, running: boolean, now: Date): string {
  switch (entry.kind) {
    case "history":
      return historySentence(entry);
    case "session":
      return sessionSentence(entry, running, now);
    case "run-failed":
      return `Could not run: ${entry.message}`;
    case "gate":
      return entry.passed
        ? "Checks passed"
        : `Checks failed: ${entry.checks
            .filter((check) => !check.passed)
            .map((check) => check.name)
            .join(", ")}`;
  }
}
