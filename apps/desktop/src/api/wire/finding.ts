import type { Decision, FindingStatus } from "../factory";

/** The server's JSON for a finding of verification. */
export interface WireFinding {
  id: string;
  severity: "critical" | "high" | "medium" | "low";
  category: "plan" | "conventions" | "correctness" | "tests";
  location: string;
  summary: string;
  status: FindingStatus;
  risk: string | null;
  recommendation: Decision | null;
}
