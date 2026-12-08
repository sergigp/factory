import { z } from "zod";
import { absentWhenNull } from "./absent-when-null";
import { knownOr } from "./known-or";
import { WirePhase } from "./phase";

/** The server's JSON for a question an agent asked, read as a `Question`. */
export const WireQuestion = z.object({
  id: z.string(),
  phase: WirePhase,
  question: z.string(),
  context: absentWhenNull(z.string()),
  options: z.array(z.object({ key: z.string(), text: z.string() })),
  recommendation: z.string(),
  status: knownOr(["open", "answered", "defaulted"], "unknown"),
  answer: absentWhenNull(z.string()),
});
export type WireQuestion = z.output<typeof WireQuestion>;

/** `GET …/questions`. */
export const WireQuestionList = z.object({ questions: z.array(WireQuestion) });
