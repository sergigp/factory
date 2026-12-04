import type { Factory, Task } from "../api/factory";
import type { ServerEvent, ServerEvents } from "../api/server-events";
import type { NotificationTarget, SystemNotifications } from "../api/system-notifications";
import { phaseEndedNotification } from "./phase-notification";
import { waitingNotification } from "./waiting-notification";

/** Tells the human, with a system notification, when a task starts
 * waiting on them. */
export interface WaitingNotifier {
  /** Notifies from now on: once for each `waits-on-human` event of the
   * server, and for nothing else (connecting again to the server, or
   * reading the board, notifies nothing). A task that no longer waits on a
   * human when the app reads it, or that is gone by then, is not notified;
   * one the app cannot read is, without the reason. `open` is called with
   * the task of a notification the human clicks. Returns how to stop. */
  start(open: (target: NotificationTarget) => void): () => void;
}

export function createWaitingNotifier(
  events: ServerEvents,
  factory: Pick<Factory, "board" | "timeline">,
  notifications: SystemNotifications,
): WaitingNotifier {
  const notify = async (target: TaskTarget) => {
    const read = await readTask(factory, target);
    if (read.status === "unreadable" || (read.status === "read" && read.task.waits_on === "human")) {
      const task = read.status === "read" ? read.task : null;
      await notifications.show({ ...waitingNotification(target.project, target.task, task), target });
    }
  };

  const notifyEnded = async (target: TaskTarget) => {
    const read = await readTask(factory, target);
    if (read.status !== "read" || read.task.waits_on === "human") {
      return;
    }
    const body = phaseEndedNotification(read.task, await factory.timeline(target.project, target.task));
    if (body !== null) {
      await notifications.show({ title: `${target.project}: ${target.task}`, body, target });
    }
  };

  return {
    start: (open) => {
      const stopOpening = notifications.onOpen(open);
      const stopNotifying = events.subscribe({
        onEvent: (event) => {
          const target = waitingTask(event);
          if (target) {
            void notify(target).catch(() => undefined);
          }
          if (event.kind === "agent-finished" && event.task !== null) {
            void notifyEnded({ project: event.project, task: event.task }).catch(() => undefined);
          }
        },
      });
      return () => {
        stopNotifying();
        stopOpening();
      };
    },
  };
}

/** A task as the app found it after an event: read, gone from the board
 * (removed, or its project is), or not readable (the server did not
 * answer, or could not read the project's tasks). */
/** The task a notification is about. */
type TaskTarget = NotificationTarget & { task: string };

type TaskRead = { status: "read"; task: Task } | { status: "gone" } | { status: "unreadable" };

function waitingTask(event: ServerEvent): TaskTarget | null {
  return event.kind === "waits-on-human" && event.task !== null ? { project: event.project, task: event.task } : null;
}

async function readTask(factory: Pick<Factory, "board" | "timeline">, target: TaskTarget): Promise<TaskRead> {
  try {
    const board = await factory.board();
    const project = board.find((candidate) => candidate.name === target.project);
    const task = project?.tasks.find((candidate) => candidate.slug === target.task);
    if (task) {
      return { status: "read", task };
    }
    return project && project.error !== null ? { status: "unreadable" } : { status: "gone" };
  } catch {
    return { status: "unreadable" };
  }
}
