import { useCallback } from "react";
import { useFactory } from "./factory-context";
import type { SchedulerStatus } from "../api/factory";
import type { Loaded } from "./loaded";
import { useWatched } from "./use-watched";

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
