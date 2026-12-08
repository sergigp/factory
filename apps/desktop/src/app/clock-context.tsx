import { createContext, useContext, type ReactNode } from "react";
import type { Clock } from "../api/clock";

/** Where every screen reads the time: the machine's clock, or a test's.
 * Chosen once, by whoever starts the app. */
const ClockContext = createContext<Clock | undefined>(undefined);

export function ClockProvider({ clock, children }: { clock: Clock; children: ReactNode }) {
  return <ClockContext.Provider value={clock}>{children}</ClockContext.Provider>;
}

export function useClock(): Clock {
  const clock = useContext(ClockContext);
  if (!clock) {
    throw new Error("useClock is used outside a ClockProvider");
  }
  return clock;
}
