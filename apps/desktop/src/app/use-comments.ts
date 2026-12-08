import { useCallback } from "react";
import { useFactory } from "./factory-context";
import type { Comment } from "../api/factory";
import type { Loaded } from "./loaded";
import { useWatched } from "./use-watched";

/** The review comments of a task's pull request, oldest first, read again
 * whenever the factory changes. */
export function useComments(project: string, slug: string): Loaded<readonly Comment[]> {
  const factory = useFactory();
  const read = useCallback(() => factory.comments(project, slug), [factory, project, slug]);
  return useWatched(read);
}
