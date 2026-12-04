/** The images a task can be given, as the factory takes them. */
export const IMAGE_TYPES = ["image/png", "image/jpeg", "image/gif", "image/webp"] as const;
/** 10 MiB: the largest image the factory takes. */
export const MAX_IMAGE_BYTES = 10 * 1024 * 1024;

/** Why a file cannot be attached, or undefined when it can. */
export function imageProblem(_file: File): string | undefined {
  return undefined;
}

/** The files a paste or a drop carries; other items are left out. */
export function filesOf(_transfer: DataTransfer | null): File[] {
  return [];
}
