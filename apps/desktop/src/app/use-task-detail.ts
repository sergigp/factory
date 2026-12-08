import { useCallback } from "react";
import { useFactory } from "./factory-context";
import type { TaskDetail } from "../api/factory";
import type { Loaded } from "./loaded";
import { useWatched } from "./use-watched";

/** One task with its questions, findings, plan and history, kept up to date,
 * and read again every `WATCH_EVERY_MS` while its agent runs, so its plan
 * shows what the agent writes. */
export function useTaskDetail(project: string, slug: string): Loaded<TaskDetail> {
  const factory = useFactory();
  const read = useCallback(() => factory.task(project, slug), [factory, project, slug]);
  return useWatched(read, agentRuns);
}

function agentRuns(detail: TaskDetail): boolean {
  return detail.task.agent_running;
}
