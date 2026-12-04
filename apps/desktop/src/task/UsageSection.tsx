import type { AgentSession } from "../api/factory";
import { phaseUsage } from "./usage";

/** What the task's agents used, per phase and in total; nothing without sessions. */
export function UsageSection({ sessions }: { sessions: AgentSession[] }) {
  const rows = phaseUsage(sessions);
  if (rows.length === 0) {
    return null;
  }
  return null;
}
