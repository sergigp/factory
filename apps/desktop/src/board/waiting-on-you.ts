import type { Readiness, SchedulerStatus, Task } from "../api/factory";
import { needOf, type Need } from "./need";
import { queueEntry } from "./queue-entry";

/** Readiness does not decide whether a task waits on the human: a task
 * with no agent waits on them either way (not-ready or agent-idle). */
const READY: Readiness = { ready: true, missing: [] };

/** Whether the task belongs in "Waiting on you": something stopped and only
 * a human gets it going again. That includes a task that is an agent's to
 * move while no agent runs, unless it waits in the scheduler's queue
 * (queued or paused): with no `scheduler` known, it counts. The backlog is
 * not there: nothing is stopped. */
export function isWaitingOnYou(
  task: Task,
  scheduler: SchedulerStatus | undefined,
  project: string,
): boolean {
  return needWaitsOnYou(
    needOf(task, READY, queueEntry(scheduler, project, task.slug)),
  );
}

/** Whether a task with this need waits on the human. */
export function needWaitsOnYou(need: Need): boolean {
  return [
    "questions",
    "findings",
    "plan-gap",
    "blocked",
    "plan",
    "approve",
    "not-ready",
    "agent-idle",
  ].includes(need);
}

/** The task "Next waiting" opens from `slug`: the next waiting one after it,
 * wrapping to the first; undefined when no other task waits. */
export function nextWaiting(waiting: readonly Task[], slug: string): Task | undefined {
  const position = waiting.findIndex((task) => task.slug === slug);
  return (
    waiting.find((task, index) => task.slug !== slug && index > position) ??
    waiting.find((task) => task.slug !== slug)
  );
}
