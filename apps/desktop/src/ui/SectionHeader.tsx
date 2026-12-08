import type { ReactNode } from "react";

/** "<title> <hint>" as an h2 and a muted span, with what the header offers on the right. */
export function SectionHeader({ title, hint, children }: { title: string; hint?: ReactNode; children?: ReactNode }) {
  return (
    <div className="section-header">
      <h2>{title}</h2>
      {hint !== undefined && <span className="hint">{hint}</span>}
      {children !== undefined && <span className="section-extra">{children}</span>}
    </div>
  );
}
