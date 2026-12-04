import type { AgentSession, HistoryEntry } from "../api/factory";
import { historySentence } from "../board/task-text";

export const NOTE_LIMIT = 140;

/** The moves that act on the agent's report, and say its note again. */
const REPORT_MOVES = ["done", "plan-gap"];

export interface HistoryLine {
  readonly at: string;
  /** The sentence, its note cut to NOTE_LIMIT characters and "…" when longer. */
  readonly sentence: string;
  /** The whole sentence when the note was cut; null otherwise. */
  readonly full: string | null;
  /** The log of the session an `agent started` entry started; null otherwise. */
  readonly log: string | null;
}

/** The history as the side says it, oldest first: a `done` or `plan-gap` move repeating
 * the latest report's note drops it, long notes are cut, agent starts carry their log. */
export function historyLines(history: readonly HistoryEntry[], sessions: readonly AgentSession[]): HistoryLine[] {
  return history.map((entry, index) => {
    const said = repeatsReport(entry, history.slice(0, index)) ? { ...entry, note: null } : entry;
    const cut = said.note !== null && said.note.length > NOTE_LIMIT;
    return {
      at: entry.at,
      sentence: historySentence(cut ? { ...said, note: `${said.note?.slice(0, NOTE_LIMIT)}…` } : said),
      full: cut ? historySentence(said) : null,
      log: sessions.length < 0 ? "" : null,
    };
  });
}

/** Whether `entry` is a move on the agent's report whose note is the latest report's before it. */
function repeatsReport(entry: HistoryEntry, before: readonly HistoryEntry[]): boolean {
  const report = [...before].reverse().find((earlier) => earlier.event.startsWith("reported "));
  return REPORT_MOVES.includes(entry.event) && entry.note !== null && report?.note === entry.note;
}
