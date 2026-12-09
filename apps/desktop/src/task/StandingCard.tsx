import type { ReactNode } from "react";
import type { Readiness, Task } from "../api/factory";
import { useApp } from "../app/app-context";
import { useFactory } from "../app/factory-context";
import { clock, useNow } from "../app/time";
import { MissingItems } from "../board/ProjectNotReady";
import type { Need } from "../board/need";
import { phaseLabel } from "../board/phase-label";
import type { QueueEntry } from "../board/queue-entry";
import { reviewStatus, statusOf } from "../board/task-status";
import { OpenPullRequest } from "./PullRequestActions";
import { RouteLine } from "./RouteLine";

/** The neutral card: where a task stands when it asks for no form, and the one move there may be. */
export function StandingCard({ task, readiness, queued, need }: { task: Task; readiness: Readiness; queued: QueueEntry | undefined; need: Need }) {
  const app = useApp();
  const factory = useFactory();
  const now = useNow();
  const run = () => void app.act(() => factory.run(app.project, task.slug));
  const card = (title: string, children: ReactNode) => (
    <section className="card state-card" aria-label="Where it stands">
      <h2>{title}</h2>
      {children}
    </section>
  );
  const standing = () => card(phaseLabel(task.phase), <p>{statusOf(task, readiness, now, queued).text}</p>);
  if (task.archived === true) {
    return standing();
  }
  switch (need) {
    case "agent-idle":
      return card(
        "No agent is running",
        <>
          <p>{task.problem ?? "The task is ready for an agent, and none was started."}</p>
          <div className="actions">
            <button type="button" className="button primary" onClick={run}>
              Start agent
            </button>
          </div>
        </>,
      );
    case "not-ready":
      return card(
        "The project is not ready",
        <>
          <p>No agent starts in it until it has:</p>
          <MissingItems readiness={readiness} />
        </>,
      );
    case "review":
      return card(
        "In review",
        <>
          <p>{reviewStatus(task.waiting_for)}</p>
          <RouteLine task={task} />
          <div className="actions">
            <OpenPullRequest task={task} />
            <button type="button" className="button" onClick={run}>
              Check now
            </button>
          </div>
        </>,
      );
    case "merging":
      return card(
        "Merging",
        <>
          <RouteLine task={task} />
          <div className="actions">
            <OpenPullRequest task={task} />
          </div>
        </>,
      );
    case "queued":
      return card(
        "Waiting for an agent",
        <p>
          {queued?.place} of {queued?.of} in the queue. An agent starts on it when one is free.
        </p>,
      );
    case "paused":
      return card("Waiting for the scheduler", <p>The scheduler is paused: no agent starts until it resumes.</p>);
    case "limited":
      return card("Waiting for the usage limit", <p>No agent starts until the Claude usage limit resets at {clock(queued?.usage_limit_resets_at ?? "", now)}.</p>);
    case "start":
    case "questions":
    case "findings":
    case "plan-gap":
    case "blocked":
    case "plan":
    case "agent":
    case "approve":
    case "nothing":
      return standing();
    default: {
      const unknown: never = need;
      return unknown;
    }
  }
}
