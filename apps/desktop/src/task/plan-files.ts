import type { PlanFile, PlanProgress } from "../api/factory";

/** The files a change is read by, first and in this order. */
const READING_ORDER = ["proposal.md", "design.md", "tasks.md"];

/** The plan file whose checklist is a build's progress. */
const TASK_LIST = "tasks.md";

/** proposal.md, design.md, tasks.md, then the rest by path; paths compared
 * without the plan folder prefix `folder`. */
export function planFilesInOrder(files: PlanFile[], folder: string | undefined): PlanFile[] {
  return files
    .map((file) => ({ file, name: planFileName(file.path, folder) }))
    .sort((a, b) => readingRank(a.name) - readingRank(b.name) || byPath(a.name, b.name))
    .map(({ file }) => file);
}

/** A file's path without the plan folder prefix. */
export function planFileName(path: string, folder: string | undefined): string {
  return path.replace(folder ? `${folder}/` : "", "");
}

/** Its tab label: the name, plus " · <done>/<total>" for a tasks.md with checkboxes. */
export function planFileLabel(file: PlanFile, folder: string | undefined): string {
  const name = planFileName(file.path, folder);
  const progress = name === TASK_LIST ? taskListProgress(file.markdown) : undefined;
  return progress ? `${name} · ${progress.done}/${progress.total}` : name;
}

/** Same rule as the server's PlanProgress. */
export function taskListProgress(markdown: string): PlanProgress | undefined {
  const boxes = markdown.split("\n").flatMap((line) => {
    const mark = /^\s*[-*] \[([ xX])\]/.exec(line)?.[1];
    return mark === undefined ? [] : [mark !== " "];
  });
  return boxes.length === 0 ? undefined : { done: boxes.filter((done) => done).length, total: boxes.length };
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
