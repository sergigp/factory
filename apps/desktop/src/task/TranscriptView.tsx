import { memo, useState } from "react";
import { summaryLine, type ToolCall, type Transcript, type TranscriptEntry } from "./agent-transcript";

/** A session's transcript: the agent's text and its tool calls, each one
 * opened to its input and result. `live` says the session is at work. */
export function TranscriptView({ transcript, live }: { transcript: Transcript; live: boolean }) {
  return (
    <div className="transcript">
      {transcript.summary && <p className="transcript-summary">{summaryLine(transcript.summary)}</p>}
      <ol className="transcript-entries" aria-label="Transcript">
        {transcript.entries.map((entry, index) => (
          <li key={index}>
            <Entry entry={entry} live={live} />
          </li>
        ))}
      </ol>
    </div>
  );
}

/** One entry, rendered again only when it or `live` changed. */
const Entry = memo(function Entry({ entry, live }: { entry: TranscriptEntry; live: boolean }) {
  switch (entry.kind) {
    case "text":
      return <p className="transcript-text">{entry.text}</p>;
    case "tool":
      return <ToolCallEntry call={entry} live={live} />;
    case "raw":
      return <pre className="transcript-raw">{entry.text}</pre>;
  }
});

/** A tool call on one line, opened to its whole input and result. One
 * with no result yet in a session at work is at work. */
function ToolCallEntry({ call, live }: { call: ToolCall; live: boolean }) {
  const [open, setOpen] = useState(false);
  return (
    <div className={call.result?.error ? "transcript-tool danger" : "transcript-tool"}>
      <button type="button" className="tool-line" aria-expanded={open} onClick={() => setOpen(!open)}>
        <span className="tool-name">{call.name}</span> <span className="tool-summary">{call.summary}</span>
      </button>
      {live && call.result === undefined && <span className="tool-state">at work</span>}
      {open && (
        <div className="tool-detail">
          <pre className="output" aria-label="Input">
            {JSON.stringify(call.input, null, 2)}
          </pre>
          {call.result && (
            <pre className="output" aria-label="Result">
              {call.result.text}
            </pre>
          )}
        </div>
      )}
    </div>
  );
}
