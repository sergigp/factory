import type { PlanFile } from "../api/factory";
import { planFileName } from "../api/plan-files";

/** The files a change is read by, first and in this order. */
const READING_ORDER = ["proposal.md", "design.md", "tasks.md"];

/** proposal.md, design.md, tasks.md, then the rest by path; paths compared
 * without the plan folder prefix `folder`. */
export function planFilesInOrder(files: PlanFile[], folder: string | undefined): PlanFile[] {
  return files
    .map((file) => ({ file, name: planFileName(file.path, folder) }))
    .sort((a, b) => readingRank(a.name) - readingRank(b.name) || byPath(a.name, b.name))
    .map(({ file }) => file);
}

/** Where a file goes among the ones read first; every other file after them. */
function readingRank(name: string): number {
  const place = READING_ORDER.indexOf(name);
  return place < 0 ? READING_ORDER.length : place;
}

/** Paths compared as written, character by character. */
function byPath(a: string, b: string): number {
  return a < b ? -1 : a > b ? 1 : 0;
}
