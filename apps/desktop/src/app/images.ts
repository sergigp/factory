/** The images a task can be given, as the factory takes them. */
export const IMAGE_TYPES = ["image/png", "image/jpeg", "image/gif", "image/webp"] as const;
/** 10 MiB: the largest image the factory takes. */
export const MAX_IMAGE_BYTES = 10 * 1024 * 1024;

/** Why a file cannot be attached, or undefined when it can. */
export function imageProblem(file: File): string | undefined {
  if (!(IMAGE_TYPES as readonly string[]).includes(file.type)) {
    return `${file.name} is not a PNG, JPEG, GIF or WebP image`;
  }
  if (file.size > MAX_IMAGE_BYTES) {
    return `${file.name} is over 10 MiB`;
  }
  return undefined;
}

/** The files a paste or a drop carries; other items are left out. */
export function filesOf(transfer: DataTransfer | undefined): File[] {
  if (!transfer) {
    return [];
  }
  return Array.from(transfer.items)
    .filter((item) => item.kind === "file")
    .map((item) => item.getAsFile() ?? undefined)
    .filter((file) => file !== undefined);
}
