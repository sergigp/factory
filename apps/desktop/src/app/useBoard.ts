import { useCallback, useEffect, useState } from "react";
import { useFactory } from "./factory-context";
import type { Comment, ProjectBoard, SchedulerStatus, TaskDetail, TimelineEntry } from "../api/factory";
import { anyAgentBuilding } from "../board/task-text";
import { coalesced } from "./coalesced";
import { messageOf } from "./error-message";

export type Loaded<T> = { status: "loading" } | { status: "failed"; message: string } | { status: "loaded"; value: T };

const LOADING = { status: "loading" } as const;

/** How often a watched read is repeated. */
export const WATCH_EVERY_MS = 5_000;

/** Every project with its tasks, kept up to date as they change, and read
 * again every `WATCH_EVERY_MS` while an agent builds, so build progress moves. */
export function useBoard(): Loaded<ProjectBoard[]> {
  const factory = useFactory();
  const read = useCallback(() => factory.board(), [factory]);
  return useWatched(read, anyAgentBuilding);
}

/** One task with its questions, findings, plan and history, kept up to date,
 * and read again every `WATCH_EVERY_MS` while its agent runs, so its plan
 * shows what the agent writes. */
export function useTaskDetail(project: string, slug: string): Loaded<TaskDetail> {
  const factory = useFactory();
  const read = useCallback(() => factory.task(project, slug), [factory, project, slug]);
  return useWatched(read, agentRuns);
}

/** What happened to a task and what the factory did with it, oldest
 * first, read again whenever the factory changes. */
export function useTimeline(project: string, slug: string): Loaded<TimelineEntry[]> {
  const factory = useFactory();
  const read = useCallback(() => factory.timeline(project, slug), [factory, project, slug]);
  return useWatched(read);
}

/** The review comments of a task's pull request, oldest first, read again
 * whenever the factory changes. */
export function useComments(project: string, slug: string): Loaded<readonly Comment[]> {
  const factory = useFactory();
  const read = useCallback(() => factory.comments(project, slug), [factory, project, slug]);
  return useWatched(read);
}

/** What the server's scheduler is doing, read again whenever the factory
 * changes and every `WATCH_EVERY_MS` while any task is at work, so the
 * Claude usage its agents say moves. */
export function useScheduler(): Loaded<SchedulerStatus> {
  const factory = useFactory();
  const read = useCallback(() => factory.scheduler(), [factory]);
  return useWatched(read, anyAtWork);
}

function anyAtWork(status: SchedulerStatus): boolean {
  return status.running.length > 0;
}

function agentRuns(detail: TaskDetail): boolean {
  return detail.task.agent_running;
}

/** What `read` answers, read again whenever the factory changes, and every
 * `WATCH_EVERY_MS` while `watchWhile` holds for the last answer. What an
 * earlier `read` answered is not shown once `read` asks something else. */
function useWatched<T>(read: () => Promise<T>, watchWhile?: (value: T) => boolean): Loaded<T> {
  const factory = useFactory();
  const [state, setState] = useState<{ read: () => Promise<T>; loaded: Loaded<T> }>({ read, loaded: LOADING });

  useEffect(() => {
    let current = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    /** Whether the last answer was one to watch. A failed read keeps
     * watching what was watched, so one failure does not stop it. */
    let watching = false;
    /** Reads again in a while if watching; a read before that comes
     * replaces the timer. */
    const rearm = () => {
      clearTimeout(timer);
      timer = watching ? setTimeout(load, WATCH_EVERY_MS) : undefined;
    };
    const load = coalesced(() =>
      read()
        .then((value) => {
          if (current) {
            setState({ read, loaded: { status: "loaded", value } });
            watching = watchWhile?.(value) ?? false;
            rearm();
          }
        })
        .catch((error) => {
          if (current) {
            setState({ read, loaded: { status: "failed", message: messageOf(error) } });
            rearm();
          }
        }),
    );
    load();
    const stop = factory.onChange(load);
    return () => {
      current = false;
      clearTimeout(timer);
      stop();
    };
  }, [factory, read, watchWhile]);

  return state.read === read ? state.loaded : LOADING;
}
