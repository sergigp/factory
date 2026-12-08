/** `T` with every `null` in it, however deep, turned to `undefined`: what
 * the server's JSON says is absent with `null`, the app says with
 * `undefined`. */
export type WithoutNulls<T> = T extends null ? undefined : T extends object ? { [K in keyof T]: WithoutNulls<T[K]> } : T;

/** `value` without its nulls: a field that is null is left out, an item of
 * a list that is null becomes `undefined`. */
export function withoutNulls<T>(value: T): WithoutNulls<T> {
  // The walk below does what `WithoutNulls<T>` says; TypeScript cannot follow it.
  return strip(value) as WithoutNulls<T>;
}

function strip(value: unknown): unknown {
  if (value === null) {
    return undefined;
  }
  if (Array.isArray(value)) {
    return value.map(strip);
  }
  if (typeof value === "object") {
    return Object.fromEntries(
      Object.entries(value)
        .filter(([, field]) => field !== null)
        .map(([key, field]) => [key, strip(field)]),
    );
  }
  return value;
}
