import { z } from "zod";
import { absentWhenNull } from "./absent-when-null";
import { knownOr } from "./known-or";

const ArchiveOutcome = knownOr(["merged", "closed", "cancelled"], "unknown");

const ArchivedTask = z.object({
  slug: z.string(),
  number: absentWhenNull(z.number()),
  title: absentWhenNull(z.string()),
  description: z.string(),
  outcome: ArchiveOutcome,
  pull_request_url: absentWhenNull(z.string()),
  closed_at: z.string(),
  cost_usd: z.number(),
  agent_seconds: z.number(),
});

/** The server's JSON for a page of the archive, read as an `Archive`. */
export const WireArchive = z.object({
  tasks: z.array(ArchivedTask),
  counts: z.object({ all: z.number(), merged: z.number(), closed: z.number(), cancelled: z.number() }),
  more: z.boolean(),
});
export type WireArchive = z.output<typeof WireArchive>;
