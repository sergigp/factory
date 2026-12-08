import { z } from "zod";

/** The server's JSON for an image a human attached to a task. */
export const WireAttachment = z.object({
  name: z.string(),
  media_type: z.string(),
  bytes: z.number(),
  path: z.string(),
});
export type WireAttachment = z.output<typeof WireAttachment>;
