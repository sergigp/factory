import { Refusal } from "../api/factory";

/** Most names tried after the derived one is taken. */
export const MAX_SUFFIX = 20;
/** The longest name the factory takes. */
const MAX_SLUG = 50;

/** The name a refusal says is taken (`already-exists`), or undefined. */
export function takenSlug(error: unknown): string | undefined {
  if (!(error instanceof Refusal) || error.code !== "already-exists") {
    return undefined;
  }
  return /^task '(.+)' already exists$/.exec(error.message)?.[1];
}

/** `<slug>-<n>`, whole words dropped from the slug's end to stay within 50 characters. */
export function slugWithSuffix(slug: string, n: number): string {
  const suffix = `-${n}`;
  return `${shortened(slug, MAX_SLUG - suffix.length)}${suffix}`;
}

/** A single word too long is cut, there being none to drop. */
function shortened(slug: string, length: number): string {
  if (slug.length <= length) {
    return slug;
  }
  const lastWord = slug.lastIndexOf("-");
  return lastWord > 0 ? shortened(slug.slice(0, lastWord), length) : slug.slice(0, length);
}
