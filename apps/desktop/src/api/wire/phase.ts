import { z } from "zod";
import { PHASES } from "../factory";

/** A phase as the server says it. One the app does not know fails the
 * body: the board has no column for it. */
export const WirePhase = z.enum([...PHASES, "cancelled"]);
export type WirePhase = z.infer<typeof WirePhase>;
