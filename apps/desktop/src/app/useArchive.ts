import { useCallback, useEffect, useRef, useState } from "react";
import { useFactory } from "./factory-context";
import type { Archive, ArchiveOutcome, ArchiveSort } from "../api/factory";
import { messageOf } from "./error-message";
import { type Loaded } from "./useBoard";

export const ARCHIVE_PAGE = 50;

export interface ArchiveList {
  readonly loaded: Loaded<Archive>;
  readonly loadingMore: boolean;
  loadMore: () => void;
}

interface Read {
  /** What was asked, to drop an answer to an older question. */
  key: string;
  loaded: Loaded<Archive>;
}

/** Reads the first page whenever `search`, `outcome` or `sort` change; `loadMore` adds the next. */
export function useArchive(project: string, search: string, outcome: ArchiveOutcome | undefined, sort: ArchiveSort): ArchiveList {
  const factory = useFactory();
  const key = JSON.stringify([project, search, outcome ?? null, sort]);
  const [read, setRead] = useState<Read>({ key, loaded: { status: "loading" } });
  /** The question whose next page is being read, if any. */
  const [readingMoreOf, setReadingMoreOf] = useState<string | null>(null);
  const loadingMore = readingMoreOf === key;
  /** The question being asked: an answer to another is left unread. */
  const asking = useRef(key);

  useEffect(() => {
    asking.current = key;
    let current = true;
    factory
      .archive(project, { search: search.trim() === "" ? undefined : search, outcome, sort, offset: 0, limit: ARCHIVE_PAGE })
      .then((first) => current && setRead({ key, loaded: { status: "loaded", value: first } }))
      .catch((error: unknown) => current && setRead({ key, loaded: { status: "failed", message: messageOf(error) } }));
    return () => {
      current = false;
    };
  }, [factory, project, search, outcome, sort, key]);

  const loadMore = useCallback(() => {
    if (read.key !== key || read.loaded.status !== "loaded" || loadingMore) {
      return;
    }
    const shown = read.loaded.value;
    setReadingMoreOf(key);
    factory
      .archive(project, { search: search.trim() === "" ? undefined : search, outcome, sort, offset: shown.tasks.length, limit: ARCHIVE_PAGE })
      .then((next) => {
        if (asking.current === key) {
          setRead({ key, loaded: { status: "loaded", value: { tasks: [...shown.tasks, ...next.tasks], counts: next.counts, more: next.more } } });
        }
      })
      .catch((error: unknown) => {
        if (asking.current === key) {
          setRead({ key, loaded: { status: "failed", message: messageOf(error) } });
        }
      })
      .finally(() => setReadingMoreOf((of) => (of === key ? null : of)));
  }, [factory, project, search, outcome, sort, key, read, loadingMore]);

  return { loaded: read.key === key ? read.loaded : { status: "loading" }, loadingMore, loadMore };
}
