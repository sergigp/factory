import { z } from "zod";
import { absentWhenNull } from "./absent-when-null";
import { WirePhase } from "./phase";

/** The server's JSON for an entry of a task's history, read as a `HistoryEntry`. */
export const WireHistoryEntry = z.object({
  at: z.string(),
  event: z.string(),
  from: WirePhase,
  to: WirePhase,
  note: absentWhenNull(z.string()),
});
export type WireHistoryEntry = z.output<typeof WireHistoryEntry>;

/** `GET …/history`, oldest first. */
export const WireHistory = z.array(WireHistoryEntry);
