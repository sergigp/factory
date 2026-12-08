import type { AgentSession, ArchivedTask, ArchiveOutcome, HistoryEntry, Phase } from "../api/factory";
import type { FakeTask } from "../api/fake-task";
import { aFakeTask, aSession } from "./fake-task-builder";

/** What ends a task the way the archive says it ended. */
const ENDINGS: Record<ArchiveOutcome, { event: string; to: Phase }> = {
  merged: { event: "closed", to: "closed" },
  closed: { event: "pull request closed", to: "closed" },
  cancelled: { event: "cancelled", to: "cancelled" },
};

/** A task of the fake factory that ended at `archived.closed_at` the way
 * `archived.outcome` says (merged unless given), so the fake's archive
 * lists it as `archived` says (a number or a title given as undefined
 * stays undefined): its cost and agent time are one building
 * session's, unless `sessions` are given. */
export function anArchivedFakeTask(archived: Partial<ArchivedTask> & Pick<ArchivedTask, "slug" | "closed_at">, sessions?: AgentSession[]): FakeTask {
  const { slug, description = "d", outcome = "merged", pull_request_url, closed_at, cost_usd = 0, agent_seconds = 0 } = archived;
  // Given as undefined, a number or a title is left out: no default for it.
  const number = "number" in archived ? archived.number : 1;
  const title = "title" in archived ? archived.title : slug;
  if (outcome === "unknown") {
    throw new Error("the fake factory ends no task in an outcome the app does not know");
  }
  const { event, to } = ENDINGS[outcome];
  const ended: HistoryEntry = { at: closed_at, event, from: "review", to };
  const worked = cost_usd > 0 || agent_seconds > 0 ? [aBuildingSession(closed_at, cost_usd, agent_seconds)] : [];
  return aFakeTask(
    { slug, number, title, description, pull_request_url, phase: to, updated_at: closed_at },
    { history: [ended], sessions: sessions ?? worked, pull_request_merged: outcome === "merged" },
  );
}

/** An ended session of `phase` that cost `cost_usd` and ran `seconds`. */
export function aPaidSession(phase: Phase, cost_usd: number, seconds = 0, at = "2026-11-20T10:00:00.000Z"): AgentSession {
  return aSession({ at, phase, log: `logs/${phase}-${cost_usd}.jsonl`, seconds, usage: { cost_usd, output_tokens: 0, cache_write_tokens: 0 } });
}

function aBuildingSession(at: string, cost_usd: number, seconds: number): AgentSession {
  return aPaidSession("building", cost_usd, seconds, at);
}
