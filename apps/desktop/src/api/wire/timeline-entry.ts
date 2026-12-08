import { z } from "zod";
import { absentWhenNull } from "./absent-when-null";
import { WireGateCheck } from "./gate-check";
import { WirePhase } from "./phase";

/** What a history entry means beyond its event. Details the app does not
 * know (a newer server's), and `null`, are left out rather than failing
 * the timeline: the entry reads as well without them. */
const HistoryDetails = z
  .discriminatedUnion("kind", [
    z.object({ kind: z.literal("agent-stalled"), exit: z.enum(["ended", "failed", "killed", "timed-out"]) }),
    z.object({ kind: z.literal("waiting"), on: z.enum(["questions", "findings", "other"]) }),
  ])
  .optional()
  .catch(undefined);

const SessionUsage = z.object({
  cost_usd: z.number(),
  output_tokens: z.number(),
  cache_write_tokens: z.number(),
});

/** The server's JSON for an entry of a task's timeline, read as a
 * `TimelineEntry`. A kind the app does not know fails the body. */
export const WireTimelineEntry = z.discriminatedUnion("kind", [
  z.object({
    kind: z.literal("history"),
    at: z.string(),
    phase: WirePhase,
    event: z.string(),
    from: WirePhase,
    to: WirePhase,
    note: absentWhenNull(z.string()),
    details: HistoryDetails,
  }),
  z.object({
    kind: z.literal("session"),
    at: z.string(),
    phase: WirePhase,
    log: z.string(),
    ended: absentWhenNull(z.string()),
    seconds: absentWhenNull(z.number()),
    outcome: absentWhenNull(z.enum(["done", "plan-gap", "needs-human"])),
    usage: absentWhenNull(SessionUsage),
  }),
  z.object({
    kind: z.literal("gate"),
    at: z.string(),
    phase: WirePhase,
    passed: z.boolean(),
    checks: z.array(WireGateCheck),
  }),
  z.object({
    kind: z.literal("run-failed"),
    at: z.string(),
    phase: WirePhase,
    message: z.string(),
  }),
]);
export type WireTimelineEntry = z.output<typeof WireTimelineEntry>;

/** `GET …/timeline`, oldest first. */
export const WireTimeline = z.object({ entries: z.array(WireTimelineEntry) });
