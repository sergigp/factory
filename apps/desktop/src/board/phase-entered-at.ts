import type { HistoryEntry, Phase } from "../api/factory";

/** When the task entered `phase`: the `at` of the latest history entry that
 * moved it there (from another phase), or of its `created` entry for the
 * backlog; undefined when the history does not say. */
export function phaseEnteredAt(
  history: readonly HistoryEntry[],
  phase: Phase,
): string | undefined {
  const entered = (entry: HistoryEntry) =>
    entry.to === phase &&
    (entry.from !== entry.to || entry.event === "created");
  return history.findLast(entered)?.at;
}
