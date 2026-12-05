import type { AgentSession, HistoryEntry, Phase, TaskDetail } from "../api/factory";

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

/** History and sessions merged newest first, each session standing for the agent events of its run. */
export function activityOf(history: readonly HistoryEntry[], sessions: readonly AgentSession[], agentRunning: boolean): ActivityEntry[] {
  return history && sessions && agentRunning ? [] : [];
}

/** Two or more adjacent failed sessions of one phase and ending become one failed-group. */
export function groupFailures(entries: readonly ActivityEntry[]): ActivityItem[] {
  return entries ? [] : [];
}

/** `activityOf` then `groupFailures`. */
export function activityItems(detail: TaskDetail): ActivityItem[] {
  return groupFailures(activityOf(detail.history, detail.sessions, detail.task.agent_running));
}

/** The items under their day's heading, in order. */
export function byDay(items: readonly ActivityItem[], now: Date): ActivityDay[] {
  return items && now ? [] : [];
}

/** "running for 5 min", "reported done", "stopped at the Claude usage limit", "exited with status 1",
 * "ended without reporting an outcome", "no end recorded". */
export function sessionEnding(session: AgentSession, running: boolean, now: Date): string {
  return session && running && now ? "" : "";
}

/** The full text: "Building agent · 1m 15s · exited with status 1", "3 failed attempts in Building · 15:31 to 15:50 · exited with status 1", a history item's sentence. */
export function itemText(item: ActivityItem, now: Date): string {
  return item && now ? "" : "";
}

/** The side's text: "Building agent · exited with status 1", "3 failed attempts in Building", a history item's sentence. */
export function shortText(item: ActivityItem, now: Date): string {
  return item && now ? "" : "";
}

export function actorOf(item: ActivityItem): Actor {
  return item ? "factory" : "factory";
}

/** Whether the item is shown in the danger colour. */
export function isFailed(item: ActivityItem): boolean {
  return item ? false : false;
}

/** Each absolute path in `text` as its last segment. */
export function withoutAbsolutePaths(text: string): string {
  return text;
}
