import { useMemo, type ReactNode } from "react";
import Markdown, { type Components, type ExtraProps } from "react-markdown";
import remarkGfm from "remark-gfm";
import { useObjectUrl } from "../app/use-object-url";
import { DiagramBlock } from "./DiagramBlock";

const PLUGINS = [remarkGfm];

/** Markdown as GitHub flavours it; ```mermaid blocks drawn. `images`: references to these names are drawn as the image. */
export function PlanMarkdown({ markdown, images }: { markdown: string; images?: readonly File[] }) {
  const components = useMemo<Components>(
    () => ({
      pre: CodeBlock,
      table: ScrollingTable,
      ...(images && { img: ({ src, alt }) => <ReferencedImage images={images} src={typeof src === "string" ? src : ""} alt={alt ?? ""} /> }),
    }),
    [images],
  );
  return (
    <Markdown remarkPlugins={PLUGINS} components={components}>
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

/** The image of the name referenced; its alt text when there is none of that name. A URL is drawn as it is. */
function ReferencedImage({ images, src, alt }: { images: readonly File[]; src: string; alt: string }) {
  const image = images.find((candidate) => candidate.name === src);
  const url = useObjectUrl(image);
  if (image) {
    return <img src={url} alt={alt} />;
  }
  return /^[a-z][a-z0-9+.-]*:/i.test(src) ? <img src={src} alt={alt} /> : <>{alt}</>;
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
