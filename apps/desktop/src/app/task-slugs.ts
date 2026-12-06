/** Most names tried after the derived one is taken. */
export const MAX_SUFFIX = 20;

/** The name a refusal says is taken (`already-exists`), or undefined. */
export function takenSlug(error: unknown): string | undefined {
  return undefined;
}

/** `<slug>-<n>`, whole words dropped from the slug's end to stay within 50 characters. */
export function slugWithSuffix(slug: string, n: number): string {
  return slug;
}
