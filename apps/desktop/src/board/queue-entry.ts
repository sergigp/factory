import type { SchedulerStatus } from "../api/factory";

/** A task's place in the scheduler's queue: its entry, the place it holds
 * (from 1), how many wait, and until when the usage limit holds them. */
export type QueueEntry = SchedulerStatus["queue"][number] & {
  place: number;
  of: number;
  usage_limit_resets_at: string | undefined;
};

/** The task's entry in the scheduler's queue, or undefined when it waits in
 * none or the scheduler is not known. */
export function queueEntry(
  status: SchedulerStatus | undefined,
  project: string,
  slug: string,
): QueueEntry | undefined {
  const place =
    status?.queue.findIndex(
      (entry) => entry.project === project && entry.task === slug,
    ) ?? -1;
  const entry = status?.queue[place];
  return status === undefined || entry === undefined
    ? undefined
    : {
        ...entry,
        place: place + 1,
        of: status.queue.length,
        usage_limit_resets_at: status.usage_limit_resets_at,
      };
}
