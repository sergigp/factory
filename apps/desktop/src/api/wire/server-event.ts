import { z } from "zod";
import { absentWhenNull } from "./absent-when-null";

const KINDS = ["changed", "waits-on-human", "agent-started", "agent-finished", "run-failed"] as const;

/** The server's JSON for one of its events, read as a `ServerEvent`. A
 * kind the app does not know (a newer server's) is heard as `changed`:
 * something changed, whatever it was. */
export const WireServerEvent = z.object({
  project: z.string(),
  task: absentWhenNull(z.string()),
  kind: z.string().transform((kind) => KINDS.find((known) => known === kind) ?? "changed"),
});
export type WireServerEvent = z.output<typeof WireServerEvent>;
