import type { AgentSession, HistoryEntry } from "../api/factory";
import { historySentence } from "../board/task-text";

export const NOTE_LIMIT = 140;

/** The moves that act on the agent's report, and say its note again. */
const REPORT_MOVES = ["done", "plan-gap"];

const AGENT_STARTED = "agent started";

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
  const logs = startedLogs(history, sessions);
  return history.map((entry, index) => {
    const said = repeatsReport(entry, history.slice(0, index)) ? { ...entry, note: null } : entry;
    const cut = said.note !== null && said.note.length > NOTE_LIMIT;
    return {
      at: entry.at,
      sentence: historySentence(cut ? { ...said, note: `${said.note?.slice(0, NOTE_LIMIT)}…` } : said),
      full: cut ? historySentence(said) : null,
      log: logs[index] ?? null,
    };
  });
}

/** For each history entry, the log of the session it started, if it is an agent start
 * with one: the session of its phase that started in its second or before, and after
 * the previous agent start. Session times are whole seconds (log names), so starts
 * and sessions in the same second are paired in order, each session once. */
function startedLogs(history: readonly HistoryEntry[], sessions: readonly AgentSession[]): (string | null)[] {
  const linked = history.reduce<{ logs: (string | null)[]; previous: HistoryEntry | null; taken: readonly string[] }>(
    ({ logs, previous, taken }, entry) => {
      if (entry.event !== AGENT_STARTED) {
        return { logs: [...logs, null], previous, taken };
      }
      const session = sessions.find(
        (candidate) =>
          candidate.phase === entry.to &&
          !taken.includes(candidate.log) &&
          second(candidate.at) <= second(entry.at) &&
          (previous === null || second(candidate.at) >= second(previous.at)),
      );
      return { logs: [...logs, session?.log ?? null], previous: entry, taken: session ? [...taken, session.log] : taken };
    },
    { logs: [], previous: null, taken: [] },
  );
  return linked.logs;
}

/** The whole second `iso` falls in. */
function second(iso: string): number {
  return Math.floor(Date.parse(iso) / 1000);
}

/** Whether `entry` is a move on the agent's report whose note is the latest report's before it. */
function repeatsReport(entry: HistoryEntry, before: readonly HistoryEntry[]): boolean {
  const report = [...before].reverse().find((earlier) => earlier.event.startsWith("reported "));
  return REPORT_MOVES.includes(entry.event) && entry.note !== null && report?.note === entry.note;
}
