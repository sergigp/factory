import { z } from "zod";
import { absentWhenNull } from "./absent-when-null";
import { WirePhase } from "./phase";

/** The server's JSON for a question an agent asked, read as a `Question`. */
export const WireQuestion = z.object({
  id: z.string(),
  phase: WirePhase,
  question: z.string(),
  context: absentWhenNull(z.string()),
  options: z.array(z.object({ key: z.string(), text: z.string() })),
  recommendation: z.string(),
  status: z.enum(["open", "answered", "defaulted"]),
  answer: absentWhenNull(z.string()),
});
export type WireQuestion = z.output<typeof WireQuestion>;

/** `GET …/questions`. */
export const WireQuestionList = z.object({ questions: z.array(WireQuestion) });
