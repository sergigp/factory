import type { PlanProgress } from "./factory";

/** A file's path without the plan folder prefix. */
export function planFileName(path: string, folder: string | undefined): string {
  return path.replace(folder ? `${folder}/` : "", "");
}

/** Same rule as the server's PlanProgress. */
export function taskListProgress(markdown: string): PlanProgress | undefined {
  const boxes = markdown.split("\n").flatMap((line) => {
    const mark = /^\s*[-*] \[([ xX])\]/.exec(line)?.[1];
    return mark === undefined ? [] : [mark !== " "];
  });
  return boxes.length === 0 ? undefined : { done: boxes.filter((done) => done).length, total: boxes.length };
}
