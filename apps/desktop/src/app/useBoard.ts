import { useEffect, useState } from "react";
import { factory } from "../api/current-factory";
import type { ProjectBoard, TaskDetail } from "../api/factory";
import { coalesced } from "./coalesced";

export type Loaded<T> = { status: "loading" } | { status: "failed"; message: string } | { status: "loaded"; value: T };

/** Every project with its tasks, kept up to date as they change. */
export function useBoard(): Loaded<ProjectBoard[]> {
  return useFactory(() => factory.board(), "board");
}

/** One task with its questions, findings, plan and history, kept up to date. */
export function useTaskDetail(project: string, slug: string): Loaded<TaskDetail> {
  return useFactory(() => factory.task(project, slug), `${project}/${slug}`);
}

function useFactory<T>(read: () => Promise<T>, key: string): Loaded<T> {
  const [state, setState] = useState<Loaded<T>>({ status: "loading" });

  useEffect(() => {
    let current = true;
    setState({ status: "loading" });
    const load = coalesced(() =>
      read()
        .then((value) => current && setState({ status: "loaded", value }))
        .catch((error) => current && setState({ status: "failed", message: messageOf(error) })),
    );
    load();
    const stop = factory.onChange(load);
    return () => {
      current = false;
      stop();
    };
    // `read` is rebuilt on every render; `key` says when it reads something else.
  }, [key]);

  return state;
}

export function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}
