import { z } from "zod";
import { absentWhenNull } from "./absent-when-null";

/** The server's JSON for the archive's stats, read as `ArchiveStats`. */
export const WireArchiveStats = z.object({
  tasks_merged: z.number(),
  spent_usd: z.number(),
  median_agent_seconds: absentWhenNull(z.number()),
  median_cost_usd: absentWhenNull(z.number()),
  cost_by_phase: z.object({
    planning: z.number(),
    building: z.number(),
    verification: z.number(),
    publishing: z.number(),
    review: z.number(),
  }),
});
export type WireArchiveStats = z.output<typeof WireArchiveStats>;
