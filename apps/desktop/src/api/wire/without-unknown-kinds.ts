import { z } from "zod";

/** A list whose items are read with `item`, but for those of a kind the app
 * does not know (a newer server's), left out rather than failing the body.
 * `kindOf` finds an item's kind in its JSON; an item whose kind is not a
 * string is kept, and fails as `item` says. */
export function withoutUnknownKinds<T extends z.ZodType>(item: T, known: readonly string[], kindOf: (raw: unknown) => unknown) {
  return z.preprocess((raw) => (Array.isArray(raw) ? raw.filter((each) => isKnown(kindOf(each), known)) : raw), z.array(item));
}

/** The `kind` field of an object's JSON; undefined for anything else. */
export function kindField(raw: unknown): unknown {
  return typeof raw === "object" && raw !== null && "kind" in raw ? raw.kind : undefined;
}

function isKnown(kind: unknown, known: readonly string[]): boolean {
  return typeof kind !== "string" || known.includes(kind);
}
