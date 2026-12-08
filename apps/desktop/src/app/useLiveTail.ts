import { useEffect, useState } from "react";
import { useFactory } from "./factory-context";
import { LIVE_TAIL_FROM, liveTailLines } from "../board/live-tail";
import { readMore, type Transcript } from "../task/agent-transcript";

const NOTHING: Transcript = { summary: undefined, entries: [] };

/** What was read of one log. */
interface Followed {
  log: string;
  transcript: Transcript;
}

/** Follows `log` from its last `LIVE_TAIL_FROM` lines while mounted and
 * while `log` stays the same; the lines to show. Empty when the log cannot
 * be followed, and while another log is the one read. */
export function useLiveTail(project: string, slug: string, log: string): string[] {
  const factory = useFactory();
  const [followed, setFollowed] = useState<Followed>({ log, transcript: NOTHING });

  useEffect(
    () =>
      factory.followLog(
        project,
        slug,
        log,
        {
          line: (text) =>
            setFollowed((read) => ({ log, transcript: readMore(read.log === log ? read.transcript : NOTHING, [text]) })),
          end: () => undefined,
          fail: () => setFollowed({ log, transcript: NOTHING }),
        },
        LIVE_TAIL_FROM,
      ),
    [factory, project, slug, log],
  );

  return followed.log === log ? liveTailLines(followed.transcript) : [];
}
