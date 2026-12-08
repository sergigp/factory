import { z } from "zod";
import { absentWhenNull } from "./absent-when-null";
import { WireTask } from "./task";

/** The server's JSON for a project on the board, read as a `ProjectBoard`. */
export const WireProjectBoard = z.object({
  name: z.string(),
  repository: z.string(),
  readiness: z.object({ ready: z.boolean(), missing: z.array(z.string()) }),
  tasks: z.array(WireTask),
  error: absentWhenNull(z.string()),
});
export type WireProjectBoard = z.output<typeof WireProjectBoard>;

/** `GET /tasks`: every project, with its tasks. */
export const WireBoard = z.array(WireProjectBoard);
