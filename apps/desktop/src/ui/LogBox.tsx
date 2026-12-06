import type { ReactNode } from "react";

/** The dark box of an agent's log lines. */
export function LogBox({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="log-box" role="group" aria-label={label}>
      {children}
    </div>
  );
}
