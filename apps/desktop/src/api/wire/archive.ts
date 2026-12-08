import type { ArchiveOutcome, CostByPhase } from "../factory";

/** The server's JSON for a task of the archive. */
export interface WireArchivedTask {
  slug: string;
  number: number | null;
  title: string | null;
  description: string;
  outcome: ArchiveOutcome;
  pull_request_url: string | null;
  closed_at: string;
  cost_usd: number;
  agent_seconds: number;
}

/** The server's JSON for a page of the archive. */
export interface WireArchive {
  tasks: WireArchivedTask[];
  counts: { all: number; merged: number; closed: number; cancelled: number };
  more: boolean;
}

/** The server's JSON for the archive's stats. */
export interface WireArchiveStats {
  tasks_merged: number;
  spent_usd: number;
  median_agent_seconds: number | null;
  median_cost_usd: number | null;
  cost_by_phase: CostByPhase;
}
