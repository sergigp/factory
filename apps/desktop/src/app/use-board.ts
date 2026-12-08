import { useCallback } from "react";
import { useFactory } from "./factory-context";
import type { ProjectBoard } from "../api/factory";
import type { Loaded } from "./loaded";
import { useWatched } from "./use-watched";

/** Every project with its tasks, kept up to date as they change, and read
 * again every `WATCH_EVERY_MS` while an agent builds, so build progress moves. */
export function useBoard(): Loaded<ProjectBoard[]> {
  const factory = useFactory();
  const read = useCallback(() => factory.board(), [factory]);
  return useWatched(read, anyAgentBuilding);
}

/** Whether any task of the board is in building with an agent running. */
function anyAgentBuilding(projects: ProjectBoard[]): boolean {
  return projects.some((project) => project.tasks.some((task) => task.phase === "building" && task.agent_running));
}