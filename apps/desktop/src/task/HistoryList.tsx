import type { AgentSession, HistoryEntry } from "../api/factory";
import { clock, useNow } from "../app/time";
import { historyLines } from "./history-lines";

/** The history latest first, each line with "more"/"less" when cut and "Open log" when linked. */
export function HistoryList({ slug, history, sessions }: { slug: string; history: HistoryEntry[]; sessions: AgentSession[] }) {
  const now = useNow();
  return (
    <ol className="history">
      {[...historyLines(history, sessions)]
        .reverse()
        .map((line, index) => (
          <li key={`${slug}-${line.at}-${index}`}>
            <span className="when muted">{clock(line.at, now)}</span>
            <span>{line.sentence}</span>
          </li>
        ))}
    </ol>
  );
}
