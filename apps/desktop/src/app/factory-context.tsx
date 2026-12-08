import { createContext, useContext, type ReactNode } from "react";
import type { Factory } from "../api/factory";

/** The factory every screen talks to: the server, or the fake. Chosen once,
 * by whoever starts the app. */
export const FactoryContext = createContext<Factory | undefined>(undefined);

export function FactoryProvider({ factory, children }: { factory: Factory; children: ReactNode }) {
  return <FactoryContext.Provider value={factory}>{children}</FactoryContext.Provider>;
}

export function useFactory(): Factory {
  const factory = useContext(FactoryContext);
  if (!factory) {
    throw new Error("useFactory is used outside a FactoryProvider");
  }
  return factory;
}
