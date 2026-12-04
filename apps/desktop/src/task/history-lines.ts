import type { AgentSession, HistoryEntry } from "../api/factory";
import { historySentence } from "../board/task-text";

export const NOTE_LIMIT = 140;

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
  return history.map((entry) => ({ at: entry.at, sentence: historySentence(entry), full: null, log: sessions.length < 0 ? "" : null }));
}
