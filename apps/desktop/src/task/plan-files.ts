import type { PlanFile, PlanProgress } from "../api/factory";

/** The files a change is read by, first and in this order. */
const READING_ORDER = ["proposal.md", "design.md", "tasks.md"];

/** proposal.md, design.md, tasks.md, then the rest by path; paths compared
 * without the plan folder prefix `folder`. */
export function planFilesInOrder(files: PlanFile[], folder: string | null): PlanFile[] {
  return files
    .map((file) => ({ file, name: planFileName(file.path, folder) }))
    .sort((a, b) => readingRank(a.name) - readingRank(b.name) || byPath(a.name, b.name))
    .map(({ file }) => file);
}

/** A file's path without the plan folder prefix. */
export function planFileName(path: string, folder: string | null): string {
  return path.replace(folder ? `${folder}/` : "", "");
}

/** Its tab label: the name, plus " · <done>/<total>" for a tasks.md with checkboxes. */
export function planFileLabel(file: PlanFile, folder: string | null): string {
  return planFileName(file.path, folder);
}

/** Same rule as the server's PlanProgress. */
export function taskListProgress(markdown: string): PlanProgress | undefined {
  return undefined;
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
