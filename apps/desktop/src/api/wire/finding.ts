import { z } from "zod";
import { absentWhenNull } from "./absent-when-null";

/** The server's JSON for a finding of verification, read as a `Finding`. */
export const WireFinding = z.object({
  id: z.string(),
  severity: z.enum(["critical", "high", "medium", "low"]),
  category: z.enum(["plan", "conventions", "correctness", "tests"]),
  location: z.string(),
  summary: z.string(),
  status: z.enum(["fixed", "needs-decision", "to-fix", "plan-gap", "left"]),
  risk: absentWhenNull(z.string()),
  recommendation: absentWhenNull(z.enum(["fix", "leave", "plan"])),
});
export type WireFinding = z.output<typeof WireFinding>;

/** `GET …/findings`. */
export const WireFindingList = z.object({ findings: z.array(WireFinding) });
