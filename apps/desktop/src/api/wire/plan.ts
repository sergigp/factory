import { z } from "zod";

/** `GET …/plan`: the files under the task's plan path. */
export const WirePlan = z.object({
  files: z.array(z.object({ path: z.string(), content: z.string() })),
  source: z.object({ folder: z.string(), branch: z.string().optional() }).optional(),
});
export type WirePlan = z.output<typeof WirePlan>;
