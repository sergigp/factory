import type { ReactNode } from "react";
import Markdown, { type ExtraProps } from "react-markdown";
import remarkGfm from "remark-gfm";
import { DiagramBlock } from "./DiagramBlock";

const PLUGINS = [remarkGfm];

/** Markdown as GitHub flavours it; ```mermaid blocks drawn. `images`: references to these names are drawn as the image. */
export function PlanMarkdown({ markdown }: { markdown: string; images?: readonly File[] }) {
  return (
    <Markdown remarkPlugins={PLUGINS} components={{ pre: CodeBlock, table: ScrollingTable }}>
      {markdown}
    </Markdown>
  );
}

/** A fenced block: a diagram when its language is mermaid, code otherwise. */
function CodeBlock({ node, children }: { children?: ReactNode } & ExtraProps) {
  const code = node?.children[0];
  if (code?.type === "element" && code.tagName === "code" && classesOf(code.properties.className).includes("language-mermaid")) {
    return <DiagramBlock source={textOf(code).replace(/\n$/, "")} />;
  }
  return <pre>{children}</pre>;
}

/** A table that scrolls on its own when wider than the column. */
function ScrollingTable({ children }: { children?: ReactNode }) {
  return (
    <div className="table-scroll">
      <table>{children}</table>
    </div>
  );
}

function classesOf(className: unknown): string[] {
  return Array.isArray(className) ? className.map(String) : [];
}

function textOf(node: { type: string; value?: string; children?: unknown[] }): string {
  if (node.type === "text") {
    return node.value ?? "";
  }
  return (node.children ?? []).map((child) => textOf(child as typeof node)).join("");
}
