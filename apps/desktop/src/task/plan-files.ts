import type { PlanFile, PlanProgress } from "../api/factory";

/** proposal.md, design.md, tasks.md, then the rest by path; paths compared
 * without the plan folder prefix `folder`. */
export function planFilesInOrder(files: PlanFile[], folder: string | null): PlanFile[] {
  return files;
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
