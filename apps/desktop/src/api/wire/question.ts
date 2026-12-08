import type { Phase, QuestionOption } from "../factory";

/** The server's JSON for a question an agent asked. */
export interface WireQuestion {
  id: string;
  phase: Phase;
  question: string;
  context: string | null;
  options: QuestionOption[];
  recommendation: string;
  status: "open" | "answered";
  answer: string | null;
}
