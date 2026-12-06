import type { Transcript, TranscriptEntry } from "../task/agent-transcript";

/** How many lines of its log a card follows from. */
export const LIVE_TAIL_FROM = 50;
/** How many entries a card shows. */
export const LIVE_TAIL_SHOWN = 5;

/** The last `LIVE_TAIL_SHOWN` entries, one line each: "<Tool> <summary>"
 * for a tool call, a message's first line, a raw line as it is. */
export function liveTailLines(transcript: Transcript): string[] {
  return transcript.entries.map(lineOf).filter((line) => line !== "").slice(-LIVE_TAIL_SHOWN);
}

function lineOf(entry: TranscriptEntry): string {
  switch (entry.kind) {
    case "tool":
      return `${entry.name} ${entry.summary}`.trim();
    case "text":
    case "raw":
      return (entry.text.split("\n").find((line) => line.trim() !== "") ?? "").trim();
  }
}
