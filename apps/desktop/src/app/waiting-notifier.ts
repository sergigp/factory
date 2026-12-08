import type { Factory, ProjectBoard, Readiness, Task } from "../api/factory";
import type { ServerEvent, ServerEvents } from "../api/server-events";
import type { NotificationTarget, SystemNotifications } from "../api/system-notifications";
import { phaseEndedNotification } from "./phase-notification";
import { readinessNotification } from "./readiness-notification";
import { waitingNotification } from "./waiting-notification";

/** Tells the human, with a system notification, when a task starts
 * waiting on them, a phase ends, a run fails or a project's readiness
 * changes. */
export interface WaitingNotifier {
  /** Notifies from now on: once for each `waits-on-human` event of the
   * server, for each `agent-finished` one whose task stays with agents, for
   * each `run-failed` one, for each `changed` one about a project whose
   * readiness flipped since the app last read it (it reads the board on
   * starting and each time the stream connects), and for nothing else (connecting again to the server, or
   * reading the board, notifies nothing). A task that no longer
   * waits on a human when the app reads it, or that is gone by then, is not
   * notified as waiting; one the app cannot read is, without the reason.
   * `open` is called with the target of a notification the human clicks.
   * Returns how to stop. */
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
      const task = read.status === "read" ? read.task : undefined;
      await notifications.show({ ...waitingNotification(target.project, target.task, task), target });
    }
  };

  const notifyEnded = async (target: TaskTarget) => {
    const read = await readTask(factory, target);
    if (read.status !== "read" || read.task.waits_on === "human") {
      return;
    }
    const body = phaseEndedNotification(read.task, await factory.timeline(target.project, target.task));
    if (body !== undefined) {
      await notifications.show({ title: `${target.project}: ${target.task}`, body, target });
    }
  };

  const notifyFailed = async (target: TaskTarget) => {
    const read = await readTask(factory, target);
    if (read.status === "gone") {
      return;
    }
    const problem = read.status === "read" ? read.task.problem : undefined;
    const body = problem === undefined ? "No agent started." : `No agent started: ${problem}`;
    await notifications.show({ title: `${target.project}: ${target.task}`, body, target });
  };

  /** How ready each project was when last read; a project not read yet is
   * not here, and nothing is told about it. */
  const readiness = new Map<string, Readiness>();
  const remember = (board: ProjectBoard[]) => board.forEach((project) => readiness.set(project.name, project.readiness));

  const notifyReadiness = async (project: string) => {
    const before = readiness.get(project);
    const board = await factory.board();
    remember(board);
    const after = board.find((candidate) => candidate.name === project)?.readiness;
    const body = before && after ? readinessNotification(before, after) : undefined;
    if (body !== undefined) {
      await notifications.show({ title: project, body, target: { project, task: undefined } });
    }
  };

  /** What each event about a task tells the human; other events tell nothing. */
  const byKind: Partial<Record<ServerEvent["kind"], (target: TaskTarget) => Promise<void>>> = {
    "waits-on-human": notify,
    "agent-finished": notifyEnded,
    "run-failed": notifyFailed,
  };

  return {
    start: (open) => {
      const stopOpening = notifications.onOpen(open);
      const readReadiness = () => void factory.board().then(remember, () => undefined);
      readReadiness();
      const stopNotifying = events.subscribe({
        onConnect: readReadiness,
        onEvent: (event) => {
          if (event.task === undefined) {
            if (event.kind === "changed") {
              void notifyReadiness(event.project).catch(() => undefined);
            }
            return;
          }
          const target = { project: event.project, task: event.task };
          void byKind[event.kind]?.(target).catch(() => undefined);
        },
      });
      return () => {
        stopNotifying();
        stopOpening();
      };
    },
  };
}

/** The task a notification is about. */
type TaskTarget = NotificationTarget & { task: string };

/** A task as the app found it after an event: read, gone from the board
 * (removed, or its project is), or not readable (the server did not
 * answer, or could not read the project's tasks). */
type TaskRead = { status: "read"; task: Task } | { status: "gone" } | { status: "unreadable" };

async function readTask(factory: Pick<Factory, "board" | "timeline">, target: TaskTarget): Promise<TaskRead> {
  try {
    const board = await factory.board();
    const project = board.find((candidate) => candidate.name === target.project);
    const task = project?.tasks.find((candidate) => candidate.slug === target.task);
    if (task) {
      return { status: "read", task };
    }
    return project && project.error !== undefined ? { status: "unreadable" } : { status: "gone" };
  } catch {
    return { status: "unreadable" };
  }
}
