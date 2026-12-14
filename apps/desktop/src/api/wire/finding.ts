import { z } from "zod";
import { absentWhenNull } from "./absent-when-null";
import { knownOr } from "./known-or";

/** The server's JSON for a finding of verification, read as a `Finding`.
 * A severity, category or status the app does not know reads as
 * `unknown`; a recommendation it does not know is left out, as none. */
export const WireFinding = z.object({
  id: z.string(),
  severity: knownOr(["critical", "high", "medium", "low"], "unknown"),
  category: knownOr(["plan", "conventions", "correctness", "tests"], "unknown"),
  location: z.string(),
  summary: z.string(),
  status: knownOr(["fixed", "needs-decision", "to-fix", "to-amend", "plan-gap", "left"], "unknown"),
  risk: absentWhenNull(z.string()),
  recommendation: absentWhenNull(knownOr(["fix", "leave", "plan", "amend"], undefined)),
});
export type WireFinding = z.output<typeof WireFinding>;

/** `GET …/findings`. */
export const WireFindingList = z.object({ findings: z.array(WireFinding) });
