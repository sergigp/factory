import { z } from "zod";

/** A string the app knows, one of `known`, or `fallback` for any other: a
 * value a newer server added reads as the fallback rather than failing the
 * body. Anything but a string still fails. */
export function knownOr<const Known extends readonly string[], const Fallback extends string | undefined>(known: Known, fallback: Fallback) {
  return z.string().transform((value): Known[number] | Fallback => known.find((candidate) => candidate === value) ?? fallback);
}
