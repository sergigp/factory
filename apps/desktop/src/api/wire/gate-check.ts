import { z } from "zod";

/** The server's JSON for one check of a gate, read as a `GateCheck`. */
export const WireGateCheck = z.object({
  name: z.string(),
  passed: z.boolean(),
  detail: z.string(),
});
export type WireGateCheck = z.output<typeof WireGateCheck>;

/** `GET …/gate`: the checks of the task's phase, run now. */
export const WireGate = z.object({ checks: z.array(WireGateCheck) });
