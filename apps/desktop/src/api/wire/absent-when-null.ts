import { z } from "zod";

/** A field the server says is absent with `null`, or leaves out: the app
 * reads both as `undefined`. */
export function absentWhenNull<T extends z.ZodType>(schema: T) {
  return schema.nullish().transform((value): z.output<T> | undefined => value ?? undefined);
}
