import { useEffect, useState } from "react";
import { useFactory } from "./factory-context";
import { coalesced } from "./coalesced";
import { messageOf } from "../shared/error-message";
import type { Loaded } from "./loaded";

const LOADING = { status: "loading" } as const;

/** How often a watched read is repeated. */
export const WATCH_EVERY_MS = 5_000;

/** What `read` answers, read again whenever the factory changes, and every
 * `WATCH_EVERY_MS` while `watchWhile` holds for the last answer. What an
 * earlier `read` answered is not shown once `read` asks something else. */
export function useWatched<T>(read: () => Promise<T>, watchWhile?: (value: T) => boolean): Loaded<T> {
  const factory = useFactory();
  const [state, setState] = useState<{ read: () => Promise<T>; loaded: Loaded<T> }>({ read, loaded: LOADING });

  useEffect(() => {
    let current = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    /** Whether the last answer was one to watch. A failed read keeps
     * watching what was watched, so one failure does not stop it. */
    let watching = false;
    /** Reads again in a while if watching; a read before that comes
     * replaces the timer. */
    const rearm = () => {
      clearTimeout(timer);
      timer = watching ? setTimeout(load, WATCH_EVERY_MS) : undefined;
    };
    const load = coalesced(() =>
      read()
        .then((value) => {
          if (current) {
            setState({ read, loaded: { status: "loaded", value } });
            watching = watchWhile?.(value) ?? false;
            rearm();
          }
        })
        .catch((error) => {
          if (current) {
            setState({ read, loaded: { status: "failed", message: messageOf(error) } });
            rearm();
          }
        }),
    );
    load();
    const stop = factory.onChange(load);
    return () => {
      current = false;
      clearTimeout(timer);
      stop();
    };
  }, [factory, read, watchWhile]);

  return state.read === read ? state.loaded : LOADING;
}
