import type { AgentSession, HistoryEntry, Phase, TaskDetail } from "../api/factory";
import { dayHeading, elapsed, timeOfDay } from "../app/time";
import { duration } from "../app/time";
import { historySentence } from "../board/history-sentence";
import { phaseLabel } from "../board/phase-label";
import { outcomeWords } from "../board/session-sentence";

export const NOTE_LIMIT = 140;

export type Actor = "you" | "agent" | "factory";

export type SessionEntry = {
  readonly kind: "session";
  readonly at: string;
  readonly session: AgentSession;
  /** The newest session, with no end, while an agent runs the task. */
  readonly running: boolean;
  readonly failed: boolean;
};

export type HistoryItem = {
  readonly kind: "history";
  readonly at: string;
  readonly actor: Actor;
  /** The sentence, its note without absolute paths or its "; its log is <path>" part, cut to NOTE_LIMIT and "…". */
  readonly sentence: string;
  /** The whole sentence when the note was cut; undefined otherwise. */
  readonly full: string | undefined;
  /** The log the note names, by its last path segment; undefined otherwise. */
  readonly log: string | undefined;
  /** Where the task went, for a move the factory made when a phase was done. */
  readonly move?: { readonly from: Phase; readonly to: Phase };
};

export type ActivityEntry = HistoryItem | SessionEntry;

export type FailedGroup = {
  readonly kind: "failed-group";
  /** The newest session's start: where the group sits in the list. */
  readonly at: string;
  readonly phase: Phase;
  /** How they ended, as `sessionEnding` says it. */
  readonly ending: string;
  readonly from: string;
  readonly to: string;
  /** Newest first. */
  readonly sessions: readonly SessionEntry[];
};

export type ActivityItem = ActivityEntry | FailedGroup;

export interface ActivityDay {
  readonly heading: string;
  readonly items: readonly ActivityItem[];
}

/** The history events that are the human's moves. */
const YOUR_EVENTS = ["created", "edited", "started", "approved", "feedback", "answered", "decided", "closed", "cancelled"];

const AGENT_STARTED = "agent started";

/** How the factory says an agent stopped at the usage limit. */
const USAGE_LIMIT = "the agent hit the Claude usage limit";

/** How a note names the log of the session it is about. */
const LOG_PART = /; its log is (\S+)$/;

