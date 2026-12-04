import { useState } from "react";
import type { AgentSession, HistoryEntry } from "../api/factory";
import { clock, useNow } from "../app/time";
import { historyLines, type HistoryLine } from "./history-lines";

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
            <Sentence line={line} />
          </li>
        ))}
    </ol>
  );
}

/** A line's sentence, cut until "more" shows it whole. */
function Sentence({ line }: { line: HistoryLine }) {
  const [whole, setWhole] = useState(false);
  return (
    <span>
      {whole && line.full !== null ? line.full : line.sentence}
      {line.full !== null && (
        <>
          {" "}
          <button type="button" className="link" onClick={() => setWhole(!whole)}>
            {whole ? "less" : "more"}
          </button>
        </>
      )}
    </span>
  );
}
