import { useEffect, useState } from "react";
import { useFactory } from "./factory-context";
import type { ArchiveStats } from "../api/factory";
import { messageOf } from "../shared/error-message";
import type { Loaded } from "./loaded";

/** Reads the project's archive stats once per project. */
export function useArchiveStats(project: string): Loaded<ArchiveStats> {
  const factory = useFactory();
  const [read, setRead] = useState<{ project: string; loaded: Loaded<ArchiveStats> }>({ project, loaded: { status: "loading" } });

  useEffect(() => {
    let current = true;
    factory
      .archiveStats(project)
      .then((stats) => current && setRead({ project, loaded: { status: "loaded", value: stats } }))
      .catch((error: unknown) => current && setRead({ project, loaded: { status: "failed", message: messageOf(error) } }));
    return () => {
      current = false;
    };
  }, [factory, project]);

  return read.project === project ? read.loaded : { status: "loading" };
}
