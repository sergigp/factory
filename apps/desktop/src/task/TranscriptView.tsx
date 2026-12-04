import { summaryLine, type Transcript, type TranscriptEntry } from "./agent-transcript";

/** A session's transcript: the agent's text and its tool calls, each one
 * opened to its input and result. `live` says the session is at work. */
export function TranscriptView({ transcript, live }: { transcript: Transcript; live: boolean }) {
  void live;
  return (
    <div className="transcript">
      {transcript.summary && <p className="transcript-summary">{summaryLine(transcript.summary)}</p>}
      <ol className="transcript-entries" aria-label="Transcript">
        {transcript.entries.map((entry, index) => (
          <li key={index}>
            <Entry entry={entry} />
          </li>
        ))}
      </ol>
    </div>
  );
}

function Entry({ entry }: { entry: TranscriptEntry }) {
  switch (entry.kind) {
    case "text":
      return <p className="transcript-text">{entry.text}</p>;
    case "tool":
      return (
        <p className="transcript-tool">
          <span className="tool-name">{entry.name}</span> <span className="tool-summary">{entry.summary}</span>
        </p>
      );
    case "raw":
      return <pre className="transcript-raw">{entry.text}</pre>;
  }
}
