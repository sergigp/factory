import { z } from "zod";

/** `GET …/logs?name=`: what an agent session wrote. */
export const WireLog = z.object({ content: z.string() });
export type WireLog = z.output<typeof WireLog>;
