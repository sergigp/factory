import { useCallback } from "react";
import { useFactory } from "./factory-context";
import type { TimelineEntry } from "../api/factory";
import type { Loaded } from "./loaded";
import { useWatched } from "./use-watched";

/** What happened to a task and what the factory did with it, oldest
 * first, read again whenever the factory changes. */
export function useTimeline(project: string, slug: string): Loaded<TimelineEntry[]> {
  const factory = useFactory();
  const read = useCallback(() => factory.timeline(project, slug), [factory, project, slug]);
  return useWatched(read);
}
