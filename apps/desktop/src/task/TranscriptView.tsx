import type { Transcript } from "./agent-transcript";

/** A session's transcript: the agent's text and its tool calls, each one
 * opened to its input and result. `live` says the session is at work. */
export function TranscriptView({ transcript, live }: { transcript: Transcript; live: boolean }) {
  void transcript;
  void live;
  return <div className="transcript" />;
}
