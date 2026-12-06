import { useCallback, useEffect, useRef, useState } from "react";
import { factory } from "../api/current-factory";
import type { ActivityEntry } from "../api/factory";
import { earlierPageBefore } from "../board/activity-rows";
import { coalesced } from "./coalesced";
import { messageOf, type Loaded } from "./useBoard";

export const ACTIVITY_PAGE = 30;

export interface ActivityFeed {
  readonly loaded: Loaded<readonly ActivityEntry[]>;
  /** Whether the last page read was full. */
  readonly hasEarlier: boolean;
  loadEarlier(): void;
}

interface Feed {
  project: string;
  loaded: Loaded<readonly ActivityEntry[]>;
  hasEarlier: boolean;
}

/** The project's activity, the first page read again whenever the factory changes, earlier pages kept. */
export function useActivity(project: string): ActivityFeed {
  const [feed, setFeed] = useState<Feed>({ project, loaded: { status: "loading" }, hasEarlier: false });
  /** Whether an earlier page was read: then only it says whether more is left. */
  const pagedEarlier = useRef(false);

  useEffect(() => {
    let current = true;
    pagedEarlier.current = false;
    const load = coalesced(() =>
      factory
        .activity(project, { limit: ACTIVITY_PAGE })
        .then((first) => {
          if (current) {
            setFeed((before) => ({
              project,
              loaded: { status: "loaded", value: merged(before.project === project && before.loaded.status === "loaded" ? before.loaded.value : [], first) },
              hasEarlier: pagedEarlier.current && before.project === project ? before.hasEarlier : first.length === ACTIVITY_PAGE,
            }));
          }
        })
        .catch((error) => {
          if (current) {
            setFeed({ project, loaded: { status: "failed", message: messageOf(error) }, hasEarlier: false });
          }
        }),
    );
    load();
    const stop = factory.onChange(load);
    return () => {
      current = false;
      stop();
    };
  }, [project]);

  const loadEarlier = useCallback(() => {
    if (feed.loaded.status !== "loaded") {
      return;
    }
    const oldest = feed.loaded.value[feed.loaded.value.length - 1];
    if (oldest === undefined) {
      return;
    }
    factory
      .activity(project, { before: earlierPageBefore(oldest), limit: ACTIVITY_PAGE })
      .then((older) => {
        pagedEarlier.current = true;
        setFeed((before) => {
          const shown = before.loaded.status === "loaded" ? before.loaded.value : [];
          const keys = new Set(shown.map((each) => JSON.stringify(each)));
          return {
            project,
            loaded: { status: "loaded", value: merged(shown, older) },
            hasEarlier: older.length === ACTIVITY_PAGE && older.some((each) => !keys.has(JSON.stringify(each))),
          };
        });
      })
      .catch((error) => setFeed({ project, loaded: { status: "failed", message: messageOf(error) }, hasEarlier: false }));
  }, [project, feed]);

  return feed.project === project ? { loaded: feed.loaded, hasEarlier: feed.hasEarlier, loadEarlier } : { loaded: { status: "loading" }, hasEarlier: false, loadEarlier };
}

/** What was read before and what is read now, newest first, each entry once. */
function merged(before: readonly ActivityEntry[], read: readonly ActivityEntry[]): readonly ActivityEntry[] {
  const seen = new Map<string, ActivityEntry>();
  for (const entry of [...before, ...read]) {
    seen.set(JSON.stringify(entry), entry);
  }
  return [...seen.values()].sort((a, b) => Date.parse(b.entry.at) - Date.parse(a.entry.at));
}
