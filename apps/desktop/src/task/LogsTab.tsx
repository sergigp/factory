import { useState } from "react";
import type { Task, TimelineEntry } from "../api/factory";
import { useApp } from "../app/app-context";
import { clock, useNow } from "../app/time";
import { useScheduler, useTimeline } from "../app/useBoard";
import { historySentence, schedulerLine, sessionSentence } from "../board/task-text";
import { CheckList } from "./ChecksPanel";

/** What happened to the task and what the factory did with it, latest
 * first, under a line on where it stands with the scheduler. A scheduler
 * that cannot be read leaves no line: the timeline is shown all the same. */
export function LogsTab({ task }: { task: Task }) {
  const app = useApp();
  const now = useNow();
  const timeline = useTimeline(app.project, task.slug);
  const scheduler = useScheduler();
  const line = scheduler.status === "loaded" ? schedulerLine(scheduler.value, app.project, task.slug, task, now) : null;
  if (timeline.status === "loading") {
    return null;
  }
  if (timeline.status === "failed") {
    return (
      <div className="form">
        <p className="notice danger">{timeline.message}</p>
      </div>
    );
  }
  const sessions = timeline.value.filter((entry) => entry.kind === "session");
  const newest = sessions[sessions.length - 1];
  return (
    <div className="form">
      {line && <p className={line.danger ? "notice danger" : "muted"}>{line.text}</p>}
      <ul className="rows" aria-label="Timeline">
        {[...timeline.value].reverse().map((entry, index) =>
          entry.kind === "gate" ? (
            <GateRound key={index} round={entry} when={clock(entry.at, now)} now={now} />
          ) : (
            <li key={index}>
              <span className="when muted">{clock(entry.at, now)}</span>
              <span className={entry.kind === "run-failed" ? "grow tone-danger" : "grow"}>
                {sentence(entry, task.agent_running && entry === newest, now)}
              </span>
              {entry.kind === "session" && (
                <button type="button" className="button tiny" onClick={() => app.show({ name: "log", slug: task.slug, log: entry.log })}>
                  Open log
                </button>
              )}
            </li>
          ),
        )}
      </ul>
    </div>
  );
}

/** A gate round, closed when shown: opened, its checks and the output of
 * the ones that failed. */
function GateRound({ round, when, now }: { round: Extract<TimelineEntry, { kind: "gate" }>; when: string; now: Date }) {
  const [open, setOpen] = useState(false);
  return (
    <>
      <li>
        <span className="when muted">{when}</span>
        <span className="grow">
          <button type="button" className="link" aria-expanded={open} onClick={() => setOpen(!open)}>
            {sentence(round, false, now)}
          </button>
        </span>
      </li>
      {open && (
        <li className="row-detail">
          <CheckList checks={round.checks} />
        </li>
      )}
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
