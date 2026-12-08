import { z } from "zod";
import { PHASES } from "../factory";
import { knownOr } from "./known-or";

/** A phase as the server says it. One the app does not know (a newer
 * server's) reads as `unknown`: shown as such, with no move offered. */
export const WirePhase = knownOr([...PHASES, "cancelled"], "unknown");
export type WirePhase = z.output<typeof WirePhase>;