/** An absolute path, after the start of the text or a space, quote or parenthesis. */
const ABSOLUTE_PATH = /(^|[\s("'`])(\/[^\s"'`)]+)/g;

/** History and sessions merged newest first, each session standing for the agent events of its run. */
export function activityOf(history: readonly HistoryEntry[], sessions: readonly AgentSession[], agentRunning: boolean): ActivityEntry[] {
  const newest = sessions[sessions.length - 1];
  const entryOf = (session: AgentSession): SessionEntry => sessionEntry(session, agentRunning && session === newest && session.ended === undefined);
  const started = startedSessions(history, sessions);
  const absorbed = absorbedEvents(history, started);
  const fromHistory = history.flatMap((entry, index): Placed[] => {
    const session = started[index];
    if (session !== undefined) {
      return [{ key: entry.at, rank: 1, entry: entryOf(session) }];
    }
    return absorbed[index] ? [] : [{ key: entry.at, rank: 1, entry: historyItem(entry) }];
  });
  const paired = started.filter((session) => session !== undefined);
  const unpaired = sessions.filter((session) => !paired.includes(session)).map((session): Placed => ({ key: session.at, rank: 0, entry: entryOf(session) }));
  return [...unpaired, ...fromHistory]
    .map((placed, order) => ({ ...placed, order }))
    .sort((a, b) => Date.parse(b.key) - Date.parse(a.key) || b.rank - a.rank || b.order - a.order)
    .map((placed) => placed.entry);
}

/** Two or more adjacent failed sessions of one phase and ending become one failed-group. */
export function groupFailures(entries: readonly ActivityEntry[]): ActivityItem[] {
  const runs = entries.reduce<ActivityEntry[][]>((grouped, entry) => {
    const last = grouped[grouped.length - 1];
    const previous = last?.[last.length - 1];
    return last !== undefined && previous !== undefined && sameFailure(previous, entry) ? [...grouped.slice(0, -1), [...last, entry]] : [...grouped, [entry]];
  }, []);
  return runs.flatMap((run): ActivityItem[] => {
    const sessions = run.filter((entry) => entry.kind === "session");
    const [newest] = sessions;
    const oldest = sessions[sessions.length - 1];
    if (sessions.length < 2 || newest === undefined || oldest === undefined) {
      return run;
    }
    return [
      {
        kind: "failed-group",
        at: newest.at,
        phase: newest.session.phase,
        ending: endedWords(newest.session),
        from: oldest.session.at,
        to: new Date(Date.parse(newest.session.at) + (newest.session.seconds ?? 0) * 1000).toISOString(),
        sessions,
      },
    ];
  });
}

/** `activityOf` then `groupFailures`. */
export function activityItems(detail: TaskDetail): ActivityItem[] {
  return groupFailures(activityOf(detail.history, detail.sessions, detail.task.agent_running));
}

/** The items under their day's heading, in order. */
export function byDay(items: readonly ActivityItem[], now: Date): ActivityDay[] {
  return items.reduce<ActivityDay[]>((days, item) => {
    const heading = dayHeading(item.at, now);
    const last = days[days.length - 1];
    return last?.heading === heading ? [...days.slice(0, -1), { heading, items: [...last.items, item] }] : [...days, { heading, items: [item] }];
  }, []);
}

/** "running for 5 m", "reported done", "stopped at the Claude usage limit", "exited with status 1",
 * "ended without reporting an outcome", "no end recorded". */
export function sessionEnding(session: AgentSession, running: boolean, now: Date): string {
  return running ? `running for ${elapsed(session.at, now)}` : endedWords(session);
}

/** The full text: "Building agent · 1m 15s · exited with status 1", "3 failed attempts in Building · 15:31 to 15:50 · exited with status 1", a history item's sentence. */
export function itemText(item: ActivityItem, now: Date): string {
  switch (item.kind) {
    case "session": {
      const lasted = item.running ? undefined : duration(item.session.seconds);
      return [`${phaseLabel(item.session.phase)} agent`, lasted, sessionEnding(item.session, item.running, now)].filter((part) => part !== undefined).join(" · ");
    }
    case "failed-group":
      return `${failedAttempts(item)} · ${timeOfDay(item.from)} to ${timeOfDay(item.to)} · ${item.ending}`;
    case "history":
      return item.sentence;
  }
}

/** The side's text: "Building agent · exited with status 1", "3 failed attempts in Building", a history item's sentence. */
export function shortText(item: ActivityItem, now: Date): string {
  switch (item.kind) {
    case "session":
      return `${phaseLabel(item.session.phase)} agent · ${sessionEnding(item.session, item.running, now)}`;
    case "failed-group":
      return failedAttempts(item);
    case "history":
      return item.sentence;
  }
}

export function actorOf(item: ActivityItem): Actor {
  return item.kind === "history" ? item.actor : "agent";
}

/** Whether the item is shown in the danger colour. */
export function isFailed(item: ActivityItem): boolean {
  switch (item.kind) {
    case "session":
      return item.failed;
    case "failed-group":
      return true;
    case "history":
      return false;
  }
}

/** Each absolute path in `text` as its last segment. */
export function withoutAbsolutePaths(text: string): string {
  return text.replace(ABSOLUTE_PATH, (_match, before: string, path: string) => `${before}${lastSegment(path)}`);
}

/** An entry with the key it sorts by (when it happened, or the agent start a session stands for),
 * a rank for ties (a session no history entry places goes first) and its place in the input. */
interface Placed {
  readonly key: string;
  readonly rank: number;
  readonly entry: ActivityEntry;
}

function sessionEntry(session: AgentSession, running: boolean): SessionEntry {
  const failed = !running && session.outcome === undefined && !(session.ended?.startsWith(USAGE_LIMIT) ?? false);
  return { kind: "session", at: session.at, session, running, failed };
}

/** For each history entry, the session it started, if it is an agent start with one: the session of
 * its phase that started in its second or before, and after the previous agent start. Session times
 * are whole seconds (log names), so starts and sessions in the same second are paired in order,
 * each session once. */
function startedSessions(history: readonly HistoryEntry[], sessions: readonly AgentSession[]): (AgentSession | undefined)[] {
  return history.reduce<{ started: (AgentSession | undefined)[]; previous: HistoryEntry | undefined }>(
    ({ started, previous }, entry) => {
      if (entry.event !== AGENT_STARTED) {
        return { started: [...started, undefined], previous };
      }
      const session = sessions.find(
        (candidate) =>
          candidate.phase === entry.to &&
          !started.includes(candidate) &&
          second(candidate.at) <= second(entry.at) &&
          (previous === undefined || second(candidate.at) >= second(previous.at)),
      );
      return { started: [...started, session], previous: entry };
    },
    { started: [], previous: undefined },
  ).started;
}

/** For each history entry, whether a session stands for it: an `agent stalled` or `reported …`
 * after an agent start that has a session, and before the next agent start. */
function absorbedEvents(history: readonly HistoryEntry[], started: readonly (AgentSession | undefined)[]): boolean[] {
  return history.reduce<{ absorbed: boolean[]; inRun: boolean }>(
    ({ absorbed, inRun }, entry, index) => {
      if (entry.event === AGENT_STARTED) {
        return { absorbed: [...absorbed, false], inRun: started[index] !== undefined };
      }
      return { absorbed: [...absorbed, inRun && isAgentEvent(entry.event)], inRun };
    },
    { absorbed: [], inRun: false },
  ).absorbed;
}

function historyItem(entry: HistoryEntry): HistoryItem {
  const logPart = entry.note?.match(LOG_PART);
  const log = logPart?.[1] === undefined ? undefined : lastSegment(logPart[1]);
  const note = entry.note === undefined ? undefined : withoutAbsolutePaths(entry.note.replace(LOG_PART, ""));
  const cut = note !== undefined && note.length > NOTE_LIMIT;
  const said = { ...entry, note };
  return {
    kind: "history",
    at: entry.at,
    actor: actorOfEvent(entry.event),
    sentence: historySentence(cut ? { ...said, note: `${note.slice(0, NOTE_LIMIT)}…` } : said),
    full: cut ? historySentence(said) : undefined,
    log,
    ...(entry.event === "done" && entry.from !== entry.to && { move: { from: entry.from, to: entry.to } }),
  };
}

function actorOfEvent(event: string): Actor {
  if (YOUR_EVENTS.includes(event)) {
    return "you";
  }
  return event === AGENT_STARTED || isAgentEvent(event) ? "agent" : "factory";
}

/** An agent's own event at the end of its run: it stalled, or it reported. */
function isAgentEvent(event: string): boolean {
  return event === "agent stalled" || event.startsWith("reported ");
}

/** Whether `entry` continues a run of failures that `previous` is in: both failed sessions of one phase and ending. */
function sameFailure(previous: ActivityEntry, entry: ActivityEntry): boolean {
  return (
    previous.kind === "session" &&
    entry.kind === "session" &&
    previous.failed &&
    entry.failed &&
    previous.session.phase === entry.session.phase &&
    endedWords(previous.session) === endedWords(entry.session)
  );
}

/** How a session that is not at work ended. */
function endedWords(session: AgentSession): string {
  if (session.outcome !== undefined) {
    return outcomeWords(session.outcome);
  }
  if (session.ended === undefined) {
    return "no end recorded";
  }
  if (session.ended.startsWith(USAGE_LIMIT)) {
    return "stopped at the Claude usage limit";
  }
  return session.ended === "the agent ended" ? "ended without reporting an outcome" : session.ended.replace(/^the agent /, "");
}

function failedAttempts(group: FailedGroup): string {
  return `${group.sessions.length} failed attempts in ${phaseLabel(group.phase)}`;
}

function lastSegment(path: string): string {
  return path.split("/").filter((segment) => segment !== "").pop() ?? path;
}

/** The whole second `iso` falls in. */
function second(iso: string): number {
  return Math.floor(Date.parse(iso) / 1000);
}
