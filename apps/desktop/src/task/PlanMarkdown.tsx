import type { ReactNode } from "react";
import Markdown from "react-markdown";
import remarkGfm from "remark-gfm";

const PLUGINS = [remarkGfm];

/** A plan file as GitHub-flavoured markdown; ```mermaid blocks drawn. */
export function PlanMarkdown({ markdown }: { markdown: string }) {
  return (
    <Markdown remarkPlugins={PLUGINS} components={{ table: ScrollingTable }}>
      {markdown}
    </Markdown>
  );
}

/** A table that scrolls on its own when wider than the column. */
function ScrollingTable({ children }: { children?: ReactNode }) {
  return (
    <div className="table-scroll">
      <table>{children}</table>
    </div>
  );
}
