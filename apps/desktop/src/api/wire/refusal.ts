import { z } from "zod";

/** The server's JSON for whatever it did not do: `{ error, code }`. */
export const WireRefusal = z.object({
  error: z.string(),
  code: z.string().optional(),
});
export type WireRefusal = z.output<typeof WireRefusal>;
